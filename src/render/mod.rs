mod ansi;
mod hud;
mod shader;

use std::io::{self, Write};

use crate::palette::{Palette, Rgb};
use crate::sim::BonsaiSim;

use hud::HudOverlay;
use shader::shade_cell;

pub struct RenderConfig {
    pub use_background: bool,
    pub hud_alpha: f32,
    pub paused: bool,
    pub keep_awake: bool,
    pub speed: f32,
}

pub struct Renderer {
    buf: Vec<u8>,
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            buf: Vec::with_capacity(256 * 1024),
        }
    }

    pub fn render_frame(
        &mut self,
        sim: &BonsaiSim,
        palette: &Palette,
        cfg: &RenderConfig,
    ) -> &[u8] {
        self.buf.clear();
        self.buf.extend_from_slice(ansi::BEGIN_SYNC_FRAME);

        let w = sim.width();
        let h = sim.height();
        let cells = sim.cells();

        let hud = HudOverlay::build(w, h, sim.style(), sim.wind_label(), palette.name, cfg);

        let mut last_fg: Option<Rgb> = None;
        let mut last_bg: Option<Option<Rgb>> = None;

        for y in 0..h {
            let row_offset = y * w;
            let row_frac = if h > 1 {
                y as f32 / (h - 1) as f32
            } else {
                0.0
            };
            let is_hud_row = y + 1 == h && hud.is_some();

            for x in 0..w {
                let mut shaded = shade_cell(
                    cells[row_offset + x],
                    palette,
                    row_frac,
                    cfg.use_background,
                );

                if is_hud_row {
                    if let Some(ref overlay) = hud {
                        overlay.apply_to_cell(x, palette, &mut shaded);
                    }
                }

                if last_bg != Some(shaded.bg) {
                    match shaded.bg {
                        Some(c) => ansi::push_bg_rgb(&mut self.buf, c),
                        None => self.buf.extend_from_slice(ansi::RESET_BG),
                    }
                    last_bg = Some(shaded.bg);
                }

                if shaded.ch != ' ' && last_fg != Some(shaded.fg) {
                    ansi::push_fg_rgb(&mut self.buf, shaded.fg);
                    last_fg = Some(shaded.fg);
                }

                ansi::push_char(&mut self.buf, shaded.ch);
            }

            if y + 1 < h {
                self.buf.extend_from_slice(b"\r\n");
            }
        }

        self.buf.extend_from_slice(ansi::END_SYNC_FRAME);
        &self.buf
    }

    pub fn flush_to_stdout(
        &mut self,
        sim: &BonsaiSim,
        palette: &Palette,
        cfg: &RenderConfig,
    ) -> io::Result<()> {
        let frame = self.render_frame(sim, palette, cfg);
        let mut stdout = io::stdout().lock();
        stdout.write_all(frame)?;
        stdout.flush()
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}
