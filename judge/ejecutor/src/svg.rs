//! Dibujo SVG de cualquier solución, válida o no (para la revisión visual de
//! 3.9). Sin crates (SPEC.md §4.1). Un dibujo por plancha, una debajo de otra.
//!
//! Convenciones (FORMATO.md §1): la `y` del SVG crece hacia abajo, así que
//! una huella se dibuja en `y_svg = H − y − b`. Lee el JSON sin exigir el
//! formato: los campos que faltan o no son enteros se ignoran, y lo que cae
//! fuera de la plancha se dibuja igual, para que se vea el fallo.

use std::fmt::Write as _;

use serde_json::Value;

use crate::metricas::porcentaje;

/// Lado mínimo de la plancha en unidades del dibujo.
const ESCALA_MIN: i128 = 1000;

/// Ancho del dibujo en píxeles; el alto sigue la proporción.
const ANCHO_PX: i128 = 800;

fn ent(v: &Value, campo: &str) -> Option<i128> {
    v.get(campo).and_then(Value::as_i64).map(i128::from)
}

fn escapar(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '&' => "&amp;".into(),
            '<' => "&lt;".into(),
            '>' => "&gt;".into(),
            '"' => "&quot;".into(),
            '\'' => "&apos;".into(),
            c if c.is_control() => "\u{fffd}".into(),
            c => c.to_string(),
        })
        .collect()
}

/// Rectángulo [x0, x1] × [y0, y1] en coordenadas del JSON.
#[derive(Clone, Copy)]
struct Rect {
    x0: i128,
    y0: i128,
    x1: i128,
    y1: i128,
}

struct Lienzo {
    alto: i128,
    desplazamiento: i128,
    cuerpo: String,
}

impl Lienzo {
    fn rect(&mut self, r: Rect, clase: &str, titulo: &str) {
        let y = self.desplazamiento + self.alto - r.y1;
        let _ = write!(
            self.cuerpo,
            "<rect class=\"{clase}\" x=\"{}\" y=\"{y}\" width=\"{}\" height=\"{}\">",
            r.x0,
            r.x1 - r.x0,
            r.y1 - r.y0
        );
        if !titulo.is_empty() {
            let _ = write!(self.cuerpo, "<title>{}</title>", escapar(titulo));
        }
        self.cuerpo.push_str("</rect>\n");
    }

    fn texto(&mut self, x: i128, y: i128, tam: i128, s: &str) {
        let y = self.desplazamiento + self.alto - y;
        let _ = writeln!(
            self.cuerpo,
            "<text x=\"{x}\" y=\"{y}\" font-size=\"{tam}\">{}</text>",
            escapar(s)
        );
    }
}

/// Dibuja las regiones del árbol de corte: desperdicios sombreados y el
/// contorno de cada nodo.
fn arbol(l: &mut Lienzo, nodo: &Value, region: Rect, f: i128, profundidad: u32) {
    if profundidad > 64 {
        return;
    }
    match nodo.get("tipo").and_then(Value::as_str) {
        Some("desperdicio") => l.rect(region, "desperdicio", "desperdicio"),
        Some("corte") => {
            l.rect(region, "nodo", "");
            let horizontales = nodo.get("cortes").and_then(Value::as_str) == Some("horizontales");
            for h in nodo
                .get("hijos")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let (Some(d), Some(e)) = (ent(h, "desde"), ent(h, "hasta")) else {
                    continue;
                };
                let (d, e) = (d * f, e * f);
                let r = if horizontales {
                    Rect {
                        y0: d,
                        y1: e,
                        ..region
                    }
                } else {
                    Rect {
                        x0: d,
                        x1: e,
                        ..region
                    }
                };
                arbol(l, h, r, f, profundidad + 1);
            }
        }
        _ => {}
    }
}

