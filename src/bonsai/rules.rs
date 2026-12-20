use crate::rng::Rng;

use super::{
    BonsaiStyle, BonsaiTree, Branch, CloudLobe, DepthLayer, FoliagePad, NebariRoot, PotShape,
    PotSpec, SpineNode, SubTwig,
};

#[derive(Clone, Copy)]
struct Vec2 {
    x: f32,
    y: f32,
}

impl Vec2 {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

fn cubic_bezier(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, u: f32) -> Vec2 {
    let v = 1.0 - u;
    let v2 = v * v;
    let u2 = u * u;
    Vec2 {
        x: v2 * v * p0.x + 3.0 * v2 * u * p1.x + 3.0 * v * u2 * p2.x + u2 * u * p3.x,
        y: v2 * v * p0.y + 3.0 * v2 * u * p1.y + 3.0 * v * u2 * p2.y + u2 * u * p3.y,
    }
}

fn quad_bezier(p0: Vec2, p1: Vec2, p2: Vec2, u: f32) -> Vec2 {
    let v = 1.0 - u;
    Vec2 {
        x: v * v * p0.x + 2.0 * v * u * p1.x + u * u * p2.x,
        y: v * v * p0.y + 2.0 * v * u * p1.y + u * u * p2.y,
    }
}

pub fn generate_bonsai(seed: u64, requested_style: Option<BonsaiStyle>) -> BonsaiTree {
    let mut rng = Rng::from_seed(seed);
    let style = requested_style.unwrap_or_else(|| BonsaiStyle::random(&mut rng));
    let flow_dir = rng.sign();

    let (height, pot, base_x, trunk_flex, prevailing_wind_bias) =
        build_composition(style, flow_dir, &mut rng);

    let trunk = build_trunk(style, flow_dir, base_x, height, &pot, &mut rng);
    let nebari = build_nebari(style, flow_dir, &trunk, &pot, &mut rng);
    let branches = build_branches(style, flow_dir, height, &trunk, &mut rng);

    let mut tree = BonsaiTree {
        seed,
        style,
        flow_dir,
        prevailing_wind_bias,
        base_x,
        height,
        trunk_flex,
        trunk_sway: 0.0,
        trunk_sway_vel: 0.0,
        trunk,
        nebari,
        branches,
        pot,
        bounds: (-16.0, 16.0, -5.0, 22.0),
    };
    tree.bounds = compute_bounds(&tree);
    tree
}

fn build_composition(
    style: BonsaiStyle,
    flow_dir: f32,
    rng: &mut Rng,
) -> (f32, PotSpec, f32, f32, f32) {
    match style {
        BonsaiStyle::Chokkan => {
            let h = rng.range(15.5, 17.8);
            let half_w = h * rng.range(0.46, 0.54);
            let pot = PotSpec {
                shape: PotShape::Rectangular,
                half_width: half_w,
                depth: rng.range(2.6, 3.1),
                foot_height: 0.7,
                stand_height: 0.0,
                bottom_taper: 0.86,
            };
            let base_x = -flow_dir * half_w * rng.range(0.12, 0.22);
            (h, pot, base_x, 0.14, 0.0)
        }
        BonsaiStyle::Moyogi => {
            let h = rng.range(15.2, 17.6);
            let half_w = h * rng.range(0.48, 0.56);
            let pot = PotSpec {
                shape: if rng.chance(0.6) {
                    PotShape::Oval
                } else {
                    PotShape::Rectangular
                },
                half_width: half_w,
                depth: rng.range(2.5, 3.0),
                foot_height: 0.7,
                stand_height: 0.0,
                bottom_taper: 0.82,
            };
            let base_x = -flow_dir * half_w * rng.range(0.14, 0.24);
            (h, pot, base_x, 0.20, flow_dir * 0.08)
        }
        BonsaiStyle::Shakan => {
            let h = rng.range(15.0, 17.4);
            let half_w = h * rng.range(0.48, 0.56);
            let pot = PotSpec {
                shape: PotShape::Rectangular,
                half_width: half_w,
                depth: rng.range(2.6, 3.1),
                foot_height: 0.7,
                stand_height: 0.0,
                bottom_taper: 0.85,
            };
            let base_x = -flow_dir * half_w * rng.range(0.22, 0.32);
            (h, pot, base_x, 0.22, flow_dir * 0.22)
        }
        BonsaiStyle::Fukinagashi => {
            let h = rng.range(14.0, 16.4);
            let half_w = h * rng.range(0.50, 0.58);
            let pot = PotSpec {
                shape: PotShape::ShallowTray,
                half_width: half_w,
                depth: rng.range(2.1, 2.5),
                foot_height: 0.65,
                stand_height: 0.0,
                bottom_taper: 0.82,
            };
            let base_x = -flow_dir * half_w * rng.range(0.32, 0.42);
            (h, pot, base_x, 0.30, flow_dir * 0.58)
        }
        BonsaiStyle::Bunjingi => {
            let h = rng.range(16.8, 19.2);
            let half_w = h * rng.range(0.32, 0.38);
            let pot = PotSpec {
                shape: PotShape::ShallowTray,
                half_width: half_w,
                depth: rng.range(2.1, 2.5),
                foot_height: 0.65,
                stand_height: 0.0,
                bottom_taper: 0.80,
            };
            let base_x = -flow_dir * half_w * rng.range(0.16, 0.26);
            (h, pot, base_x, 0.36, flow_dir * 0.12)
        }
        BonsaiStyle::HanKengai => {
            let h = rng.range(10.8, 12.6);
            let half_w = rng.range(4.6, 5.6);
            let pot = PotSpec {
                shape: PotShape::DeepCascade,
                half_width: half_w,
                depth: rng.range(5.0, 5.8),
                foot_height: 0.6,
                stand_height: 1.5,
                bottom_taper: 0.78,
            };
            let base_x = flow_dir * half_w * rng.range(0.08, 0.20);
            (h, pot, base_x, 0.24, flow_dir * 0.15)
        }
        BonsaiStyle::Hokidachi => {
            let h = rng.range(15.2, 17.5);
            let half_w = h * rng.range(0.46, 0.54);
            let pot = PotSpec {
                shape: PotShape::Oval,
                half_width: half_w,
                depth: rng.range(2.4, 2.8),
                foot_height: 0.65,
                stand_height: 0.0,
                bottom_taper: 0.82,
            };
            let base_x = -flow_dir * half_w * rng.range(0.05, 0.12);
            (h, pot, base_x, 0.18, 0.0)
        }
    }
}

fn build_trunk(
    style: BonsaiStyle,
    flow_dir: f32,
    base_x: f32,
    height: f32,
    pot: &PotSpec,
    rng: &mut Rng,
) -> Vec<SpineNode> {
    let steps = 48usize;
    let mut nodes = Vec::with_capacity(steps + 1);

    let base_radius = match style {
        BonsaiStyle::Bunjingi => height / rng.range(16.0, 19.0),
        BonsaiStyle::Fukinagashi => height / rng.range(10.5, 12.5),
        BonsaiStyle::HanKengai => height / rng.range(8.4, 10.0),
        _ => height / rng.range(9.2, 11.2),
    };
    let tip_radius = 0.22;

    match style {
        BonsaiStyle::Chokkan => {
            let subtle_sway = rng.range(-0.35, 0.35);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let y = t * height * 0.86;
                let x = base_x + subtle_sway * (t * std::f32::consts::PI).sin() * (1.0 - 0.5 * t);
                nodes.push(SpineNode {
                    x,
                    y,
                    radius: trunk_taper(base_radius, tip_radius, t, 1.38),
                    t,
                });
            }
        }
        BonsaiStyle::Moyogi => {
            let top_y = height * 0.84;
            let amp1 = height * rng.range(0.22, 0.30) * flow_dir;
            let amp2 = -amp1 * rng.range(0.62, 0.78);
            let amp3 = amp1 * rng.range(0.22, 0.34);
            let apex_offset = flow_dir * rng.range(-0.3, 0.5);

            let p0 = Vec2::new(base_x, 0.0);
            let p1 = Vec2::new(base_x + amp1 * 1.48, top_y * 0.28);
            let p2 = Vec2::new(base_x + amp2 * 1.38, top_y * 0.62);
            let mid = Vec2::new(base_x + amp2 * 0.48, top_y * 0.62);

            let q1 = Vec2::new(base_x + amp3 * 1.20, top_y * 0.82);
            let q2 = Vec2::new(base_x + apex_offset, top_y);

            let split = (steps * 60) / 100;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let pt = if i <= split {
                    let u = i as f32 / split as f32;
                    cubic_bezier(p0, p1, p2, mid, u)
                } else {
                    let u = (i - split) as f32 / (steps - split) as f32;
                    quad_bezier(mid, q1, q2, u)
                };
                nodes.push(SpineNode {
                    x: pt.x,
                    y: pt.y,
                    radius: trunk_taper(base_radius, tip_radius, t, 1.44),
                    t,
                });
            }
        }
        BonsaiStyle::Shakan => {
            let top_y = height * 0.84;
            let lean_angle = rng.range(0.30, 0.44) * flow_dir;
            let total_dx = top_y * lean_angle.tan() * 0.78;
            let bow = -flow_dir * rng.range(0.9, 1.8);

            let p0 = Vec2::new(base_x, 0.0);
            let p1 = Vec2::new(base_x + total_dx * 0.42 + bow * 0.35, top_y * 0.32);
            let p2 = Vec2::new(base_x + total_dx * 0.92 + bow, top_y * 0.72);
            let p3 = Vec2::new(base_x + total_dx * 0.84, top_y);

            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let pt = cubic_bezier(p0, p1, p2, p3, t);
                nodes.push(SpineNode {
                    x: pt.x,
                    y: pt.y,
                    radius: trunk_taper(base_radius, tip_radius, t, 1.40),
                    t,
                });
            }
        }
        BonsaiStyle::Fukinagashi => {
            let top_y = height * 0.82;
            let total_dx = height * rng.range(0.42, 0.58) * flow_dir;
            let p0 = Vec2::new(base_x, 0.0);
            let p1 = Vec2::new(base_x - flow_dir * 0.6, top_y * 0.34);
            let p2 = Vec2::new(base_x + total_dx * 0.56, top_y * 0.82);
            let p3 = Vec2::new(base_x + total_dx, top_y);

            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let pt = cubic_bezier(p0, p1, p2, p3, t);
                nodes.push(SpineNode {
                    x: pt.x,
                    y: pt.y,
                    radius: trunk_taper(base_radius, tip_radius, t, 1.45),
                    t,
                });
            }
        }
        BonsaiStyle::Bunjingi => {
            let top_y = height * 0.86;
            let swing1 = height * rng.range(0.20, 0.28) * flow_dir;
            let swing2 = -swing1 * rng.range(0.76, 1.05);
            let crown_x = base_x + flow_dir * rng.range(0.5, 2.0);

            let p0 = Vec2::new(base_x, 0.0);
            let p1 = Vec2::new(base_x + swing1 * 1.45, top_y * 0.32);
            let p2 = Vec2::new(base_x + swing2 * 1.30, top_y * 0.68);
            let p3 = Vec2::new(crown_x, top_y);

            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let pt = cubic_bezier(p0, p1, p2, p3, t);
                nodes.push(SpineNode {
                    x: pt.x,
                    y: pt.y,
                    radius: trunk_taper(base_radius, tip_radius * 0.85, t, 1.24),
                    t,
                });
            }
        }
        BonsaiStyle::HanKengai => {
            let rise_h = rng.range(4.0, 5.4);
            let reach_x = flow_dir * (pot.half_width + rng.range(9.2, 12.0));
            let tip_y = -rng.range(0.7, (pot.depth * 0.45).max(1.2));

            let p0 = Vec2::new(base_x, 0.0);
            let p1 = Vec2::new(base_x - flow_dir * rng.range(0.6, 1.4), rise_h * 1.18);
            let p2 = Vec2::new(base_x + reach_x * 0.56, rise_h * 1.06);
            let p3 = Vec2::new(base_x + reach_x, tip_y);

            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let pt = cubic_bezier(p0, p1, p2, p3, t);
                nodes.push(SpineNode {
                    x: pt.x,
                    y: pt.y,
                    radius: trunk_taper(base_radius, tip_radius, t, 1.35),
                    t,
                });
            }
        }
        BonsaiStyle::Hokidachi => {
            let hub_h = height * rng.range(0.32, 0.38);
            let micro_lean = flow_dir * rng.range(0.0, 0.35);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let y = t * hub_h;
                let x = base_x + micro_lean * t * t;
                let r = trunk_taper(base_radius, base_radius * 0.58, t, 1.50);
                nodes.push(SpineNode { x, y, radius: r, t });
            }
        }
    }

    for i in 1..nodes.len() {
        if nodes[i].radius > nodes[i - 1].radius {
            nodes[i].radius = nodes[i - 1].radius;
        }
    }

    nodes
}

