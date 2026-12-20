# bonsai

A slow, meditative, zero-dependency procedural ASCII bonsai animation for the terminal, written in Rust.

Every launch grows a brand-new tree guided by centuries-old Japanese bonsai gardening principles, swaying organically in a non-repeating stochastic breeze while slowly shedding drifting leaves across the pot and tabletop.

## Traditional Bonsai Principles Implemented

Rather than drawing a random fractal or fixed ASCII template, `bonsai` encodes foundational horticultural and artistic rules established by bonsai masters:

- **Classical Styles (`--style`)**:
  - **Moyogi** (*Informal Upright*): Sinuous S-curved trunk whose apex returns directly above the root base for visual stability; branches attach strictly to the **outside of bends**.
  - **Chokkan** (*Formal Upright*): Ramrod-straight vertical trunk with steady taper, balanced radial roots, and layered horizontal pads.
  - **Shakan** (*Slanting*): Trunk leaning at a decisive angle, anchored by visibly heavier opposing surface roots and a counter-balancing lower bough.
  - **Fukinagashi** (*Windswept*): Trunk and every branch sculpted to stream in a single prevailing wind direction over a shallow tray pot.
  - **Bunjingi** (*Literati*): Tall, slender calligraphic trunk with an elevated bare lower trunk, generous negative space (*ma*), and sparse downward-sweeping crown clouds (*otoshieda*).
  - **Han-Kengai** (*Semi-Cascade*): Trunk arcing out over the rim of a tall cascade container on a wooden display stand, dipping level with or slightly below the rim while staying above the pot base.
  - **Hokidachi** (*Broom*): Straight lower trunk dividing at ~1/3 height into a radiating fan of fine ramified boughs supporting an umbrella-like domed canopy.
- **Nebari (Surface Root Flare)**: Exposed radial roots grip the soil mound and flare more strongly opposite the direction of any trunk lean.
- **Tachiagari & The One-Third Rule**: The lower ~1/3 of upright trunks remains bare (*tachiagari*) to showcase root flare, bark texture, and initial trunk movement before the first structural branch (*ichi-no-eda*) emerges.
- **Monotonic Trunk Taper (*Konari*)**: Trunk caliper narrows strictly monotonically from a flared base (roughly 1/6–1/10 of tree height) to the apex—inverse taper is never permitted.
- **Alternating Branch Placement & Defect Avoidance**: Primary branches strictly alternate (left, right, rear) with staggered heights and decreasing vertical spacing toward the crown. Opposite **bar branches** are avoided, and rear branches (*ushiro-eda*) are shaded deeper behind the trunk for 3D depth.
- **Scalene Triangle Silhouette & Cloud Pads (*Kumo*)**: Overall canopy silhouette forms an asymmetric scalene triangle (*Heaven*, *Man*, *Earth*). Secondary twigs fan horizontally into flat-bottomed, domed foliage clouds separated by open negative space (*ma* — "room for birds to fly through").
- **Harmonized Pot Proportions & Off-Center Planting**: Container shape, width (~2/3–3/4 of height), and depth are matched to each style. Trees are planted off-center (rule of thirds) so the canopy flows into the wider open expanse of the pot.

## Non-Repeating Organic Motion

Animation never loops or replays fixed keyframes:

- **Multi-Scale Stochastic Wind**: Combines a mean-reverting Ornstein–Uhlenbeck ambient breeze, Poisson-spaced travelling wind gusts with smooth rise/decay envelopes, and six irrational-frequency turbulence oscillators whose phases undergo continuous random walks.
- **Hierarchical Cantilever Sway**: Each branch oscillates on its own damped spring driven by the live wind at its tip, producing subtle, out-of-phase organic sway while keeping the root base grounded.
- **Slow Leaf Shedding & Drift**: Leaves detach gradually from outer foliage pad edges (with gusts gently shaking loose a few more), flutter and tumble through pure ASCII glyphs under local wind + aerodynamic lift, and settle softly on the mossy soil or display table before slowly fading away as the canopy quietly replenishes.

## Installation

### 1. Install with Cargo (directly from GitHub)
```bash
cargo install --git https://github.com/zheleznoff/bonsai.git
```

Once installed, run `bonsai` from anywhere in your terminal:
```bash
bonsai
```

### 2. Prebuilt Binaries (GitHub Releases)
Download the archive for your platform from [Releases](https://github.com/zheleznoff/bonsai/releases), extract it, and move `bonsai` onto your `PATH` (for example `/usr/local/bin` or `~/.local/bin`):

```bash
tar -xzf bonsai-v0.1.0-aarch64-apple-darwin.tar.gz
sudo mv bonsai-v0.1.0-aarch64-apple-darwin/bonsai /usr/local/bin/
bonsai
```

### 3. Build from Source
```bash
cargo build --release
cargo install --path .
```

## CLI Options

```bash
bonsai [OPTIONS]
```

| Flag | Default | Description |
| --- | --- | --- |
| `--style <name>` | `random` | Classical style: `random`, `moyogi`, `chokkan`, `shakan`, `fukinagashi`, `bunjingi`, `han-kengai`, `hokidachi` |
| `--seed <u64>` | entropy | Deterministic seed to reproduce a specific bonsai tree |
| `-p, --palette <name>` | `jade` | Color palette: `jade`, `maple`, `sakura`, `pine`, `ink` |
| `-w, --wind <num>` | `1.0` | Wind strength multiplier (`0.0 .. 3.0`) |
| `-l, --leaves <num>` | `1.0` | Leaf shedding rate multiplier (`0.0 .. 3.0`) |
| `-s, --speed <num>` | `1.0` | Playback speed multiplier (`0.15 .. 4.0`) |
| `--fps <num>` | `60` | Target frame rate (`15 .. 120`) |
| `-t, --transparent` | off | Transparent terminal background (glyphs only) |
| `-k, --keep-awake` | off | Prevent display sleep / idle lock while running (`--caffeine` alias; uses `caffeinate` on macOS and `systemd-inhibit` on Linux) |
| `--hud` | auto | Always display the bottom status bar |
| `--no-hud` | auto | Hide the initial status bar on startup |
| `--list-palettes` | — | Print available color palettes |
| `--list-styles` | — | Print classical bonsai styles and descriptions |
| `-V, --version` | — | Print version information |
| `-h, --help` | — | Print help information |

### Examples
```bash
bonsai
bonsai --palette maple --wind 1.3
bonsai --style fukinagashi --palette pine --keep-awake
bonsai --style bunjingi --palette ink --transparent --no-hud
bonsai --style han-kengai --palette sakura --leaves 1.5
```

## Interactive Controls

- `r` / `Enter` — grow a brand-new random bonsai tree
- `s` — cycle through all seven classical bonsai styles
- `c` or `1`–`5` — switch color palette (`jade`, `maple`, `sakura`, `pine`, `ink`)
- `g` — trigger a gentle passing wind gust
- `b` — toggle ambient background / transparent terminal background
- `+` / `-` (or `↑` / `↓`) — speed up / slow down animation (`0` resets to `1.0x`)
- `Space` — pause / resume
- `h` — pin / hide status bar
- `q` / `Esc` / `Ctrl+C` — quit

## Publishing a Release

Pushing a version tag (`v*`) triggers GitHub Actions to build and attach release archives for macOS (Apple Silicon & Intel) and Linux to GitHub Releases:

```bash
git tag v0.1.0
git push origin main --tags
```

## License

[MIT](LICENSE)
