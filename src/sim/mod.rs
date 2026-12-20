pub mod leaves;
pub mod raster;
pub mod wind;

use crate::bonsai::{generate_bonsai, BonsaiStyle, BonsaiTree, DepthLayer};
use crate::rng::{entropy_seed, Rng};

use leaves::LeafSystem;
use raster::{deformed_branch_pos, deformed_tuft_pos, rasterize_scene, Viewport, WindWisp};
use wind::WindField;

pub use raster::{CellKind, SimCell};

#[derive(Debug, Clone, Copy)]
pub struct SimParams {
    pub requested_style: Option<BonsaiStyle>,
    pub initial_seed: Option<u64>,
    pub wind_intensity: f32,
    pub leaf_rate: f32,
}

impl Default for SimParams {
    fn default() -> Self {
        Self {
            requested_style: None,
            initial_seed: None,
            wind_intensity: 1.0,
            leaf_rate: 1.0,
        }
    }
}

pub struct BonsaiSim {
    width: usize,
    height: usize,
    params: SimParams,
    tree: BonsaiTree,
    wind: WindField,
    leaves: LeafSystem,
    wisps: Vec<WindWisp>,
    next_wisp_in: f32,
    rng: Rng,
    viewport: Viewport,
    cells: Vec<SimCell>,
    time: f32,
}

impl BonsaiSim {
    pub fn with_params(width: usize, height: usize, params: SimParams) -> Self {
        let w = width.max(20);
        let h = height.max(10);

        let seed = params.initial_seed.unwrap_or_else(entropy_seed);
        let tree = generate_bonsai(seed, params.requested_style);

        let mut rng = match params.initial_seed {
            Some(s) => Rng::from_seed(s ^ 0x517C_C1B7_2722_0A95),
            None => Rng::from_entropy().0,
        };

        let wind = WindField::new(&mut rng, tree.prevailing_wind_bias, params.wind_intensity);
        let mut leaves = LeafSystem::new();
        leaves.seed_initial_fallen(&tree, &mut rng);

        let viewport = Viewport::fit(w, h, &tree);
        let cells = vec![SimCell::default(); w * h];

        let mut sim = Self {
            width: w,
            height: h,
            params,
            tree,
            wind,
            leaves,
            wisps: Vec::with_capacity(8),
            next_wisp_in: rng.range(2.0, 5.0),
            rng,
            viewport,
            cells,
            time: 0.0,
        };
        sim.rasterize();
        sim
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn cells(&self) -> &[SimCell] {
        &self.cells
    }

    pub fn style(&self) -> BonsaiStyle {
        self.tree.style
    }

    pub fn seed(&self) -> u64 {
        self.tree.seed
    }

    pub fn wind_label(&self) -> &'static str {
        self.wind.label()
    }

    pub fn wind_strength(&self) -> f32 {
        self.wind.current_strength()
    }

    pub fn trigger_gust(&mut self) {
        self.wind.trigger_gust(&mut self.rng);
    }

    pub fn regenerate(&mut self, style: Option<BonsaiStyle>) {
        let new_seed = entropy_seed();
        self.tree = generate_bonsai(new_seed, style);
        self.wind.set_prevailing_bias(self.tree.prevailing_wind_bias);
        self.leaves.clear();
        self.leaves.seed_initial_fallen(&self.tree, &mut self.rng);
        self.wisps.clear();
        self.viewport = Viewport::fit(self.width, self.height, &self.tree);
        self.rasterize();
    }

    pub fn cycle_style(&mut self) {
        let next = self.tree.style.next();
        self.regenerate(Some(next));
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        let w = width.max(20);
        let h = height.max(10);
        if w == self.width && h == self.height {
            return;
        }
        self.width = w;
        self.height = h;
        self.cells.resize(w * h, SimCell::default());
        self.viewport = Viewport::fit(w, h, &self.tree);
        self.rasterize();
    }

    pub fn step(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let sub_steps = if dt > 0.04 { 2 } else { 1 };
        let sub_dt = dt / sub_steps as f32;

        for _ in 0..sub_steps {
            self.time += sub_dt;
            self.wind.step(sub_dt, &mut self.rng);
            self.step_tree_mechanics(sub_dt);
            self.step_wisps(sub_dt);

            let x_bounds = self.viewport.world_x_bounds();
            let leaf_rate = self.params.leaf_rate;
            let wind_ref = &self.wind;
            self.leaves.step(
                sub_dt,
                leaf_rate,
                &mut self.tree,
                wind_ref,
                x_bounds,
                &mut self.rng,
                pick_shedding_tuft,
            );
        }

        self.rasterize();
    }

