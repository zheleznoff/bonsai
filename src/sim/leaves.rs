use crate::bonsai::BonsaiTree;
use crate::rng::Rng;
use crate::sim::wind::WindField;

const FALLING_GLYPHS: &[char] = &[',', '\'', '-', '/', '\\', '~', '.'];
const SETTLED_GLYPHS: &[char] = &[',', '.', '\'', '~', '_'];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeafState {
    Falling,
    SettledSoil,
    SettledGround,
}

#[derive(Debug, Clone)]
pub struct FallingLeaf {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub in_front: bool,
    pub fall_speed: f32,
    pub flutter_phase: f32,
    pub flutter_freq: f32,
    pub flutter_amp: f32,
    pub tumble_phase: f32,
    pub tumble_speed: f32,
    pub tint: f32,
    pub state: LeafState,
    pub age: f32,
    pub settle_age: f32,
    pub max_settle: f32,
    pub settled_glyph: char,
}

impl FallingLeaf {
    pub fn glyph(&self) -> char {
        match self.state {
            LeafState::Falling => {
                let idx = ((self.tumble_phase.rem_euclid(std::f32::consts::TAU)
                    / std::f32::consts::TAU)
                    * FALLING_GLYPHS.len() as f32) as usize;
                FALLING_GLYPHS[idx.min(FALLING_GLYPHS.len() - 1)]
            }
            LeafState::SettledSoil | LeafState::SettledGround => self.settled_glyph,
        }
    }