fn trunk_taper(base_r: f32, tip_r: f32, t: f32, curve: f32) -> f32 {
    let flare = 1.0 + 0.38 * (-t * 14.0).exp();
    let core = tip_r + (base_r - tip_r) * (1.0 - t).powf(curve);
    core * flare
}

fn build_nebari(
    style: BonsaiStyle,
    flow_dir: f32,
    trunk: &[SpineNode],
    pot: &PotSpec,
    rng: &mut Rng,
) -> Vec<NebariRoot> {
    let base = trunk[0];
    let mut roots = Vec::new();

    let strong_opposite = matches!(
        style,
        BonsaiStyle::Shakan | BonsaiStyle::Fukinagashi | BonsaiStyle::HanKengai
    );

    let root_specs: &[(f32, DepthLayer)] = &[
        (-1.0, DepthLayer::Mid),
        (1.0, DepthLayer::Mid),
        (-0.62, DepthLayer::Front),
        (0.62, DepthLayer::Front),
        (-0.82, DepthLayer::Back),
        (0.82, DepthLayer::Back),
    ];

    for &(dir_scale, depth) in root_specs {
        let side = dir_scale.signum();
        let is_anchor = strong_opposite && (side * flow_dir < 0.0);

        let max_room = if side < 0.0 {
            (base.x - (-pot.half_width + 1.0)).max(1.2)
        } else {
            ((pot.half_width - 1.0) - base.x).max(1.2)
        };

        let mut len = base.radius * rng.range(1.3, 2.0) * dir_scale.abs();
        if is_anchor {
            len *= rng.range(1.25, 1.50);
        }
        len = len.min(max_room * 0.52);
        if len < 0.7 {
            continue;
        }

        let start_y = rng.range(0.55, 1.05);
        let root_r0 = base.radius * if is_anchor { 0.42 } else { 0.30 };
        let steps = 5usize;
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let x = base.x + side * (base.radius * 0.35 + len * u);
            let y = start_y * (1.0 - u).powf(1.25) - 0.14 * u;
            let r = (root_r0 * (1.0 - 0.78 * u)).max(0.14);
            pts.push(SpineNode { x, y, radius: r, t: u });
        }

        roots.push(NebariRoot { points: pts, depth });
    }

    roots
}

