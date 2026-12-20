use crate::palette::{Palette, Rgb};
use crate::sim::{CellKind, SimCell};

#[derive(Debug, Clone, Copy)]
pub struct ShadedCell {
    pub ch: char,
    pub fg: Rgb,
    pub bg: Option<Rgb>,
}

#[inline]
pub fn shade_cell(
    cell: SimCell,
    palette: &Palette,
    row_frac: f32,
    use_background: bool,
) -> ShadedCell {
    let ambient_bg = palette.bg_top.lerp(palette.bg_bottom, row_frac);
    let mut bg = if use_background {
        Some(ambient_bg)
    } else {
        None
    };

    let s = cell.shade.clamp(0.0, 1.0);
    let t = cell.tint.clamp(0.0, 1.0);

    let (ch, fg) = match cell.kind {
        CellKind::Empty => (' ', ambient_bg),
        CellKind::WindWisp => (cell.ch, ambient_bg.lerp(palette.wisp, s)),
        CellKind::Table => (cell.ch, ambient_bg.lerp(palette.table, 0.35 + 0.65 * s)),
        CellKind::PotShadow => {
            let fg = palette.pot_shadow.lerp(palette.pot_body, s * 0.65);
            (cell.ch, fg)
        }
        CellKind::PotBody => {
            let body_col = palette.pot_shadow.lerp(palette.pot_body, s);
            if use_background {
                bg = Some(ambient_bg.lerp(body_col, 0.38));
            }
            let ch = if cell.ch == ' ' && !use_background {
                '.'
            } else {
                cell.ch
            };
            let fg = if cell.ch == ' ' && !use_background {
                palette.pot_shadow.lerp(palette.pot_body, s * 0.55)
            } else {
                palette.pot_body.lerp(palette.pot_rim, s * 0.8)
            };
            (ch, fg)
        }
        CellKind::PotRim => {
            let fg = palette.pot_body.lerp(palette.pot_rim, 0.35 + 0.65 * s);
            (cell.ch, fg)
        }
        CellKind::Soil => {
            let fg = palette.soil.scale(0.65 + 0.55 * s);
            (cell.ch, fg)
        }
        CellKind::Moss => {
            let fg = palette.soil.lerp(palette.moss, 0.45 + 0.55 * s);
            (cell.ch, fg)
        }
        CellKind::BarkBack => {
            let fg = palette.bark_shadow.lerp(palette.bark_mid, s * 0.65);
            (cell.ch, fg)
        }
        CellKind::Bark => {
            let fg = if s < 0.5 {
                palette.bark_shadow.lerp(palette.bark_mid, s * 2.0)
            } else {
                palette.bark_mid.lerp(palette.bark_light, (s - 0.5) * 2.0)
            };
            (cell.ch, fg)
        }
        CellKind::FoliageBack => {
            let fg = palette.foliage_back.lerp(palette.foliage_shadow, s);
            (cell.ch, fg)
        }
        CellKind::Foliage => {
            let base = if s < 0.38 {
                palette.foliage_shadow.lerp(palette.foliage_mid, s / 0.38)
            } else if s < 0.78 {
                palette
                    .foliage_mid
                    .lerp(palette.foliage_light, (s - 0.38) / 0.40)
            } else {
                palette
                    .foliage_light
                    .lerp(palette.foliage_accent, (s - 0.78) / 0.22)
            };
            let fg = base.lerp(palette.foliage_accent, t * 0.14 * s);
            (cell.ch, fg)
        }
        CellKind::FallingLeaf => {
            let leaf_col = palette.leaf_a.lerp(palette.leaf_b, t);
            let fg = leaf_col.scale(0.75 + 0.30 * s);
            (cell.ch, fg)
        }
        CellKind::SettledLeaf => {
            let leaf_col = palette.leaf_a.lerp(palette.leaf_b, t);
            let fg = ambient_bg.lerp(leaf_col.scale(0.82), s);
            (cell.ch, fg)
        }
    };

    ShadedCell { ch, fg, bg }
}