    fn step_tree_mechanics(&mut self, dt: f32) {
        let tip = self.tree.trunk[self.tree.trunk.len() - 1];
        let (wx_top, _) = self.wind.sample(tip.x, tip.y);
        let trunk_target = (wx_top * 0.085 * self.tree.trunk_flex).clamp(-0.14, 0.14);
        let trunk_k = 3.2;
        let trunk_d = 2.4;
        let acc = (trunk_target - self.tree.trunk_sway) * trunk_k - self.tree.trunk_sway_vel * trunk_d;
        self.tree.trunk_sway_vel += acc * dt;
        self.tree.trunk_sway = (self.tree.trunk_sway + self.tree.trunk_sway_vel * dt).clamp(-0.18, 0.18);

        let branch_count = self.tree.branches.len();
        for i in 0..branch_count {
            let last_idx = self.tree.branches[i].nodes.len().saturating_sub(1);
            let (tip_x, tip_y) = deformed_branch_pos(&self.tree, &self.tree.branches[i], last_idx);
            let (wx, wy) = self.wind.sample(tip_x, tip_y);

            let b = &mut self.tree.branches[i];
            let force = (wx * 0.14 + wy * 0.04) * b.flexibility;
            let target_angle = force.clamp(-0.26, 0.26);
            let b_acc = (target_angle - b.sway_angle) * b.spring_k - b.sway_vel * b.damping;
            b.sway_vel += b_acc * dt;
            b.sway_angle = (b.sway_angle + b.sway_vel * dt).clamp(-0.30, 0.30);
        }
    }

    fn step_wisps(&mut self, dt: f32) {
        for w in &mut self.wisps {
            w.age += dt;
            w.x += w.vx * dt;
        }
        self.wisps.retain(|w| w.age < w.lifetime);

        self.next_wisp_in -= dt;
        if self.next_wisp_in <= 0.0 {
            let strength = self.wind.current_strength();
            if strength > 0.58 && self.wisps.len() < 4 {
                let (min_x, max_x) = self.viewport.world_x_bounds();
                let (wx, _) = self.wind.sample(0.0, self.tree.height * 0.6);
                let dir = if wx >= 0.0 { 1.0 } else { -1.0 };
                let start_x = if dir > 0.0 {
                    self.rng.range(min_x, min_x + (max_x - min_x) * 0.45)
                } else {
                    self.rng.range(max_x - (max_x - min_x) * 0.45, max_x)
                };
                self.wisps.push(WindWisp {
                    x: start_x,
                    y: self.rng.range(2.0, self.tree.height * 1.05),
                    vx: dir * (7.5 + strength * 6.5),
                    len: self.rng.usize(4) + 3,
                    age: 0.0,
                    lifetime: self.rng.range(1.1, 2.2),
                });
            }
            self.next_wisp_in = self.rng.range(0.9, 2.8);
        }
    }

    fn rasterize(&mut self) {
        rasterize_scene(
            &mut self.cells,
            &self.viewport,
            &self.tree,
            &self.wind,
            &self.leaves.leaves,
            &self.wisps,
            self.time,
        );
    }
}

fn pick_shedding_tuft(tree: &mut BonsaiTree, rng: &mut Rng) -> Option<(f32, f32, bool)> {
    if tree.branches.is_empty() {
        return None;
    }

    for _ in 0..16 {
        let bi = rng.usize(tree.branches.len());
        let pad_count = tree.branches[bi].pads.len();
        if pad_count == 0 {
            continue;
        }
        let pi = rng.usize(pad_count);
        let (attach_idx, depth, ox, oy) = {
            let pad = &mut tree.branches[bi].pads[pi];
            pad.fullness = (pad.fullness - 0.06).max(0.76);
            let angle = rng.range(-std::f32::consts::PI, 0.35);
            let radial = rng.range(0.55, 0.95);
            let ox = pad.center_ox + angle.cos() * pad.rx * radial;
            let oy = pad.center_oy + angle.sin() * pad.ry * 0.65;
            (pad.attach_idx, pad.depth, ox, oy)
        };
        let (wx, wy) = deformed_tuft_pos(tree, &tree.branches[bi], attach_idx, ox, oy);
        let in_front = depth != DepthLayer::Back;
        return Some((wx, wy, in_front));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_steps_smoothly_and_spawns_falling_leaves() {
        let params = SimParams {
            requested_style: Some(BonsaiStyle::Moyogi),
            initial_seed: Some(2026),
            wind_intensity: 1.2,
            leaf_rate: 1.5,
        };
        let mut sim = BonsaiSim::with_params(100, 32, params);
        sim.trigger_gust();
        for _ in 0..120 {
            sim.step(0.05);
        }
        let non_empty = sim.cells().iter().filter(|c| c.kind != CellKind::Empty).count();
        assert!(non_empty > 150, "expected rich rendered bonsai cells, got {}", non_empty);
        assert!(
            sim.cells().iter().all(|c| c.ch.is_ascii() && !c.ch.is_ascii_control()),
            "all rendered characters must be printable ASCII"
        );
    }

    #[test]
    fn regenerate_and_resize_keep_valid_ascii_scene() {
        let mut sim = BonsaiSim::with_params(80, 24, SimParams::default());
        for &style in BonsaiStyle::ALL {
            sim.regenerate(Some(style));
            sim.step(0.1);
            assert_eq!(sim.style(), style);
            assert!(sim.cells().iter().any(|c| c.kind == CellKind::Bark));
            assert!(sim.cells().iter().any(|c| c.kind == CellKind::Foliage));
            assert!(sim.cells().iter().any(|c| c.kind == CellKind::PotBody || c.kind == CellKind::PotRim));
        }
        sim.resize(132, 42);
        assert_eq!(sim.cells().len(), 132 * 42);
    }
}