/// Dibuja la solución `sol` del pedido `ped` como documento SVG.
///
/// Cada colocación se dibuja como un `<rect class="pieza">` (una figura por
/// pieza, con su tipo y sus coordenadas en el `<title>`).
#[must_use]
pub fn dibujar(ped: &Value, sol: &Value) -> String {
    let plancha = ped.get("plancha").cloned().unwrap_or(Value::Null);
    let w = ent(&plancha, "ancho").unwrap_or(0);
    let h = ent(&plancha, "alto").unwrap_or(0);
    // Escala entera para que las planchas pequeñas (10 × 10) tengan sitio
    // para el texto: el dibujo trabaja en unidades × f; los <title>, en las
    // del JSON.
    let f = (ESCALA_MIN / w.max(h).max(1)).max(1);
    let (w, h) = (w * f, h * f);
    let m = plancha.get("margenes").cloned().unwrap_or(Value::Null);
    let mi = ent(&m, "izquierdo").unwrap_or(0) * f;
    let md = ent(&m, "derecho").unwrap_or(0) * f;
    let minf = ent(&m, "inferior").unwrap_or(0) * f;
    let msup = ent(&m, "superior").unwrap_or(0) * f;
    let util = Rect {
        x0: mi,
        y0: minf,
        x1: w - md,
        y1: h - msup,
    };
    let piezas: Vec<(&str, i128, i128)> = ped
        .get("piezas")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|p| Some((p.get("id")?.as_str()?, ent(p, "ancho")?, ent(p, "alto")?)))
        .collect();
    let lado = w.max(h).max(1);
    let letra = (lado / 30).max(1);
    let separacion = lado / 8 + 2 * letra;
    let planchas: &[Value] = sol
        .get("planchas")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice);
    let (mut minx, mut maxx) = (0i128, w);
    let mut l = Lienzo {
        alto: h,
        desplazamiento: 2 * letra,
        cuerpo: String::new(),
    };
    let aprov = sol.get("aprovechamiento").cloned().unwrap_or(Value::Null);
    let titulo = format!(
        "{} · {} planchas · aprovechamiento {}",
        sol.get("pedido").and_then(Value::as_str).unwrap_or("?"),
        planchas.len(),
        porcentaje(
            ent(&aprov, "num").unwrap_or(0),
            ent(&aprov, "den").unwrap_or(0)
        )
    );
    l.texto(0, h + letra / 2, letra, &titulo);
    l.desplazamiento += letra;
    for (k, pl) in planchas.iter().enumerate() {
        let mut arriba = h;
        let mut abajo = 0i128;
        let mut figuras = Lienzo {
            alto: h,
            desplazamiento: 0,
            cuerpo: String::new(),
        };
        let colocaciones: &[Value] = pl
            .get("colocaciones")
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice);
        for (i, c) in colocaciones.iter().enumerate() {
            let id = c.get("pieza").and_then(Value::as_str).unwrap_or("?");
            let (Some(x), Some(y)) = (ent(c, "x"), ent(c, "y")) else {
                continue;
            };
            let girada = c.get("girada").and_then(Value::as_bool) == Some(true);
            let (a, b) = piezas
                .iter()
                .find(|p| p.0 == id)
                .map_or((0, 0), |p| if girada { (p.2, p.1) } else { (p.1, p.2) });
            let r = Rect {
                x0: x * f,
                y0: y * f,
                x1: (x + a) * f,
                y1: (y + b) * f,
            };
            minx = minx.min(r.x0);
            maxx = maxx.max(r.x1);
            arriba = arriba.max(r.y1);
            abajo = abajo.min(r.y0);
            let titulo = format!(
                "colocación {i}: {id} en ({x}, {y}){} [{x},{}]×[{y},{}]",
                if girada { " girada" } else { "" },
                x + a,
                y + b
            );
            figuras.rect(r, "pieza", &titulo);
            let t = (a.min(b) * f / 3).clamp(1, letra);
            figuras.texto(r.x0 + t / 3, r.y0 + b * f / 2 - t / 3, t, id);
        }
        // La plancha ocupa [abajo, arriba] en y: se desplaza para que todo quepa.
        l.desplazamiento += arriba - h;
        l.texto(0, h + letra / 3, letra, &format!("plancha {k}"));
        l.rect(
            Rect {
                x0: 0,
                y0: 0,
                x1: w,
                y1: h,
            },
            "plancha",
            "",
        );
        l.rect(util, "util", "área útil");
        if let Some(a) = pl.get("arbol") {
            arbol(&mut l, a, util, f, 1);
        }
        let _ = writeln!(
            l.cuerpo,
            "<g transform=\"translate(0 {})\">\n{}</g>",
            l.desplazamiento, figuras.cuerpo
        );
        l.desplazamiento += h - abajo + separacion;
    }
    let ancho = maxx - minx;
    let alto = l.desplazamiento.max(h);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{px}\" height=\"{py}\" viewBox=\"{minx} 0 {ancho} {alto}\" font-family=\"sans-serif\">\n\
<style>\n\
.plancha {{ fill: #f4efe4; stroke: #555; stroke-width: 1; vector-effect: non-scaling-stroke; }}\n\
.util {{ fill: none; stroke: #999; stroke-width: 1; vector-effect: non-scaling-stroke; stroke-dasharray: 4 3; }}\n\
.nodo {{ fill: none; stroke: #2a6fdb; stroke-width: 1; vector-effect: non-scaling-stroke; }}\n\
.desperdicio {{ fill: #c8c8c8; fill-opacity: 0.6; stroke: #888; stroke-width: 1; vector-effect: non-scaling-stroke; }}\n\
.pieza {{ fill: #e9a23b; fill-opacity: 0.7; stroke: #7a4a00; stroke-width: 1; vector-effect: non-scaling-stroke; }}\n\
</style>\n{}</svg>\n",
        l.cuerpo,
        px = ANCHO_PX,
        py = (alto * ANCHO_PX / ancho.max(1)).clamp(1, 1_000_000),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn una_figura_por_colocacion_con_y_invertida() {
        let ped = json!({
            "id": "p", "plancha": { "ancho": 100, "alto": 50 },
            "piezas": [ { "id": "A", "ancho": 10, "alto": 20 } ]
        });
        let sol = json!({
            "pedido": "p",
            "planchas": [
                { "colocaciones": [
                    { "pieza": "A", "x": 0, "y": 0, "girada": false },
                    { "pieza": "A", "x": 30, "y": 5, "girada": true }
                ] },
                { "colocaciones": [ { "pieza": "A", "x": 95, "y": 0, "girada": false } ] }
            ],
            "aprovechamiento": { "num": 600, "den": 10000 }
        });
        let s = dibujar(&ped, &sol);
        assert_eq!(s.matches("class=\"pieza\"").count(), 3);
        assert_eq!(s.matches("class=\"plancha\"").count(), 2);
        // Escala 10 (lado mínimo 1000). A girada: huella 20×10 en (30, 5),
        // dibujada como 200×100 en x = 300 e y_svg = (50 − 5 − 10)·10 = 350.
        assert!(s.contains("x=\"300\" y=\"350\" width=\"200\" height=\"100\""));
        assert!(s.contains("[30,50]×[5,15]"));
        assert!(s.contains("6.00%"));
        // La pieza que se sale de la plancha amplía el dibujo.
        assert!(s.contains("viewBox=\"0 0 1050 "));
    }

    #[test]
    fn soporta_basura() {
        let s = dibujar(
            &json!(1),
            &json!({ "planchas": [ { "colocaciones": [ { "pieza": "<x>", "x": 1, "y": 2 } ] } ] }),
        );
        assert!(s.contains("&lt;x&gt;"));
    }
}