fn build_branches(
    style: BonsaiStyle,
    flow_dir: f32,
    height: f32,
    trunk: &[SpineNode],
    rng: &mut Rng,
) -> Vec<Branch> {
    match style {
        BonsaiStyle::Hokidachi => build_broom_branches(flow_dir, height, trunk, rng),
        BonsaiStyle::HanKengai => build_semicascade_branches(flow_dir, height, trunk, rng),
        BonsaiStyle::Fukinagashi => build_windswept_branches(flow_dir, height, trunk, rng),
        BonsaiStyle::Bunjingi => build_literati_branches(flow_dir, height, trunk, rng),
        BonsaiStyle::Chokkan | BonsaiStyle::Moyogi | BonsaiStyle::Shakan => {
            build_upright_branches(style, flow_dir, height, trunk, rng)
        }
    }
}

fn trunk_curve_outside_dir(trunk: &[SpineNode], idx: usize) -> f32 {
    let n = trunk.len();
    let span = 4usize;
    let i0 = idx.saturating_sub(span);
    let i1 = (idx + span).min(n - 1);
    if i0 == idx || i1 == idx {
        return 0.0;
    }
    let avg_x = 0.5 * (trunk[i0].x + trunk[i1].x);
    let offset = trunk[idx].x - avg_x;
    if offset.abs() > 0.06 {
        offset.signum()
    } else {
        0.0
    }
}

