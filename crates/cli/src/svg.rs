//! Dibujo SVG de una solución: las planchas una debajo de otra, en las unidades
//! del pedido y sin escalar.
//!
//! Los identificadores (`judge/FORMATO.md` §1) no llevan caracteres que haya
//! que escapar en XML.

use std::fmt::Write as _;

use retall_core::{Placement, Solution};

use crate::format::NamedOrder;

/// Ancho con el que se muestra el dibujo, en píxeles.
const SCREEN_WIDTH: u64 = 800;

/// La mitad exacta de `n`, como la escribe SVG.
fn half(n: u64) -> String {
    let decimal = if n.is_multiple_of(2) { "" } else { ".5" };
    format!("{}{decimal}", n / 2)
}

/// Aprovechamiento truncado a centésimas de punto (`judge/FORMATO.md` §4).
fn percentage(num: u64, den: u64) -> String {
    // Sin planchas no hay área; el producto de dos `u64` cabe en `u128`.
    let hundredths = (u128::from(num) * 10_000)
        .checked_div(u128::from(den))
        .unwrap_or(0);
    format!("{}.{:02}%", hundredths / 100, hundredths % 100)
}

/// Si una línea de `chars` caracteres monoespaciados de cuerpo `font` cabe en
/// `width` × `height`, contando 0,7 em por carácter y 1,2 em de alto.
fn fits(chars: usize, font: u64, width: u64, height: u64) -> bool {
    let needed = u64::try_from(chars)
        .ok()
        .and_then(|n| n.checked_mul(font))
        .and_then(|n| n.checked_mul(7));
    let room = width.checked_mul(10);
    let line = font.checked_mul(12);
    let tall = height.checked_mul(10);
    matches!((needed, room, line, tall), (Some(n), Some(r), Some(l), Some(t)) if n <= r && l <= t)
}

/// Escribe el `<rect>` de una colocación y, si cabe, su etiqueta. `None` si la
/// colocación se sale de la plancha.
fn piece(
    out: &mut String,
    named: &NamedOrder,
    p: &Placement,
    sheet_height: u64,
    font: u64,
) -> Option<()> {
    let id = &named.piece_ids[p.piece];
    let piece = named.order.pieces()[p.piece];
    let (width, height) = if p.rotated {
        (piece.height.0, piece.width.0)
    } else {
        (piece.width.0, piece.height.0)
    };
    let (width, height) = (u64::from(width), u64::from(height));
    let (x, y) = (u64::from(p.x.0), u64::from(p.y.0));
    let top = sheet_height.checked_sub(y)?.checked_sub(height)?;
    let turned = if p.rotated { " girada" } else { "" };
    writeln!(
        out,
        r#"<rect class="pieza" x="{x}" y="{top}" width="{width}" height="{height}"><title>{id} x={x} y={y}{turned}</title></rect>"#
    )
    .ok()?;
    let mark = if p.rotated { " (90°)" } else { "" };
    let label = format!("{id}{mark}");
    if fits(label.chars().count(), font, width, height) {
        let center_x = half(x.checked_mul(2)?.checked_add(width)?);
        let center_y = half(top.checked_mul(2)?.checked_add(height)?);
        writeln!(
            out,
            r#"<text class="etiqueta" x="{center_x}" y="{center_y}">{label}</text>"#
        )
        .ok()?;
    }
    Some(())
}

/// Dibuja la solución de un pedido. `None` si una medida del dibujo no cabe en
/// un entero.
pub(crate) fn draw(named: &NamedOrder, solution: &Solution) -> Option<String> {
    let order = &named.order;
    let margins = order.margins();
    let (usable_width, usable_height) = (order.usable_width().0, order.usable_height().0);
    let width = u64::from(usable_width.checked_add(margins.left.0)?)
        .checked_add(u64::from(margins.right.0))?;
    let height = u64::from(usable_height.checked_add(margins.bottom.0)?)
        .checked_add(u64::from(margins.top.0))?;

    // El texto va en proporción al ancho de la plancha.
    let font = (width / 50).max(1);
    let line = font.checked_mul(2)?;
    let header = line.checked_mul(4)?;
    let block = height.checked_add(line)?;
    let sheets = u64::try_from(solution.sheets().len()).ok()?;
    let total = sheets.checked_mul(block)?.checked_add(header)?;
    let screen_height = total.checked_mul(SCREEN_WIDTH)?.div_ceil(width);

    let mut out = String::new();
    writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {total}" width="{SCREEN_WIDTH}" height="{screen_height}" font-family="monospace" font-size="{font}">"#
    )
    .ok()?;
    out.push_str(concat!(
        "<style>",
        "rect{stroke:#333;stroke-width:1;vector-effect:non-scaling-stroke}",
        ".lamina{fill:#bbb}.util{fill:#fff}.pieza{fill:#9ecae1}",
        ".etiqueta{text-anchor:middle;dominant-baseline:central;pointer-events:none}",
        "</style>\n",
    ));
    let used = percentage(solution.used_area().0, solution.available_area().0);
    for (row, text) in [
        format!("Pedido: {}", named.id),
        format!("Planchas: {sheets}"),
        format!("Aprovechamiento: {used}"),
    ]
    .iter()
    .enumerate()
    {
        let y = u64::try_from(row).ok()?.checked_add(1)?.checked_mul(line)?;
        writeln!(out, r#"<text class="cabecera" x="0" y="{y}">{text}</text>"#).ok()?;
    }

    // Cada plancha empieza debajo de la línea con su número.
    let mut offset = header.checked_add(line)?;
    for (number, sheet) in solution.sheets().iter().enumerate() {
        writeln!(
            out,
            r#"<g class="plancha" transform="translate(0 {offset})">"#
        )
        .ok()?;
        writeln!(
            out,
            r#"<text class="numero" x="0" y="-{}">Plancha {number}</text>"#,
            half(font)
        )
        .ok()?;
        writeln!(
            out,
            r#"<rect class="lamina" x="0" y="0" width="{width}" height="{height}"/>"#
        )
        .ok()?;
        writeln!(
            out,
            r#"<rect class="util" x="{}" y="{}" width="{usable_width}" height="{usable_height}"/>"#,
            margins.left.0, margins.top.0
        )
        .ok()?;
        for p in &sheet.placements {
            piece(&mut out, named, p, height, font)?;
        }
        out.push_str("</g>\n");
        offset = offset.checked_add(block)?;
    }
    out.push_str("</svg>\n");
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::{fits, half, percentage};

    #[test]
    fn shows_the_truncated_percentage() {
        assert_eq!(percentage(460_000, 1_319_200), "34.86%");
        assert_eq!(percentage(1_774_700, 3_298_000), "53.81%");
        assert_eq!(percentage(1, 1), "100.00%");
        assert_eq!(percentage(0, 0), "0.00%");
    }

    #[test]
    fn centres_and_fits_labels() {
        assert_eq!(half(830), "415");
        assert_eq!(half(831), "415.5");
        assert!(fits(10, 20, 140, 24));
        assert!(!fits(10, 20, 139, 24));
        assert!(!fits(10, 20, 140, 23));
    }
}
