use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

use crate::palette::PALETTES;
use crate::render::{RenderConfig, Renderer};
use crate::sim::BonsaiSim;
use crate::terminal::{InputEvent, KeepAwakeGuard, TerminalGuard};

use super::cli::{AppConfig, HudMode};

pub fn run(cfg: AppConfig) -> io::Result<()> {
    if let Some(steps) = cfg.snapshot_steps {
        run_snapshot(&cfg, steps)
    } else {
        run_interactive(cfg)
    }
}

fn run_snapshot(cfg: &AppConfig, steps: usize) -> io::Result<()> {
    let (w, h) = cfg.snapshot_size.unwrap_or((96, 30));
    let mut sim = BonsaiSim::with_params(w, h, cfg.sim_params);
    for _ in 0..steps {
        sim.step(0.05 * cfg.speed);
    }

    let mut stdout = io::stdout().lock();
    if cfg.snapshot_plain {
        let cells = sim.cells();
        for y in 0..sim.height() {
            let row_start = y * sim.width();
            let line: String = cells[row_start..row_start + sim.width()]
                .iter()
                .map(|c| c.ch)
                .collect();
            writeln!(stdout, "{}", line)?;
        }
        return stdout.flush();
    }

    let palette = &PALETTES[cfg.palette_idx];
    let mut renderer = Renderer::new();
    let render_cfg = RenderConfig {
        use_background: cfg.use_background,
        hud_alpha: if cfg.hud_mode == HudMode::Always {
            1.0
        } else {
            0.0
        },
        paused: false,
        keep_awake: cfg.keep_awake,
        speed: cfg.speed,
    };

    let frame = renderer.render_frame(&sim, palette, &render_cfg);
    stdout.write_all(frame)?;
    stdout.write_all(b"\n")?;
    stdout.flush()
}

fn run_interactive(cfg: AppConfig) -> io::Result<()> {
    let term = TerminalGuard::enter()?;
    let awake_guard = if cfg.keep_awake && term.is_tty() {
        Some(KeepAwakeGuard::acquire())
    } else {
        None
    };
    let keep_awake_active = awake_guard
        .as_ref()
        .map(KeepAwakeGuard::is_active)
        .unwrap_or(false);

    let (mut w, mut h) = term.size();
    let mut sim = BonsaiSim::with_params(w, h, cfg.sim_params);
    let mut renderer = Renderer::new();

    let mut state = InteractiveState::new(&cfg);
    let frame_duration = Duration::from_secs_f64(1.0 / cfg.fps as f64);
    let mut last_tick = Instant::now();

    loop {
        if term.should_terminate() {
            break;
        }

        let now = Instant::now();
        let raw_dt = now.duration_since(last_tick).as_secs_f32().min(0.1);
        last_tick = now;

        for event in term.poll_input() {
            if state.handle_event(event, &mut sim) {
                return Ok(());
            }
        }

        let (nw, nh) = term.size();
        if nw != w || nh != h {
            w = nw;
            h = nh;
            sim.resize(w, h);
        }

        if !state.paused {
            sim.step(raw_dt * state.speed);
        }

        state.update_hud_fade(raw_dt);

        let render_cfg = RenderConfig {
            use_background: state.use_background,
            hud_alpha: state.hud_alpha,
            paused: state.paused,
            keep_awake: keep_awake_active,
            speed: state.speed,
        };

        renderer.flush_to_stdout(&sim, &PALETTES[state.palette_idx], &render_cfg)?;

        if !term.is_tty() {
            break;
        }

        let elapsed = now.elapsed();
        if elapsed < frame_duration {
            thread::sleep(frame_duration - elapsed);
        }
    }

    Ok(())
}

struct InteractiveState {
    palette_idx: usize,
    speed: f32,
    use_background: bool,
    paused: bool,
    hud_pinned: bool,
    hud_timer: f32,
    hud_alpha: f32,
}

impl InteractiveState {
    fn new(cfg: &AppConfig) -> Self {
        let (hud_pinned, hud_timer, hud_alpha) = match cfg.hud_mode {
            HudMode::Always => (true, 0.0, 1.0),
            HudMode::Auto => (false, 5.0, 0.9),
            HudMode::Hidden => (false, 0.0, 0.0),
        };

        Self {
            palette_idx: cfg.palette_idx,
            speed: cfg.speed,
            use_background: cfg.use_background,
            paused: false,
            hud_pinned,
            hud_timer,
            hud_alpha,
        }
    }

    fn handle_event(&mut self, event: InputEvent, sim: &mut BonsaiSim) -> bool {
        match event {
            InputEvent::Quit => return true,
            InputEvent::TogglePause => {
                self.paused = !self.paused;
                self.hud_timer = 2.8;
            }
            InputEvent::Regenerate => {
                sim.regenerate(None);
                self.hud_timer = 3.2;
            }
            InputEvent::CycleStyle => {
                sim.cycle_style();
                self.hud_timer = 3.2;
            }
            InputEvent::TriggerGust => {
                sim.trigger_gust();
                self.hud_timer = 2.6;
            }
            InputEvent::NextPalette => {
                self.palette_idx = (self.palette_idx + 1) % PALETTES.len();
                self.hud_timer = 2.8;
            }
            InputEvent::SelectPalette(idx) => {
                if idx < PALETTES.len() {
                    self.palette_idx = idx;
                    self.hud_timer = 2.8;
                }
            }
            InputEvent::ToggleBackground => {
                self.use_background = !self.use_background;
                self.hud_timer = 2.8;
            }
            InputEvent::ToggleHud => {
                self.hud_pinned = !self.hud_pinned;
                self.hud_timer = 0.0;
            }
            InputEvent::SpeedUp => {
                self.speed = (self.speed + 0.15).min(4.0);
                self.hud_timer = 2.6;
            }
            InputEvent::SpeedDown => {
                self.speed = (self.speed - 0.15).max(0.15);
                self.hud_timer = 2.6;
            }
            InputEvent::ResetSpeed => {
                self.speed = 1.0;
                self.hud_timer = 2.6;
            }
        }
        false
    }

    fn update_hud_fade(&mut self, dt: f32) {
        if self.hud_pinned {
            self.hud_alpha = (self.hud_alpha + dt * 3.5).min(1.0);
        } else if self.hud_timer > 0.0 {
            self.hud_timer = (self.hud_timer - dt).max(0.0);
            let target = if self.hud_timer > 1.2 {
                1.0
            } else {
                (self.hud_timer / 1.2).clamp(0.0, 1.0)
            };
            self.hud_alpha += (target - self.hud_alpha) * (dt * 6.0).min(1.0);
        } else {
            self.hud_alpha = (self.hud_alpha - dt * 1.4).max(0.0);
        }
    }
}