fn build_upright_branches(
    style: BonsaiStyle,
    flow_dir: f32,
    height: f32,
    trunk: &[SpineNode],
    rng: &mut Rng,
) -> Vec<Branch> {
    let mut branches = Vec::new();
    let n = trunk.len();

    let first_t = rng.range(0.34, 0.40);
    let mut t_positions = Vec::new();
    let mut cur_t = first_t;
    let mut step = rng.range(0.155, 0.180);
    while cur_t < 0.90 {
        t_positions.push(cur_t);
        cur_t += step;
        step = (step * rng.range(0.78, 0.86)).max(0.088);
    }

    let first_idx = ((first_t * (n - 1) as f32).round() as usize).min(n - 1);
    let mut side = match style {
        BonsaiStyle::Moyogi => {
            let outside = trunk_curve_outside_dir(trunk, first_idx);
            if outside != 0.0 {
                outside
            } else {
                flow_dir
            }
        }
        BonsaiStyle::Shakan => -flow_dir,
        BonsaiStyle::Chokkan => flow_dir,
        _ => flow_dir,
    };

    let dominant_side = flow_dir;

    for (bi, &t) in t_positions.iter().enumerate() {
        let trunk_idx = ((t * (n - 1) as f32).round() as usize).clamp(1, n - 2);
        let mut chosen_side = side;
        if style == BonsaiStyle::Moyogi && bi == 1 {
            let outside = trunk_curve_outside_dir(trunk, trunk_idx);
            if outside != 0.0 {
                chosen_side = outside;
            }
        }

        let env = (1.0 - (t - first_t) / (1.08 - first_t)).clamp(0.34, 1.0);
        let asym = if chosen_side * dominant_side > 0.0 {
            1.14
        } else if style == BonsaiStyle::Shakan && bi == 0 {
            1.28
        } else {
            0.96
        };

        let length = height * rng.range(0.44, 0.54) * env.powf(0.68) * asym;
        let lift = rng.range(0.22, 0.36) + 0.12 * t;
        let depth = if bi % 2 == 0 {
            DepthLayer::Front
        } else {
            DepthLayer::Mid
        };

        branches.push(make_structured_branch(
            trunk,
            trunk_idx,
            chosen_side,
            length,
            lift,
            depth,
            false,
            rng,
        ));

        if bi < t_positions.len().saturating_sub(1) {
            let back_t = (t + t_positions[bi + 1]) * 0.5 + rng.range(-0.015, 0.015);
            let back_idx = ((back_t * (n - 1) as f32).round() as usize).clamp(1, n - 2);
            let back_side = -chosen_side * rng.range(0.45, 0.78);
            let back_len = length * rng.range(0.66, 0.84);
            branches.push(make_structured_branch(
                trunk,
                back_idx,
                back_side,
                back_len,
                rng.range(0.24, 0.38),
                DepthLayer::Back,
                false,
                rng,
            ));
        }

        side = -chosen_side;
    }

    let apex_idx = n - 1;
    let apex_len = height * rng.range(0.14, 0.19);
    branches.push(make_apex_crown(
        trunk,
        apex_idx,
        dominant_side * 0.25,
        apex_len,
        height * rng.range(0.34, 0.42),
        rng,
    ));

    branches
}

fn build_windswept_branches(
    flow_dir: f32,
    height: f32,
    trunk: &[SpineNode],
    rng: &mut Rng,
) -> Vec<Branch> {
    let mut branches = Vec::new();
    let n = trunk.len();

    let first_t = rng.range(0.34, 0.40);
    let t_positions = [first_t, first_t + 0.18, first_t + 0.36, first_t + 0.52];

    for (bi, &t) in t_positions.iter().enumerate() {
        let trunk_idx = ((t.min(0.94) * (n - 1) as f32).round() as usize).clamp(1, n - 1);
        let env = (1.0 - (t - first_t) / 0.84).clamp(0.40, 1.0);
        let length = height * rng.range(0.50, 0.64) * env.powf(0.58);
        let depth = match bi % 3 {
            0 => DepthLayer::Front,
            1 => DepthLayer::Back,
            _ => DepthLayer::Mid,
        };
        let lift = rng.range(0.16, 0.28);
        branches.push(make_structured_branch(
            trunk,
            trunk_idx,
            flow_dir,
            length,
            lift,
            depth,
            true,
            rng,
        ));
    }

    let crown_back_idx = ((0.70 * (n - 1) as f32).round() as usize).clamp(2, n - 2);
    branches.push(make_structured_branch(
        trunk,
        crown_back_idx,
        flow_dir,
        height * rng.range(0.44, 0.56),
        0.26,
        DepthLayer::Back,
        true,
        rng,
    ));

    branches.push(make_apex_crown(
        trunk,
        n - 1,
        flow_dir * 0.55,
        height * rng.range(0.15, 0.21),
        height * rng.range(0.36, 0.44),
        rng,
    ));

    branches
}

