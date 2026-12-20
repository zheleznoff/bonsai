use crate::bonsai::BonsaiStyle;
use crate::palette::{find_palette_index, PALETTES};
use crate::sim::SimParams;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudMode {
    Auto,
    Always,
    Hidden,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub palette_idx: usize,
    pub speed: f32,
    pub fps: u32,
    pub use_background: bool,
    pub keep_awake: bool,
    pub hud_mode: HudMode,
    pub sim_params: SimParams,
    pub snapshot_steps: Option<usize>,
    pub snapshot_size: Option<(usize, usize)>,
    pub snapshot_plain: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            palette_idx: 0,
            speed: 1.0,
            fps: 60,
            use_background: true,
            keep_awake: false,
            hud_mode: HudMode::Auto,
            sim_params: SimParams::default(),
            snapshot_steps: None,
            snapshot_size: None,
            snapshot_plain: false,
        }
    }
}

pub enum CliAction {
    Run(AppConfig),
    ShowHelp,
    ShowVersion,
    ListPalettes,
    ListStyles,
}

pub fn parse_args<I>(args: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = String>,
{
    let mut cfg = AppConfig::default();
    let mut iter = args.into_iter();

    while let Some(raw) = iter.next() {
        let (flag, inline_val) = match raw.split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (raw, None),
        };

        let mut take_val = |name: &str| -> Result<String, String> {
            match inline_val.clone() {
                Some(v) if !v.is_empty() => Ok(v),
                _ => iter
                    .next()
                    .ok_or_else(|| format!("Missing value for {}", name)),
            }
        };

        match flag.as_str() {
            "-h" | "--help" => return Ok(CliAction::ShowHelp),
            "-V" | "--version" => return Ok(CliAction::ShowVersion),
            "--list-palettes" => return Ok(CliAction::ListPalettes),
            "--list-styles" => return Ok(CliAction::ListStyles),
            "--style" => {
                let val = take_val("--style")?;
                if val.eq_ignore_ascii_case("random") {
                    cfg.sim_params.requested_style = None;
                } else {
                    cfg.sim_params.requested_style = Some(BonsaiStyle::parse(&val).ok_or_else(
                        || {
                            format!(
                                "Unknown style '{}'. Use --list-styles to see traditional bonsai styles.",
                                val
                            )
                        },
                    )?);
                }
            }
            "--seed" => {
                let val = take_val("--seed")?;
                let parsed: u64 = val
                    .parse()
                    .map_err(|_| format!("Invalid seed '{}'", val))?;
                cfg.sim_params.initial_seed = Some(parsed);
            }
            "-p" | "--palette" => {
                let val = take_val("--palette")?;
                cfg.palette_idx = find_palette_index(&val).ok_or_else(|| {
                    format!(
                        "Unknown palette '{}'. Use --list-palettes to see available themes.",
                        val
                    )
                })?;
            }
            "-s" | "--speed" => {
                let val = take_val("--speed")?;
                let parsed: f32 = val
                    .parse()
                    .map_err(|_| format!("Invalid speed '{}'", val))?;
                cfg.speed = parsed.clamp(0.15, 4.0);
            }
            "-w" | "--wind" => {
                let val = take_val("--wind")?;
                let parsed: f32 = val
                    .parse()
                    .map_err(|_| format!("Invalid wind intensity '{}'", val))?;
                cfg.sim_params.wind_intensity = parsed.clamp(0.0, 3.0);
            }
            "-l" | "--leaves" => {
                let val = take_val("--leaves")?;
                let parsed: f32 = val
                    .parse()
                    .map_err(|_| format!("Invalid leaf rate '{}'", val))?;
                cfg.sim_params.leaf_rate = parsed.clamp(0.0, 3.0);
            }
            "--fps" => {
                let val = take_val("--fps")?;
                let parsed: u32 = val.parse().map_err(|_| format!("Invalid fps '{}'", val))?;
                cfg.fps = parsed.clamp(15, 120);
            }
            "-t" | "--transparent" => {
                cfg.use_background = false;
            }
            "-k" | "--keep-awake" | "--caffeine" => {
                cfg.keep_awake = true;
            }
            "--hud" => {
                cfg.hud_mode = HudMode::Always;
            }
            "--no-hud" => {
                cfg.hud_mode = HudMode::Hidden;
            }
            "--snapshot" => {
                let val = inline_val
                    .or_else(|| iter.next())
                    .unwrap_or_else(|| "120".to_string());
                let steps: usize = val
                    .parse()
                    .map_err(|_| format!("Invalid snapshot steps '{}'", val))?;
                cfg.snapshot_steps = Some(steps);
            }
            "--snapshot-plain" => {
                cfg.snapshot_plain = true;
            }
            "--size" => {
                let val = take_val("--size")?;
                let (ws, hs) = val.split_once('x').ok_or_else(|| {
                    "Invalid --size format (expected WxH, e.g. 100x32)".to_string()
                })?;
                let w: usize = ws.parse().map_err(|_| "Invalid width in --size".to_string())?;
                let h: usize = hs
                    .parse()
                    .map_err(|_| "Invalid height in --size".to_string())?;
                cfg.snapshot_size = Some((w.max(20), h.max(10)));
            }
            other => {
                return Err(format!("Unknown argument '{}'. Use --help for usage.", other));
            }
        }
    }

    Ok(CliAction::Run(cfg))
}