    pub fn alpha(&self) -> f32 {
        match self.state {
            LeafState::Falling => (self.age / 0.25).clamp(0.35, 1.0),
            LeafState::SettledSoil | LeafState::SettledGround => {
                let remaining = self.max_settle - self.settle_age;
                if remaining < 5.5 {
                    (remaining / 5.5).clamp(0.0, 1.0)
                } else {
                    0.88
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct LeafSystem {
    pub leaves: Vec<FallingLeaf>,
    spawn_accumulator: f32,
    max_active: usize,
}

impl LeafSystem {
    pub fn new() -> Self {
        Self {
            leaves: Vec::with_capacity(64),
            spawn_accumulator: 0.4,
            max_active: 56,
        }
    }

    pub fn clear(&mut self) {
        self.leaves.clear();
        self.spawn_accumulator = 0.3;
    }

    pub fn seed_initial_fallen(&mut self, tree: &BonsaiTree, rng: &mut Rng) {
        let ground_y = tree.pot.ground_y();
        let initial_count = rng.usize(5) + 4;
        for _ in 0..initial_count {
            let on_soil = rng.chance(0.45);
            let (x, y, state) = if on_soil {
                (
                    rng.range(-tree.pot.half_width + 0.9, tree.pot.half_width - 0.9),
                    rng.range(-0.05, 0.25),
                    LeafState::SettledSoil,
                )
            } else {
                let span = (tree.bounds.1 - tree.bounds.0).max(16.0) * 0.55;
                (
                    rng.range(-span, span),
                    ground_y + rng.range(0.0, 0.15),
                    LeafState::SettledGround,
                )
            };
            self.leaves.push(FallingLeaf {
                x,
                y,
                vx: 0.0,
                vy: 0.0,
                in_front: true,
                fall_speed: rng.range(0.75, 1.25),
                flutter_phase: rng.range(0.0, std::f32::consts::TAU),
                flutter_freq: rng.range(1.6, 3.1),
                flutter_amp: rng.range(0.6, 1.5),
                tumble_phase: rng.range(0.0, std::f32::consts::TAU),
                tumble_speed: rng.range(1.4, 3.2),
                tint: rng.f32(),
                state,
                age: 5.0,
                settle_age: rng.range(0.0, 12.0),
                max_settle: rng.range(22.0, 44.0),
                settled_glyph: *rng.choose(SETTLED_GLYPHS),
            });
        }
    }

    pub fn step<F>(
        &mut self,
        dt: f32,
        leaf_rate: f32,
        tree: &mut BonsaiTree,
        wind: &WindField,
        world_x_bounds: (f32, f32),
        rng: &mut Rng,
        mut pick_spawn_point: F,
    ) where
        F: FnMut(&mut BonsaiTree, &mut Rng) -> Option<(f32, f32, bool)>,
    {
        if dt <= 0.0 {
            return;
        }

        for branch in &mut tree.branches {
            for pad in &mut branch.pads {
                if pad.fullness < 1.0 {
                    pad.fullness = (pad.fullness + dt * 0.018).min(1.0);
                }
            }
        }

        if leaf_rate > 0.01 && self.leaves.len() < self.max_active {
            let wind_boost = 1.0 + wind.current_strength().powf(1.45) * 2.2;
            let base_rate = 0.42 * leaf_rate * wind_boost;
            self.spawn_accumulator += base_rate * dt * rng.range(0.65, 1.35);

            let mut spawned = 0;
            while self.spawn_accumulator >= 1.0
                && self.leaves.len() < self.max_active
                && spawned < 3
            {
                self.spawn_accumulator -= 1.0;
                if let Some((sx, sy, in_front)) = pick_spawn_point(tree, rng) {
                    let (wx, wy) = wind.sample(sx, sy);
                    self.leaves.push(FallingLeaf {
                        x: sx,
                        y: sy,
                        vx: wx * 0.65 + rng.range(-0.35, 0.35),
                        vy: wy * 0.25 - rng.range(0.15, 0.45),
                        in_front,
                        fall_speed: rng.range(0.68, 1.28),
                        flutter_phase: rng.range(0.0, std::f32::consts::TAU),
                        flutter_freq: rng.range(1.5, 3.0),
                        flutter_amp: rng.range(0.75, 1.85),
                        tumble_phase: rng.range(0.0, std::f32::consts::TAU),
                        tumble_speed: rng.range(1.2, 3.4) * rng.sign(),
                        tint: rng.f32(),
                        state: LeafState::Falling,
                        age: 0.0,
                        settle_age: 0.0,
                        max_settle: rng.range(18.0, 42.0),
                        settled_glyph: *rng.choose(SETTLED_GLYPHS),
                    });
                    spawned += 1;
                } else {
                    break;
                }
            }
            if self.spawn_accumulator > 2.5 {
                self.spawn_accumulator = 2.5;
            }
        }

        let ground_y = tree.pot.ground_y();
        let pot_inner_hw = (tree.pot.half_width - 0.65).max(1.0);
        let sqrt_dt = dt.sqrt();

        for leaf in &mut self.leaves {
            leaf.age += dt;
            match leaf.state {
                LeafState::Falling => {
                    let (wx, wy) = wind.sample(leaf.x, leaf.y);

                    leaf.flutter_phase +=
                        leaf.flutter_freq * dt + rng.normal() * 0.35 * sqrt_dt;
                    let flutter_x = leaf.flutter_phase.sin() * leaf.flutter_amp;
                    let flutter_lift = (leaf.flutter_phase * 2.0).cos().abs() * 0.32;

                    let target_vx = wx * 2.75 + flutter_x;
                    let target_vy = -leaf.fall_speed + wy * 0.85 + flutter_lift;

                    let drag = (2.2 * dt).min(1.0);
                    leaf.vx += (target_vx - leaf.vx) * drag;
                    leaf.vy += (target_vy - leaf.vy) * drag;

                    let prev_y = leaf.y;
                    leaf.x += leaf.vx * dt;
                    leaf.y += leaf.vy * dt;

                    leaf.tumble_phase +=
                        (leaf.tumble_speed + wx * 1.4 + leaf.flutter_phase.cos() * 1.2) * dt;

                    let soil_y = 0.15;
                    if prev_y >= soil_y
                        && leaf.y <= soil_y
                        && leaf.x.abs() <= pot_inner_hw
                        && rng.chance(0.58)
                    {
                        leaf.y = soil_y + rng.range(-0.1, 0.12);
                        leaf.vx = 0.0;
                        leaf.vy = 0.0;
                        leaf.state = LeafState::SettledSoil;
                        continue;
                    }

                    if leaf.y <= ground_y + 0.05 {
                        leaf.y = ground_y + rng.range(0.0, 0.12);
                        leaf.vx = 0.0;
                        leaf.vy = 0.0;
                        leaf.state = LeafState::SettledGround;
                    }
                }
                LeafState::SettledSoil | LeafState::SettledGround => {
                    leaf.settle_age += dt;
                    let (wx, _) = wind.sample(leaf.x, leaf.y);
                    if wx.abs() > 0.82 && rng.chance(0.18 * dt) {
                        if leaf.state == LeafState::SettledGround {
                            leaf.x += wx * 0.45 * dt;
                            if wx.abs() > 1.18 && rng.chance(0.35 * dt) {
                                leaf.state = LeafState::Falling;
                                leaf.vy = rng.range(0.35, 0.75);
                                leaf.vx = wx * 1.8;
                                leaf.y += 0.25;
                            }
                        }
                    }
                }
            }
        }

        let min_x = world_x_bounds.0 - 6.0;
        let max_x = world_x_bounds.1 + 6.0;
        self.leaves.retain(|leaf| {
            let in_x = leaf.x >= min_x && leaf.x <= max_x;
            let alive = match leaf.state {
                LeafState::Falling => leaf.age < 45.0,
                LeafState::SettledSoil | LeafState::SettledGround => {
                    leaf.settle_age < leaf.max_settle
                }
            };
            in_x && alive
        });
    }
}

impl Default for LeafSystem {
    fn default() -> Self {
        Self::new()
    }
}