fn build_literati_branches(
    flow_dir: f32,
    height: f32,
    trunk: &[SpineNode],
    rng: &mut Rng,
) -> Vec<Branch> {
    let mut branches = Vec::new();
    let n = trunk.len();

    let drop_t = rng.range(0.56, 0.64);
    let drop_idx = ((drop_t * (n - 1) as f32).round() as usize).clamp(1, n - 2);
    let drop_side = {
        let out = trunk_curve_outside_dir(trunk, drop_idx);
        if out != 0.0 {
            out
        } else {
            flow_dir
        }
    };
    branches.push(make_literati_drop_branch(
        trunk,
        drop_idx,
        drop_side,
        height * rng.range(0.38, 0.48),
        rng,
    ));

    let upper_ts = [rng.range(0.72, 0.77), rng.range(0.84, 0.90)];
    let mut side = -drop_side;
    for (i, &t) in upper_ts.iter().enumerate() {
        let idx = ((t * (n - 1) as f32).round() as usize).clamp(1, n - 2);
        let len = height * rng.range(0.32, 0.42) * (1.0 - 0.16 * i as f32);
        let depth = if i == 0 {
            DepthLayer::Front
        } else {
            DepthLayer::Back
        };
        branches.push(make_structured_branch(
            trunk,
            idx,
            side,
            len,
            rng.range(0.14, 0.26),
            depth,
            false,
            rng,
        ));
        side = -side;
    }

    branches.push(make_apex_crown(
        trunk,
        n - 1,
        drop_side * 0.2,
        height * rng.range(0.12, 0.17),
        height * rng.range(0.28, 0.34),
        rng,
    ));

    branches
}

fn build_semicascade_branches(
    flow_dir: f32,
    height: f32,
    trunk: &[SpineNode],
    rng: &mut Rng,
) -> Vec<Branch> {
    let mut branches = Vec::new();
    let n = trunk.len();

    let crown_idx = ((0.28 * (n - 1) as f32).round() as usize).clamp(2, n / 2);
    branches.push(make_cascade_crown_bough(
        trunk,
        crown_idx,
        -flow_dir,
        height * rng.range(0.54, 0.68),
        rng,
    ));

    let back_idx = ((0.36 * (n - 1) as f32).round() as usize).clamp(2, n - 4);
    branches.push(make_structured_branch(
        trunk,
        back_idx,
        -flow_dir * 0.78,
        height * rng.range(0.48, 0.60),
        0.26,
        DepthLayer::Back,
        false,
        rng,
    ));

    let cascade_ts = [0.46, 0.66, 0.85, 0.99];
    for (i, &t) in cascade_ts.iter().enumerate() {
        let idx = ((t * (n - 1) as f32).round() as usize).clamp(2, n - 1);
        let env = 1.0 - 0.12 * i as f32;
        let len = height * rng.range(0.36, 0.46) * env;
        let depth = if i == 1 {
            DepthLayer::Back
        } else {
            DepthLayer::Front
        };
        branches.push(make_structured_branch(
            trunk,
            idx,
            flow_dir,
            len,
            if i == 3 { 0.16 } else { rng.range(0.08, 0.22) },
            depth,
            false,
            rng,
        ));
    }

    branches
}

fn build_broom_branches(
    flow_dir: f32,
    height: f32,
    trunk: &[SpineNode],
    rng: &mut Rng,
) -> Vec<Branch> {
    let mut branches = Vec::new();
    let n = trunk.len();
    let hub_idx = n - 1;
    let hub = trunk[hub_idx];
    let crown_h = height - hub.y;

    let fan_angles: [(f32, DepthLayer, f32); 7] = [
        (-1.05, DepthLayer::Mid, 0.86),
        (-0.66, DepthLayer::Front, 0.96),
        (-0.30, DepthLayer::Back, 1.04),
        (0.02, DepthLayer::Mid, 1.08),
        (0.32, DepthLayer::Back, 1.02),
        (0.68, DepthLayer::Front, 0.95),
        (1.04, DepthLayer::Mid, 0.85),
    ];

    for (fi, &(base_angle, depth, len_scale)) in fan_angles.iter().enumerate() {
        let angle = base_angle + rng.range(-0.05, 0.05) + flow_dir * 0.03;
        let b_len = crown_h * rng.range(0.68, 0.80) * len_scale;
        let r0 = hub.radius * rng.range(0.44, 0.56);

        let end_x = angle.sin() * b_len * 1.24;
        let end_y = angle.cos() * b_len;
        let ctrl_x = end_x * 0.40;
        let ctrl_y = end_y * 0.64;

        let segs = 12usize;
        let mut nodes = Vec::with_capacity(segs + 1);
        for s in 0..=segs {
            let u = s as f32 / segs as f32;
            let pt = quad_bezier(
                Vec2::new(0.0, 0.0),
                Vec2::new(ctrl_x, ctrl_y),
                Vec2::new(end_x, end_y),
                u,
            );
            let r = (r0 * (1.0 - 0.72 * u)).max(0.16);
            nodes.push(SpineNode {
                x: pt.x,
                y: pt.y,
                radius: r,
                t: u,
            });
        }

        let mut twigs = Vec::new();
        for &(attach_u, fork_side) in &[(0.52, -1.0), (0.68, 1.0), (0.80, -1.0)] {
            let a_idx = ((attach_u * segs as f32).round() as usize).clamp(2, segs - 1);
            let t_len = b_len * rng.range(0.28, 0.40);
            let t_ang = angle + fork_side * rng.range(0.28, 0.46);
            let mut offsets = Vec::new();
            for k in 1..=5 {
                let v = k as f32 / 5.0;
                offsets.push((
                    t_ang.sin() * t_len * v,
                    t_ang.cos() * t_len * v,
                    (nodes[a_idx].radius * 0.65 * (1.0 - 0.55 * v)).max(0.13),
                ));
            }
            twigs.push(SubTwig {
                attach_idx: a_idx,
                offsets,
            });
        }

        let pad_rx = rng.range(3.8, 4.9);
        let pad_ry = rng.range(2.0, 2.7);
        let pads = vec![build_foliage_pad(
            segs,
            0.0,
            0.75,
            pad_rx,
            pad_ry,
            depth,
            false,
            rng,
        )];

        branches.push(Branch {
            trunk_idx: hub_idx.saturating_sub(if fi == 0 || fi == 6 { 1 } else { 0 }),
            trunk_t: 1.0,
            side: angle.signum(),
            depth,
            nodes,
            twigs,
            pads,
            flexibility: rng.range(0.70, 1.15),
            spring_k: rng.range(4.2, 6.0),
            damping: rng.range(1.8, 2.4),
            sway_angle: 0.0,
            sway_vel: 0.0,
        });
    }

    branches
}