pub fn print_version() {
    println!("bonsai {}", env!("CARGO_PKG_VERSION"));
}

pub fn print_palettes() {
    for p in PALETTES {
        println!("{:<10} {}", p.id, p.name);
    }
}

pub fn print_styles() {
    for &s in BonsaiStyle::ALL {
        println!("{:<13} {:<28} {}", s.id(), s.display_name(), s.description());
    }
}

pub fn print_help() {
    println!(
        "\
bonsai {} — procedural ASCII bonsai animation guided by traditional bonsai aesthetics

USAGE:
  bonsai [OPTIONS]

OPTIONS:
      --style <name>         Classical style: random (default), moyogi, chokkan, shakan,
                             fukinagashi, bunjingi, han-kengai, hokidachi
      --seed <u64>           Deterministic seed for reproducing a specific bonsai tree
  -p, --palette <name>       Color palette: jade (default), maple, sakura, pine, ink
  -w, --wind <num>           Wind strength multiplier (0.0 .. 3.0, default: 1.0)
  -l, --leaves <num>         Falling leaf rate multiplier (0.0 .. 3.0, default: 1.0)
  -s, --speed <num>          Playback speed multiplier (0.15 .. 4.0, default: 1.0)
      --fps <num>            Target frame rate (15 .. 120, default: 60)
  -t, --transparent          Use transparent terminal background (glyphs only)
  -k, --keep-awake           Prevent display sleep / idle lock while running (alias: --caffeine)
      --hud                  Always show the bottom status bar
      --no-hud               Hide the initial status bar on startup
      --list-palettes        List available color palettes
      --list-styles          List classical bonsai styles
  -V, --version              Print version information
  -h, --help                 Print this help message

CONTROLS:
  r / Enter                  Grow a brand-new random bonsai tree
  s                          Cycle classical bonsai style
  c / 1-5                    Switch color palette
  g                          Trigger a gentle passing wind gust
  b                          Toggle ambient background / transparent
  + / - (or Up / Down)       Adjust animation speed (0 resets to 1.0x)
  Space                      Pause / resume
  h                          Pin / hide status bar
  q / Esc / Ctrl+C           Quit",
        env!("CARGO_PKG_VERSION")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bonsai_flags() {
        let args = [
            "--style=fukinagashi",
            "--seed",
            "42",
            "--palette=maple",
            "--wind=1.5",
            "--leaves=0.8",
            "--speed=0.75",
            "--transparent",
            "--keep-awake",
            "--no-hud",
        ]
        .into_iter()
        .map(String::from);

        match parse_args(args).unwrap() {
            CliAction::Run(cfg) => {
                assert_eq!(cfg.sim_params.requested_style, Some(BonsaiStyle::Fukinagashi));
                assert_eq!(cfg.sim_params.initial_seed, Some(42));
                assert_eq!(cfg.palette_idx, 1);
                assert!((cfg.sim_params.wind_intensity - 1.5).abs() < 1e-6);
                assert!((cfg.sim_params.leaf_rate - 0.8).abs() < 1e-6);
                assert!((cfg.speed - 0.75).abs() < 1e-6);
                assert!(!cfg.use_background);
                assert!(cfg.keep_awake);
                assert_eq!(cfg.hud_mode, HudMode::Hidden);
            }
            _ => panic!("expected Run"),
        }
    }

    #[test]
    fn parses_info_actions() {
        assert!(matches!(
            parse_args(["--version".to_string()]).unwrap(),
            CliAction::ShowVersion
        ));
        assert!(matches!(
            parse_args(["--list-palettes".to_string()]).unwrap(),
            CliAction::ListPalettes
        ));
        assert!(matches!(
            parse_args(["--list-styles".to_string()]).unwrap(),
            CliAction::ListStyles
        ));
    }
}
