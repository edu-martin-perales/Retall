//! JSON de pedido y de solución (`judge/FORMATO.md` §2 y §3).

use retall_core::{CutType, Length, Margins, Order, PieceType, Rotation, Solution};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;

const ORDER_FORMAT: &str = "retall-pedido/1";
const SOLUTION_FORMAT: &str = "retall-solucion/1";

/// Un pedido leído: el modelo y los identificadores que repite la solución.
pub(crate) struct NamedOrder {
    pub(crate) id: String,
    pub(crate) piece_ids: Vec<String>,
    pub(crate) order: Order,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OrderDto {
    formato: String,
    id: String,
    unidad: String,
    plancha: SheetDto,
    #[serde(deserialize_with = "integer")]
    kerf: u32,
    corte: CutDto,
    piezas: Vec<PieceDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SheetDto {
    #[serde(deserialize_with = "integer")]
    ancho: u32,
    #[serde(deserialize_with = "integer")]
    alto: u32,
    #[serde(default)]
    margenes: MarginsDto,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct MarginsDto {
    #[serde(deserialize_with = "integer")]
    izquierdo: u32,
    #[serde(deserialize_with = "integer")]
    derecho: u32,
    #[serde(deserialize_with = "integer")]
    inferior: u32,
    #[serde(deserialize_with = "integer")]
    superior: u32,
}

#[derive(Deserialize)]
enum CutDto {
    #[serde(rename = "libre")]
    Free,
    #[serde(rename = "g2")]
    Guillotine2,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PieceDto {
    id: String,
    #[serde(deserialize_with = "integer")]
    ancho: u32,
    #[serde(deserialize_with = "integer")]
    alto: u32,
    #[serde(deserialize_with = "integer")]
    cantidad: u32,
    giro: RotationDto,
}

#[derive(Deserialize)]
enum RotationDto {
    #[serde(rename = "fija")]
    Fixed,
    #[serde(rename = "giro90")]
    Quarter,
}

/// Lee un literal entero no negativo. Se parte del texto porque `serde_json`
/// trata `-0`, que el formato admite, como un número con decimales.
fn integer<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    let raw = Box::<RawValue>::deserialize(deserializer)?;
    let text = raw.get();
    if text == "-0" {
        return Ok(0);
    }
    text.parse()
        .map_err(|_| D::Error::custom(format!("entero fuera de rango: {text}")))
}

fn is_identifier(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Lee y comprueba un pedido.
pub(crate) fn read_order(json: &str) -> Result<NamedOrder, String> {
    let dto: OrderDto = serde_json::from_str(json).map_err(|e| e.to_string())?;
    if dto.formato != ORDER_FORMAT {
        return Err(format!("formato desconocido: {}", dto.formato));
    }
    if dto.unidad.is_empty() {
        return Err("unidad vacía (R1)".to_owned());
    }
    let mut piece_ids: Vec<String> = dto.piezas.iter().map(|p| p.id.clone()).collect();
    if !is_identifier(&dto.id) || !piece_ids.iter().all(|id| is_identifier(id)) {
        return Err("identificador no válido".to_owned());
    }
    piece_ids.sort_unstable();
    if piece_ids.windows(2).any(|w| w[0] == w[1]) {
        return Err("identificador de pieza repetido (R6)".to_owned());
    }
    let piece_ids = dto.piezas.iter().map(|p| p.id.clone()).collect();
    let pieces = dto
        .piezas
        .into_iter()
        .map(|p| PieceType {
            width: Length(p.ancho),
            height: Length(p.alto),
            quantity: p.cantidad,
            rotation: match p.giro {
                RotationDto::Fixed => Rotation::Fixed,
                RotationDto::Quarter => Rotation::Quarter,
            },
        })
        .collect();
    let m = dto.plancha.margenes;
    let order = Order::new(
        Length(dto.plancha.ancho),
        Length(dto.plancha.alto),
        Margins {
            left: Length(m.izquierdo),
            right: Length(m.derecho),
            bottom: Length(m.inferior),
            top: Length(m.superior),
        },
        Length(dto.kerf),
        match dto.corte {
            CutDto::Free => CutType::Free,
            CutDto::Guillotine2 => CutType::Guillotine2,
        },
        pieces,
    )
    .map_err(|e| e.to_string())?;
    Ok(NamedOrder {
        id: dto.id,
        piece_ids,
        order,
    })
}

#[derive(Serialize)]
struct SolutionDto<'a> {
    formato: &'static str,
    pedido: &'a str,
    planchas: Vec<PlanDto<'a>>,
    aprovechamiento: FractionDto,
}

#[derive(Serialize)]
struct PlanDto<'a> {
    colocaciones: Vec<PlacementDto<'a>>,
}

#[derive(Serialize)]
struct PlacementDto<'a> {
    pieza: &'a str,
    x: u32,
    y: u32,
    girada: bool,
}

#[derive(Serialize)]
struct FractionDto {
    num: u64,
    den: u64,
}

/// Escribe la solución de un pedido.
pub(crate) fn write_solution(
    named: &NamedOrder,
    solution: &Solution,
) -> Result<String, serde_json::Error> {
    let planchas = solution
        .sheets()
        .iter()
        .map(|sheet| PlanDto {
            colocaciones: sheet
                .placements
                .iter()
                .map(|p| PlacementDto {
                    pieza: &named.piece_ids[p.piece],
                    x: p.x.0,
                    y: p.y.0,
                    girada: p.rotated,
                })
                .collect(),
        })
        .collect();
    serde_json::to_string(&SolutionDto {
        formato: SOLUTION_FORMAT,
        pedido: &named.id,
        planchas,
        aprovechamiento: FractionDto {
            num: solution.used_area().0,
            den: solution.available_area().0,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::{read_order, write_solution};

    const ORDER: &str = r#"{
        "formato": "retall-pedido/1", "id": "t", "unidad": "mm",
        "plancha": { "ancho": 100, "alto": 50,
            "margenes": { "izquierdo": 1, "derecho": 2, "inferior": 3, "superior": 4 } },
        "kerf": -0, "corte": "libre",
        "piezas": [ { "id": "A", "ancho": 10, "alto": 20, "cantidad": 2, "giro": "fija" } ]
    }"#;

    #[test]
    fn writes_the_solution_of_an_order() {
        let named = read_order(ORDER).unwrap();
        let solution = retall_core::solve(&named.order).unwrap();
        assert_eq!(
            write_solution(&named, &solution).unwrap(),
            r#"{"formato":"retall-solucion/1","pedido":"t","planchas":[{"colocaciones":[{"pieza":"A","x":1,"y":3,"girada":false},{"pieza":"A","x":11,"y":3,"girada":false}]}],"aprovechamiento":{"num":400,"den":4171}}"#
        );
    }

    #[test]
    fn rejects_bad_orders() {
        for (from, to) in [
            ("\"ancho\": 100", "\"ancho\": 100.0"),
            ("\"ancho\": 100", "\"ancho\": 1000001"),
            ("\"kerf\": -0", "\"kerf\": -1"),
            ("\"kerf\": -0", "\"kerf\": 0, \"extra\": 1"),
            ("\"unidad\": \"mm\"", "\"unidad\": \"\""),
            ("\"id\": \"A\"", "\"id\": \"A B\""),
            ("\"cantidad\": 2", "\"cantidad\": 0"),
            ("\"ancho\": 10,", "\"ancho\": 98,"),
            ("retall-pedido/1", "retall-pedido/2"),
        ] {
            let bad = ORDER.replace(from, to);
            assert_ne!(bad, ORDER);
            assert!(read_order(&bad).is_err(), "{to}");
        }
    }
}