#[allow(clippy::too_many_arguments)]
fn make_structured_branch(
    trunk: &[SpineNode],
    trunk_idx: usize,
    side_vec: f32,
    length: f32,
    lift: f32,
    depth: DepthLayer,
    windswept: bool,
    rng: &mut Rng,
) -> Branch {
    let parent = trunk[trunk_idx];
    let dir = if side_vec.abs() < 0.05 {
        1.0
    } else {
        side_vec.signum()
    };
    let horiz_scale = side_vec.abs().clamp(0.55, 1.0);
    let r0 = (parent.radius * rng.range(0.46, 0.58)).max(0.22);

    let end_x = dir * length * horiz_scale;
    let end_y = length * lift + rng.range(0.4, 1.1);
    let p0 = Vec2::new(0.0, 0.0);
    let p1 = Vec2::new(end_x * 0.34, end_y * 0.14);
    let p2 = Vec2::new(end_x * 0.72, end_y * 0.64);
    let p3 = Vec2::new(end_x, end_y);

    let segs = 12usize;
    let mut nodes = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let pt = cubic_bezier(p0, p1, p2, p3, u);
        let r = (r0 * (1.0 - 0.72 * u)).max(0.14);
        nodes.push(SpineNode {
            x: pt.x,
            y: pt.y,
            radius: r,
            t: u,
        });
    }

    let mut twigs = Vec::new();
    for &(attach_u, dy_factor, reach_factor) in &[
        (0.44, 0.42, 0.34),
        (0.68, 0.34, 0.28),
        (0.84, 0.26, 0.22),
    ] {
        let a_idx = ((attach_u * segs as f32).round() as usize).clamp(2, segs - 1);
        let t_len = length * reach_factor;
        let mut offsets = Vec::new();
        for k in 1..=5 {
            let v = k as f32 / 5.0;
            let dx = dir * t_len * v * 0.78;
            let dy = t_len * dy_factor * v.powf(0.85);
            offsets.push((
                dx,
                dy,
                (nodes[a_idx].radius * 0.65 * (1.0 - 0.55 * v)).max(0.12),
            ));
        }
        twigs.push(SubTwig {
            attach_idx: a_idx,
            offsets,
        });
    }

    let mut pads = Vec::new();
    let main_rx = (length * rng.range(0.56, 0.68)).clamp(3.6, 6.4)
        * if windswept { 1.18 } else { 1.0 };
    let main_ry = (main_rx * rng.range(0.38, 0.48)).clamp(1.7, 2.8)
        * if windswept { 0.86 } else { 1.0 };

    pads.push(build_foliage_pad(
        segs,
        dir * main_rx * 0.08,
        main_ry * 0.52,
        main_rx,
        main_ry,
        depth,
        windswept,
        rng,
    ));

    let mid_idx = ((segs as f32) * rng.range(0.50, 0.62)).round() as usize;
    let sub_rx = main_rx * rng.range(0.76, 0.90);
    let sub_ry = main_ry * rng.range(0.78, 0.92);
    pads.push(build_foliage_pad(
        mid_idx.clamp(3, segs - 2),
        -dir * sub_rx * 0.10,
        sub_ry * 0.66,
        sub_rx,
        sub_ry,
        depth,
        windswept,
        rng,
    ));

    let flex = (0.42 + length * 0.075 + parent.t * 0.30).clamp(0.42, 1.45);

    Branch {
        trunk_idx,
        trunk_t: parent.t,
        side: dir,
        depth,
        nodes,
        twigs,
        pads,
        flexibility: flex,
        spring_k: rng.range(3.8, 5.8),
        damping: rng.range(1.7, 2.4),
        sway_angle: 0.0,
        sway_vel: 0.0,
    }
}

