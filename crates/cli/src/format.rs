//! JSON de pedido y de solución (`judge/FORMATO.md` §2 y §3).

use std::fmt;
use std::marker::PhantomData;

use retall_core::{
    CutDirection, CutNode, CutType, Length, Margins, Order, PieceType, Rotation, Solution,
};
use serde::de::value::MapAccessDeserializer;
use serde::de::{Error as _, MapAccess, Visitor};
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

/// Un `T` que solo se lee de un objeto JSON: el `Deserialize` derivado de una
/// estructura admite además un array con sus campos en orden.
#[derive(Default)]
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = T;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("un objeto")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map))
            }
        }

        deserializer
            .deserialize_map(ObjectVisitor(PhantomData))
            .map(Object)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OrderDto {
    formato: String,
    id: String,
    unidad: String,
    plancha: Object<SheetDto>,
    #[serde(deserialize_with = "integer")]
    kerf: u32,
    corte: CutDto,
    piezas: Vec<Object<PieceDto>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SheetDto {
    #[serde(deserialize_with = "integer")]
    ancho: u32,
    #[serde(deserialize_with = "integer")]
    alto: u32,
    #[serde(default)]
    margenes: Object<MarginsDto>,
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

// Los valores se leen de una cadena: un enumerado derivado admite además un
// objeto como `{"libre": null}`.
#[derive(Deserialize)]
#[serde(try_from = "String")]
enum CutDto {
    Free,
    Guillotine2,
}

impl TryFrom<String> for CutDto {
    type Error = String;

    fn try_from(value: String) -> Result<Self, String> {
        match value.as_str() {
            "libre" => Ok(Self::Free),
            "g2" => Ok(Self::Guillotine2),
            _ => Err(format!("corte desconocido: {value} (R5)")),
        }
    }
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
#[serde(try_from = "String")]
enum RotationDto {
    Fixed,
    Quarter,
}

impl TryFrom<String> for RotationDto {
    type Error = String;

    fn try_from(value: String) -> Result<Self, String> {
        match value.as_str() {
            "fija" => Ok(Self::Fixed),
            "giro90" => Ok(Self::Quarter),
            _ => Err(format!("giro desconocido: {value}")),
        }
    }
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
    let Object(dto) = serde_json::from_str::<Object<OrderDto>>(json).map_err(|e| e.to_string())?;
    if dto.formato != ORDER_FORMAT {
        return Err(format!("formato desconocido: {}", dto.formato));
    }
    if dto.unidad.is_empty() {
        return Err("unidad vacía (R1)".to_owned());
    }
    let mut piece_ids: Vec<String> = dto.piezas.iter().map(|p| p.0.id.clone()).collect();
    if !is_identifier(&dto.id) || !piece_ids.iter().all(|id| is_identifier(id)) {
        return Err("identificador no válido".to_owned());
    }
    piece_ids.sort_unstable();
    if piece_ids.windows(2).any(|w| w[0] == w[1]) {
        return Err("identificador de pieza repetido (R6)".to_owned());
    }
    let piece_ids = dto.piezas.iter().map(|p| p.0.id.clone()).collect();
    let pieces = dto
        .piezas
        .into_iter()
        .map(|Object(p)| PieceType {
            width: Length(p.ancho),
            height: Length(p.alto),
            quantity: p.cantidad,
            rotation: match p.giro {
                RotationDto::Fixed => Rotation::Fixed,
                RotationDto::Quarter => Rotation::Quarter,
            },
        })
        .collect();
    let Object(sheet) = dto.plancha;
    let Object(m) = sheet.margenes;
    let order = Order::new(
        Length(sheet.ancho),
        Length(sheet.alto),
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
    #[serde(skip_serializing_if = "Option::is_none")]
    arbol: Option<NodeDto>,
}

#[derive(Serialize)]
#[serde(tag = "tipo")]
enum NodeDto {
    #[serde(rename = "corte")]
    Split {
        cortes: &'static str,
        hijos: Vec<ChildDto>,
    },
    #[serde(rename = "pieza")]
    Piece { colocacion: usize },
    #[serde(rename = "desperdicio")]
    Waste,
}

#[derive(Serialize)]
struct ChildDto {
    desde: u32,
    hasta: u32,
    #[serde(flatten)]
    nodo: NodeDto,
}

fn node_dto(node: &CutNode) -> NodeDto {
    match node {
        CutNode::Split { cuts, parts } => NodeDto::Split {
            cortes: match cuts {
                CutDirection::Horizontal => "horizontales",
                CutDirection::Vertical => "verticales",
            },
            hijos: parts
                .iter()
                .map(|part| ChildDto {
                    desde: part.start.0,
                    hasta: part.end.0,
                    nodo: node_dto(&part.node),
                })
                .collect(),
        },
        CutNode::Piece(colocacion) => NodeDto::Piece {
            colocacion: *colocacion,
        },
        CutNode::Waste => NodeDto::Waste,
    }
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
            arbol: sheet.cut_tree.as_ref().map(node_dto),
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
        let solution =
            retall_core::solve(&named.order, &retall_core::Budget::iterations(1, 100)).unwrap();
        assert_eq!(
            write_solution(&named, &solution).unwrap(),
            r#"{"formato":"retall-solucion/1","pedido":"t","planchas":[{"colocaciones":[{"pieza":"A","x":1,"y":3,"girada":false},{"pieza":"A","x":11,"y":3,"girada":false}]}],"aprovechamiento":{"num":400,"den":4171}}"#
        );
    }

    #[test]
    fn writes_the_cut_tree_of_a_guillotine_order() {
        let named = read_order(&ORDER.replace("libre", "g2")).unwrap();
        let solution =
            retall_core::solve(&named.order, &retall_core::Budget::iterations(1, 100)).unwrap();
        assert_eq!(
            write_solution(&named, &solution).unwrap(),
            concat!(
                r#"{"formato":"retall-solucion/1","pedido":"t","planchas":[{"colocaciones":["#,
                r#"{"pieza":"A","x":1,"y":3,"girada":false},{"pieza":"A","x":11,"y":3,"girada":false}],"#,
                r#""arbol":{"tipo":"corte","cortes":"horizontales","hijos":["#,
                r#"{"desde":3,"hasta":23,"tipo":"corte","cortes":"verticales","hijos":["#,
                r#"{"desde":1,"hasta":11,"tipo":"pieza","colocacion":0},"#,
                r#"{"desde":11,"hasta":21,"tipo":"pieza","colocacion":1},"#,
                r#"{"desde":21,"hasta":98,"tipo":"desperdicio"}]},"#,
                r#"{"desde":23,"hasta":46,"tipo":"desperdicio"}]}}],"#,
                r#""aprovechamiento":{"num":400,"den":4171}}"#
            )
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
