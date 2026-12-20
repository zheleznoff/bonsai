use crate::bonsai::BonsaiStyle;
use crate::palette::{Palette, Rgb};

use super::shader::ShadedCell;
use super::RenderConfig;

pub struct HudOverlay {
    chars: Vec<char>,
    start_x: usize,
    alpha: f32,
}

impl HudOverlay {
    pub fn build(
        width: usize,
        height: usize,
        style: BonsaiStyle,
        wind_label: &str,
        palette_name: &str,
        cfg: &RenderConfig,
    ) -> Option<Self> {
        if cfg.hud_alpha <= 0.02 || height < 5 || width < 28 {
            return None;
        }

        let state_label = if cfg.paused { "paused" } else { wind_label };
        let awake_tag = if cfg.keep_awake { " | awake" } else { "" };

        let full = format!(
            " * {} | {} | {} | {:.1}x{} | [r] regrow [s] style [c] theme [g] gust [b] bg [space] pause [h] hide [q] quit ",
            style.short_label(),
            state_label,
            palette_name,
            cfg.speed,
            awake_tag
        );
        let medium = format!(
            " * {} | {} | {}{} | [r] regrow [s] style [c] theme [g] gust [h] hide [q] quit ",
            style.short_label(),
            state_label,
            palette_name,
            awake_tag
        );
        let compact = format!(
            " * {} | {}{} | [r] regrow [s] style [c] theme [q] quit ",
            style.short_label(),
            state_label,
            awake_tag
        );
        let tiny = format!(
            " * {} | {}{} | [r] [s] [c] [q] ",
            style.short_label(),
            state_label,
            awake_tag
        );

        let max_len = width.saturating_sub(2);
        let text = if full.chars().count() <= max_len {
            full
        } else if medium.chars().count() <= max_len {
            medium
        } else if compact.chars().count() <= max_len {
            compact
        } else if tiny.chars().count() <= max_len {
            tiny
        } else {
            return None;
        };

        let chars: Vec<char> = text.chars().collect();
        let start_x = width.saturating_sub(chars.len() + 1);

        Some(Self {
            chars,
            start_x,
            alpha: cfg.hud_alpha.clamp(0.0, 1.0),
        })
    }

    #[inline]
    pub fn apply_to_cell(&self, x: usize, palette: &Palette, cell: &mut ShadedCell) {
        if x < self.start_x {
            return;
        }
        let idx = x - self.start_x;
        if idx >= self.chars.len() {
            return;
        }

        let hc = self.chars[idx];
        let base_bg: Rgb = cell.bg.unwrap_or(palette.bg_bottom);
        let hud_color = if hc == '*' || hc == '[' || hc == ']' {
            palette.hud_accent
        } else {
            palette.hud_fg
        };

        cell.fg = base_bg.lerp(hud_color, self.alpha);
        if hc != ' ' || self.alpha > 0.35 {
            cell.ch = hc;
        }
    }
}