fn make_literati_drop_branch(
    trunk: &[SpineNode],
    trunk_idx: usize,
    dir: f32,
    length: f32,
    rng: &mut Rng,
) -> Branch {
    let parent = trunk[trunk_idx];
    let r0 = (parent.radius * 0.65).max(0.18);
    let p0 = Vec2::new(0.0, 0.0);
    let p1 = Vec2::new(dir * length * 0.45, 0.6);
    let p2 = Vec2::new(dir * length * 0.85, -length * 0.34);
    let p3 = Vec2::new(dir * length * 1.06, -length * 0.44);

    let segs = 12usize;
    let mut nodes = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let pt = cubic_bezier(p0, p1, p2, p3, u);
        nodes.push(SpineNode {
            x: pt.x,
            y: pt.y,
            radius: (r0 * (1.0 - 0.68 * u)).max(0.13),
            t: u,
        });
    }

    let pad1 = build_foliage_pad(
        segs,
        dir * 0.4,
        0.85,
        rng.range(3.6, 4.6),
        rng.range(1.65, 2.15),
        DepthLayer::Front,
        false,
        rng,
    );
    let pad2 = build_foliage_pad(
        (segs * 6) / 10,
        dir * 0.2,
        0.80,
        rng.range(2.8, 3.6),
        rng.range(1.35, 1.75),
        DepthLayer::Mid,
        false,
        rng,
    );

    Branch {
        trunk_idx,
        trunk_t: parent.t,
        side: dir,
        depth: DepthLayer::Front,
        nodes,
        twigs: Vec::new(),
        pads: vec![pad1, pad2],
        flexibility: 1.30,
        spring_k: rng.range(3.2, 4.6),
        damping: rng.range(1.5, 2.1),
        sway_angle: 0.0,
        sway_vel: 0.0,
    }
}

fn make_cascade_crown_bough(
    trunk: &[SpineNode],
    trunk_idx: usize,
    dir: f32,
    length: f32,
    rng: &mut Rng,
) -> Branch {
    let parent = trunk[trunk_idx];
    let r0 = (parent.radius * 0.56).max(0.20);
    let p0 = Vec2::new(0.0, 0.0);
    let p1 = Vec2::new(dir * length * 0.35, length * 0.55);
    let p2 = Vec2::new(dir * length * 0.14, length * 0.96);

    let segs = 10usize;
    let mut nodes = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let pt = quad_bezier(p0, p1, p2, u);
        nodes.push(SpineNode {
            x: pt.x,
            y: pt.y,
            radius: (r0 * (1.0 - 0.68 * u)).max(0.14),
            t: u,
        });
    }

    let crown_pad = build_foliage_pad(
        segs,
        0.0,
        0.80,
        rng.range(4.4, 5.4),
        rng.range(2.0, 2.6),
        DepthLayer::Front,
        false,
        rng,
    );
    let side_pad = build_foliage_pad(
        segs / 2,
        dir * 1.4,
        0.55,
        rng.range(3.2, 4.2),
        rng.range(1.5, 2.0),
        DepthLayer::Mid,
        false,
        rng,
    );

    Branch {
        trunk_idx,
        trunk_t: parent.t,
        side: dir,
        depth: DepthLayer::Front,
        nodes,
        twigs: Vec::new(),
        pads: vec![crown_pad, side_pad],
        flexibility: 0.90,
        spring_k: rng.range(4.4, 5.8),
        damping: rng.range(1.8, 2.4),
        sway_angle: 0.0,
        sway_vel: 0.0,
    }
}

fn make_apex_crown(
    trunk: &[SpineNode],
    trunk_idx: usize,
    dir: f32,
    length: f32,
    rx: f32,
    rng: &mut Rng,
) -> Branch {
    let parent = trunk[trunk_idx];
    let nodes = vec![
        SpineNode {
            x: 0.0,
            y: 0.0,
            radius: parent.radius.max(0.18),
            t: 0.0,
        },
        SpineNode {
            x: dir * length * 0.45,
            y: length * 0.50,
            radius: 0.15,
            t: 0.5,
        },
        SpineNode {
            x: dir * length * 0.65,
            y: length * 0.85,
            radius: 0.13,
            t: 1.0,
        },
    ];

    let ry = (rx * rng.range(0.40, 0.48)).clamp(2.0, 3.0);
    let main_pad = build_foliage_pad(2, 0.0, 0.45, rx, ry, DepthLayer::Front, false, rng);
    let left_pad = build_foliage_pad(
        1,
        -rx * 0.52,
        -0.15,
        rx * 0.72,
        ry * 0.72,
        DepthLayer::Mid,
        false,
        rng,
    );
    let right_pad = build_foliage_pad(
        1,
        rx * 0.52,
        -0.10,
        rx * 0.72,
        ry * 0.72,
        DepthLayer::Back,
        false,
        rng,
    );

    Branch {
        trunk_idx,
        trunk_t: 1.0,
        side: dir,
        depth: DepthLayer::Front,
        nodes,
        twigs: Vec::new(),
        pads: vec![right_pad, left_pad, main_pad],
        flexibility: 0.98,
        spring_k: rng.range(4.6, 6.2),
        damping: rng.range(1.8, 2.4),
        sway_angle: 0.0,
        sway_vel: 0.0,
    }
}

