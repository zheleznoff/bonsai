pub mod rules;
pub mod style;

pub use rules::generate_bonsai;
pub use style::BonsaiStyle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PotShape {
    Rectangular,
    Oval,
    ShallowTray,
    DeepCascade,
}

#[derive(Debug, Clone)]
pub struct PotSpec {
    pub shape: PotShape,
    pub half_width: f32,
    pub depth: f32,
    pub foot_height: f32,
    pub stand_height: f32,
    pub bottom_taper: f32,
}

impl PotSpec {
    pub fn ground_y(&self) -> f32 {
        -(self.depth + self.foot_height + self.stand_height)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthLayer {
    Back,
    Mid,
    Front,
}

#[derive(Debug, Clone, Copy)]
pub struct SpineNode {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub t: f32,
}

#[derive(Debug, Clone)]
pub struct NebariRoot {
    pub points: Vec<SpineNode>,
    pub depth: DepthLayer,
}

#[derive(Debug, Clone)]
pub struct SubTwig {
    pub attach_idx: usize,
    pub offsets: Vec<(f32, f32, f32)>,
}

#[derive(Debug, Clone, Copy)]
pub struct CloudLobe {
    pub ox: f32,
    pub oy: f32,
    pub rx: f32,
    pub ry: f32,
}

#[derive(Debug, Clone)]
pub struct FoliagePad {
    pub attach_idx: usize,
    pub center_ox: f32,
    pub center_oy: f32,
    pub rx: f32,
    pub ry: f32,
    pub depth: DepthLayer,
    pub windswept: bool,
    pub seed: u32,
    pub fullness: f32,
    pub lobes: Vec<CloudLobe>,
}

#[derive(Debug, Clone)]
pub struct Branch {
    pub trunk_idx: usize,
    pub trunk_t: f32,
    pub side: f32,
    pub depth: DepthLayer,
    pub nodes: Vec<SpineNode>,
    pub twigs: Vec<SubTwig>,
    pub pads: Vec<FoliagePad>,
    pub flexibility: f32,
    pub spring_k: f32,
    pub damping: f32,
    pub sway_angle: f32,
    pub sway_vel: f32,
}

#[derive(Debug, Clone)]
pub struct BonsaiTree {
    pub seed: u64,
    pub style: BonsaiStyle,
    pub flow_dir: f32,
    pub prevailing_wind_bias: f32,
    pub base_x: f32,
    pub height: f32,
    pub trunk_flex: f32,
    pub trunk_sway: f32,
    pub trunk_sway_vel: f32,
    pub trunk: Vec<SpineNode>,
    pub nebari: Vec<NebariRoot>,
    pub branches: Vec<Branch>,
    pub pot: PotSpec,
    pub bounds: (f32, f32, f32, f32),
}