#[allow(clippy::too_many_arguments)]
fn build_foliage_pad(
    attach_idx: usize,
    center_ox: f32,
    center_oy: f32,
    rx: f32,
    ry: f32,
    depth: DepthLayer,
    windswept: bool,
    rng: &mut Rng,
) -> FoliagePad {
    let seed = (rng.next_u64() & 0xFFFF_FFFF) as u32;
    let asym_x = rng.range(-0.10, 0.10) * rx;

    let lobes = vec![
        CloudLobe {
            ox: center_ox + asym_x,
            oy: center_oy + ry * 0.12,
            rx: rx * 0.64,
            ry: ry * 0.80,
        },
        CloudLobe {
            ox: center_ox - rx * rng.range(0.46, 0.58),
            oy: center_oy - ry * rng.range(0.04, 0.12),
            rx: rx * rng.range(0.48, 0.56),
            ry: ry * rng.range(0.58, 0.68),
        },
        CloudLobe {
            ox: center_ox + rx * rng.range(0.46, 0.58),
            oy: center_oy - ry * rng.range(0.02, 0.12),
            rx: rx * rng.range(0.48, 0.56),
            ry: ry * rng.range(0.58, 0.68),
        },
        CloudLobe {
            ox: center_ox + rng.range(-0.22, 0.22) * rx,
            oy: center_oy + ry * rng.range(0.32, 0.44),
            rx: rx * rng.range(0.44, 0.54),
            ry: ry * rng.range(0.52, 0.64),
        },
    ];

    FoliagePad {
        attach_idx,
        center_ox,
        center_oy,
        rx,
        ry,
        depth,
        windswept,
        seed,
        fullness: 1.0,
        lobes,
    }
}

fn compute_bounds(tree: &BonsaiTree) -> (f32, f32, f32, f32) {
    let mut min_x = -tree.pot.half_width - 2.0;
    let mut max_x = tree.pot.half_width + 2.0;
    let mut min_y = tree.pot.ground_y() - 0.5;
    let mut max_y = 2.0f32;

    for n in &tree.trunk {
        min_x = min_x.min(n.x - n.radius - 0.5);
        max_x = max_x.max(n.x + n.radius + 0.5);
        min_y = min_y.min(n.y - 0.5);
        max_y = max_y.max(n.y + 0.5);
    }

    for b in &tree.branches {
        let anchor = tree.trunk[b.trunk_idx];
        for n in &b.nodes {
            let x = anchor.x + n.x;
            let y = anchor.y + n.y;
            min_x = min_x.min(x - 0.5);
            max_x = max_x.max(x + 0.5);
            min_y = min_y.min(y - 0.5);
            max_y = max_y.max(y + 0.5);
        }
        for pad in &b.pads {
            let p = b.nodes[pad.attach_idx];
            let cx = anchor.x + p.x + pad.center_ox;
            let cy = anchor.y + p.y + pad.center_oy;
            min_x = min_x.min(cx - pad.rx * 1.15 - 0.8);
            max_x = max_x.max(cx + pad.rx * 1.15 + 0.8);
            min_y = min_y.min(cy - pad.ry - 0.5);
            max_y = max_y.max(cy + pad.ry * 1.15 + 0.8);
        }
    }

    (min_x, max_x, min_y, max_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trunk_tapers_monotonically_for_all_styles() {
        for &style in BonsaiStyle::ALL {
            for seed in [11, 42, 777, 9001] {
                let tree = generate_bonsai(seed, Some(style));
                assert!(tree.trunk.len() >= 20);
                for win in tree.trunk.windows(2) {
                    assert!(
                        win[1].radius <= win[0].radius + 1e-5,
                        "inverse taper detected for {:?} seed {}: {} -> {}",
                        style,
                        seed,
                        win[0].radius,
                        win[1].radius
                    );
                }
            }
        }
    }

    #[test]
    fn upright_styles_respect_tachiagari_and_avoid_bar_branches() {
        for style in [BonsaiStyle::Chokkan, BonsaiStyle::Moyogi, BonsaiStyle::Shakan] {
            let tree = generate_bonsai(2026, Some(style));
            for b in &tree.branches {
                assert!(
                    b.trunk_t >= 0.25,
                    "branch too low on {:?}: t={}",
                    style,
                    b.trunk_t
                );
            }
            let lateral: Vec<&Branch> = tree
                .branches
                .iter()
                .filter(|b| b.depth != DepthLayer::Back && b.trunk_t < 0.98)
                .collect();
            for win in lateral.windows(2) {
                assert!(
                    (win[1].trunk_t - win[0].trunk_t).abs() > 0.03,
                    "bar branch detected on {:?} at t={} and t={}",
                    style,
                    win[0].trunk_t,
                    win[1].trunk_t
                );
            }
        }
    }

    #[test]
    fn han_kengai_tip_stays_above_pot_base() {
        for seed in 1..20 {
            let tree = generate_bonsai(seed, Some(BonsaiStyle::HanKengai));
            let tip = tree.trunk.last().unwrap();
            assert!(
                tip.y > -tree.pot.depth,
                "semi-cascade tip dropped below pot base: tip_y={}, pot_depth={}",
                tip.y,
                tree.pot.depth
            );
        }
    }

    #[test]
    fn windswept_branches_all_stream_in_flow_direction() {
        let tree = generate_bonsai(1337, Some(BonsaiStyle::Fukinagashi));
        for b in &tree.branches {
            assert!(
                b.side * tree.flow_dir > 0.0,
                "windswept branch pointed against prevailing wind"
            );
        }
    }

    #[test]
    fn off_center_pot_placement_obeys_asymmetry() {
        for &style in BonsaiStyle::ALL {
            let tree = generate_bonsai(555, Some(style));
            assert!(tree.base_x.abs() < tree.pot.half_width * 0.6);
            assert!(tree.base_x.abs() > 0.05, "tree should not sit dead center");
        }
    }
}
