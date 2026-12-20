use crate::bonsai::{BonsaiTree, Branch, DepthLayer, FoliagePad, PotShape};
use crate::sim::leaves::{FallingLeaf, LeafState};
use crate::sim::wind::WindField;

pub const CELL_ASPECT: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellKind {
    Empty,
    WindWisp,
    Table,
    PotShadow,
    PotBody,
    PotRim,
    Soil,
    Moss,
    BarkBack,
    Bark,
    FoliageBack,
    Foliage,
    FallingLeaf,
    SettledLeaf,
}

#[derive(Debug, Clone, Copy)]
pub struct SimCell {
    pub kind: CellKind,
    pub ch: char,
    pub shade: f32,
    pub tint: f32,
    pub z: i16,
}

impl Default for SimCell {
    fn default() -> Self {
        Self {
            kind: CellKind::Empty,
            ch: ' ',
            shade: 0.0,
            tint: 0.5,
            z: i16::MIN,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    pub width: usize,
    pub height: usize,
    pub scale: f32,
    pub origin_col: f32,
    pub origin_row: f32,
}

impl Viewport {
    pub fn fit(width: usize, height: usize, tree: &BonsaiTree) -> Self {
        let w = width.max(20) as f32;
        let h = height.max(10) as f32;
        let (min_x, max_x, min_y, max_y) = tree.bounds;

        let span_x = (max_x - min_x).max(14.0);
        let span_y = (max_y - min_y).max(12.0);

        let usable_h = (h - 3.6).max(6.0);
        let usable_w_phys = ((w - 4.0) / CELL_ASPECT).max(8.0);

        let scale_y = usable_h / (span_y * 1.10);
        let scale_x = usable_w_phys / (span_x * 1.14);
        let scale = scale_y.min(scale_x).clamp(0.45, 2.5);

        let mid_x = 0.5 * (min_x + max_x);
        let origin_col = w * 0.5 - mid_x * scale * CELL_ASPECT;

        let pot_min_rows = if tree.pot.stand_height > 0.2 { 8.0 } else { 5.2 };
        let pot_world_h = -tree.pot.ground_y();
        let ground_row = (h - 2.1).max(6.0);
        let pot_screen_h = (pot_world_h * scale).max(pot_min_rows);
        let origin_row = ground_row - pot_screen_h;

        Self {
            width,
            height,
            scale,
            origin_col,
            origin_row,
        }
    }

    #[inline]
    pub fn world_to_cell(&self, wx: f32, wy: f32) -> (f32, f32) {
        let col = self.origin_col + wx * self.scale * CELL_ASPECT;
        let row = self.origin_row - wy * self.scale;
        (col, row)
    }

    #[inline]
    pub fn cell_to_world(&self, col: f32, row: f32) -> (f32, f32) {
        let inv_s = 1.0 / self.scale.max(0.001);
        let wx = (col - self.origin_col) * inv_s / CELL_ASPECT;
        let wy = (self.origin_row - row) * inv_s;
        (wx, wy)
    }

    pub fn world_x_bounds(&self) -> (f32, f32) {
        let inv = 1.0 / (self.scale * CELL_ASPECT).max(0.001);
        let min_x = -self.origin_col * inv;
        let max_x = (self.width as f32 - self.origin_col) * inv;
        (min_x, max_x)
    }
}

#[inline]
pub fn deformed_trunk_pos(tree: &BonsaiTree, idx: usize) -> (f32, f32) {
    let n = tree.trunk[idx];
    let bend = tree.trunk_sway * n.t.powf(1.85);
    let dx = n.x - tree.base_x;
    let dy = n.y;
    let c = bend.cos();
    let s = bend.sin();
    let rx = tree.base_x + dx * c + dy * s;
    let ry = -dx * s + dy * c;
    (rx, ry)
}

#[inline]
pub fn deformed_branch_pos(tree: &BonsaiTree, branch: &Branch, node_idx: usize) -> (f32, f32) {
    let (ax, ay) = deformed_trunk_pos(tree, branch.trunk_idx);
    let bn = branch.nodes[node_idx];
    let trunk_bend = tree.trunk_sway * branch.trunk_t.powf(1.65);
    let ang = trunk_bend + branch.sway_angle * bn.t.powf(1.25);
    let c = ang.cos();
    let s = ang.sin();
    let rx = ax + bn.x * c + bn.y * s;
    let ry = ay - bn.x * s + bn.y * c;
    (rx, ry)
}

#[inline]
pub fn branch_pad_angle(tree: &BonsaiTree, branch: &Branch, attach_idx: usize) -> f32 {
    let attach_t = branch.nodes[attach_idx].t;
    tree.trunk_sway * branch.trunk_t.powf(1.65) + branch.sway_angle * attach_t.powf(1.1)
}

#[inline]
pub fn deformed_tuft_pos(
    tree: &BonsaiTree,
    branch: &Branch,
    attach_idx: usize,
    ox: f32,
    oy: f32,
) -> (f32, f32) {
    let (px, py) = deformed_branch_pos(tree, branch, attach_idx);
    let ang = branch_pad_angle(tree, branch, attach_idx);
    let c = ang.cos();
    let s = ang.sin();
    (px + ox * c + oy * s, py - ox * s + oy * c)
}

#[derive(Debug, Clone)]
pub struct WindWisp {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub len: usize,
    pub age: f32,
    pub lifetime: f32,
}

impl WindWisp {
    pub fn alpha(&self) -> f32 {
        let u = (self.age / self.lifetime.max(0.1)).clamp(0.0, 1.0);
        (u * std::f32::consts::PI).sin() * 0.55
    }
}

struct Canvas<'a> {
    width: usize,
    height: usize,
    cells: &'a mut [SimCell],
}

impl<'a> Canvas<'a> {
    #[inline]
    fn plot(&mut self, col: isize, row: isize, cell: SimCell) {
        if col < 0 || row < 0 {
            return;
        }
        let c = col as usize;
        let r = row as usize;
        if c >= self.width || r >= self.height {
            return;
        }
        let idx = r * self.width + c;
        if cell.z >= self.cells[idx].z {
            self.cells[idx] = cell;
        }
    }
}

pub fn rasterize_scene(
    cells: &mut [SimCell],
    vp: &Viewport,
    tree: &BonsaiTree,
    wind: &WindField,
    leaves: &[FallingLeaf],
    wisps: &[WindWisp],
    time: f32,
) {
    for cell in cells.iter_mut() {
        *cell = SimCell::default();
    }

    let mut canvas = Canvas {
        width: vp.width,
        height: vp.height,
        cells,
    };

    draw_wind_wisps(&mut canvas, vp, wisps);
    draw_table_surface(&mut canvas, vp, tree);
    draw_foliage_layer(&mut canvas, vp, tree, wind, time, DepthLayer::Back, 14);
    draw_branches_layer(&mut canvas, vp, tree, DepthLayer::Back, 24);
    draw_leaves(&mut canvas, vp, leaves, false, 28);
    draw_pot_soil(&mut canvas, vp, tree);
    draw_nebari(&mut canvas, vp, tree, DepthLayer::Back, 39);
    draw_nebari(&mut canvas, vp, tree, DepthLayer::Mid, 41);
    draw_nebari(&mut canvas, vp, tree, DepthLayer::Front, 42);
    draw_trunk(&mut canvas, vp, tree, 44);
    draw_branches_layer(&mut canvas, vp, tree, DepthLayer::Mid, 50);
    draw_branches_layer(&mut canvas, vp, tree, DepthLayer::Front, 54);
    draw_pot_front(&mut canvas, vp, tree);
    draw_foliage_layer(&mut canvas, vp, tree, wind, time, DepthLayer::Mid, 68);
    draw_foliage_layer(&mut canvas, vp, tree, wind, time, DepthLayer::Front, 78);
    draw_settled_leaves(&mut canvas, vp, tree, leaves, 90);
    draw_leaves(&mut canvas, vp, leaves, true, 100);
}

fn draw_wind_wisps(canvas: &mut Canvas, vp: &Viewport, wisps: &[WindWisp]) {
    for w in wisps {
        let a = w.alpha();
        if a <= 0.04 {
            continue;
        }
        let (col_f, row_f) = vp.world_to_cell(w.x, w.y);
        let row = row_f.round() as isize;
        let start_col = col_f.round() as isize;
        let dir = if w.vx >= 0.0 { 1 } else { -1 };
        for i in 0..w.len {
            let c = start_col - dir * i as isize;
            let ch = if i == 0 {
                '~'
            } else if i + 1 == w.len {
                '.'
            } else {
                '-'
            };
            let fade = 1.0 - (i as f32 / w.len.max(1) as f32) * 0.65;
            canvas.plot(
                c,
                row,
                SimCell {
                    kind: CellKind::WindWisp,
                    ch,
                    shade: (a * fade).clamp(0.0, 1.0),
                    tint: 0.5,
                    z: 2,
                },
            );
        }
    }
}

fn draw_table_surface(canvas: &mut Canvas, vp: &Viewport, tree: &BonsaiTree) {
    let row = table_row_for_pot(vp, tree);

    let half_span_cols = ((tree.pot.half_width * 2.15) * vp.scale * CELL_ASPECT)
        .max(22.0)
        .min((vp.width as f32) * 0.44) as isize;
    let center_col = vp.origin_col.round() as isize;

    for dc in -half_span_cols..=half_span_cols {
        let frac = (dc.abs() as f32 / half_span_cols.max(1) as f32).clamp(0.0, 1.0);
        let shade = (1.0 - frac * frac) * 0.72;
        let ch = if frac > 0.85 {
            '.'
        } else if (dc.abs() % 7) == 0 {
            '_'
        } else {
            '-'
        };
        canvas.plot(
            center_col + dc,
            row,
            SimCell {
                kind: CellKind::Table,
                ch,
                shade,
                tint: 0.5,
                z: 5,
            },
        );
    }
}

fn pot_row_layout(vp: &Viewport, tree: &BonsaiTree) -> (isize, isize, isize, isize, isize) {
    let pot = &tree.pot;
    let soil_row = vp.origin_row.round() as isize;
    let lip_row = soil_row + 1;
    let wall_rows = (pot.depth * vp.scale).round() as isize;
    let min_wall = if pot.shape == PotShape::DeepCascade { 4 } else { 2 };
    let bot_row = lip_row + wall_rows.max(min_wall);
    let foot_row = bot_row + 1;
    let stand_rows = if pot.stand_height > 0.2 {
        (pot.stand_height * vp.scale).round().max(2.0) as isize
    } else {
        0
    };
    let table_row = (foot_row + stand_rows).min(vp.height as isize - 2);
    (soil_row, lip_row, bot_row, foot_row, table_row)
}

#[inline]
fn table_row_for_pot(vp: &Viewport, tree: &BonsaiTree) -> isize {
    pot_row_layout(vp, tree).4
}

fn draw_pot_soil(canvas: &mut Canvas, vp: &Viewport, tree: &BonsaiTree) {
    let pot = &tree.pot;
    let (rim_l, _) = vp.world_to_cell(-pot.half_width, 0.0);
    let (rim_r, _) = vp.world_to_cell(pot.half_width, 0.0);
    let (base_c, _) = vp.world_to_cell(tree.base_x, 0.0);
    let (r_soil, _, _, _, _) = pot_row_layout(vp, tree);

    let c0 = rim_l.round() as isize;
    let c1 = rim_r.round() as isize;
    let span = (c1 - c0).max(1) as f32;

    for col in c0..=c1 {
        let u = ((col - c0) as f32 / span).clamp(0.0, 1.0);
        let dist_base = ((col as f32 - base_c) / (span * 0.5)).abs();
        let mound = (-(dist_base * dist_base) * 3.5).exp();
        let hash = ((col * 37 + r_soil * 17).unsigned_abs() % 11) as usize;

        let is_moss = mound > 0.36 || hash % 3 == 0;
        let (kind, ch, shade) = if is_moss {
            let g = match hash % 5 {
                0 => '"',
                1 => '\'',
                2 => ',',
                3 => '~',
                _ => '.',
            };
            (CellKind::Moss, g, 0.48 + 0.36 * mound)
        } else {
            let g = match hash % 4 {
                0 => '.',
                1 => ',',
                2 => '~',
                _ => '_',
            };
            (CellKind::Soil, g, 0.36 + 0.24 * (1.0 - u * 0.4))
        };

        canvas.plot(
            col,
            r_soil,
            SimCell {
                kind,
                ch,
                shade: shade.clamp(0.15, 0.95),
                tint: u,
                z: 35,
            },
        );

        if mound > 0.66 && vp.scale > 0.95 {
            canvas.plot(
                col,
                r_soil - 1,
                SimCell {
                    kind: CellKind::Moss,
                    ch: if hash % 2 == 0 { ',' } else { '.' },
                    shade: 0.64,
                    tint: u,
                    z: 33,
                },
            );
        }
    }
}

fn draw_pot_front(canvas: &mut Canvas, vp: &Viewport, tree: &BonsaiTree) {
    let pot = &tree.pot;
    let (rim_l, _) = vp.world_to_cell(-pot.half_width, 0.0);
    let (rim_r, _) = vp.world_to_cell(pot.half_width, 0.0);
    let (_, lip_row, bot_row, foot_row, ground_row) = pot_row_layout(vp, tree);
    let pot_h = (bot_row - lip_row).max(2);

    let rim_c0 = rim_l.round() as isize;
    let rim_c1 = rim_r.round() as isize;
    let rim_hw = ((rim_c1 - rim_c0) as f32 * 0.5).max(3.0);
    let mid_c = (rim_c0 + rim_c1) as f32 * 0.5;

    let lip_l = rim_c0 - 1;
    let lip_r = rim_c1 + 1;
    for col in lip_l..=lip_r {
        let u = ((col - lip_l) as f32 / (lip_r - lip_l).max(1) as f32).clamp(0.0, 1.0);
        let ch = if col == lip_l {
            match pot.shape {
                PotShape::Oval | PotShape::ShallowTray => '(',
                _ => '+',
            }
        } else if col == lip_r {
            match pot.shape {
                PotShape::Oval | PotShape::ShallowTray => ')',
                _ => '+',
            }
        } else {
            '='
        };
        let shade = 0.88 - 0.34 * u;
        canvas.plot(
            col,
            lip_row,
            SimCell {
                kind: CellKind::PotRim,
                ch,
                shade,
                tint: u,
                z: 63,
            },
        );
    }

    for row in (lip_row + 1)..=bot_row {
        let v = (row - lip_row) as f32 / (bot_row - lip_row).max(1) as f32;
        let taper = match pot.shape {
            PotShape::Oval | PotShape::ShallowTray => 1.0 - (1.0 - pot.bottom_taper) * (v * v),
            PotShape::Rectangular | PotShape::DeepCascade => 1.0 - (1.0 - pot.bottom_taper) * v,
        };
        let hw = (rim_hw * taper).max(2.0);
        let c0 = (mid_c - hw).round() as isize;
        let c1 = (mid_c + hw).round() as isize;

        for col in c0..=c1 {
            let u = ((col - c0) as f32 / (c1 - c0).max(1) as f32).clamp(0.0, 1.0);
            let is_bottom = row == bot_row;
            let (kind, ch, shade) = if col == c0 {
                let wall = if pot.bottom_taper < 0.92 { '\\' } else { '|' };
                (CellKind::PotRim, wall, 0.80 - 0.15 * v)
            } else if col == c1 {
                let wall = if pot.bottom_taper < 0.92 { '/' } else { '|' };
                (CellKind::PotShadow, wall, 0.34 - 0.10 * v)
            } else if is_bottom {
                (CellKind::PotShadow, '_', 0.42 - 0.16 * u)
            } else {
                let sheen = (-((u - 0.24) * 4.5).powi(2)).exp();
                let s = (0.56 - 0.26 * u + 0.22 * sheen - 0.08 * v).clamp(0.18, 0.92);
                let ch = if pot.shape == PotShape::DeepCascade && row == lip_row + pot_h / 2 {
                    '-'
                } else if sheen > 0.68 && (col + row) % 3 == 0 {
                    ':'
                } else if u > 0.78 && (col + row) % 2 == 0 {
                    '.'
                } else {
                    ' '
                };
                (CellKind::PotBody, ch, s)
            };
            canvas.plot(
                col,
                row,
                SimCell {
                    kind,
                    ch,
                    shade,
                    tint: u,
                    z: 61,
                },
            );
        }
    }

    let foot_hw = (rim_hw * pot.bottom_taper * 0.72).max(2.0) as isize;
    let center = mid_c.round() as isize;
    for side in [-1isize, 1isize] {
        let fc = center + side * foot_hw;
        canvas.plot(
            fc - 1,
            foot_row,
            SimCell {
                kind: CellKind::PotShadow,
                ch: '|',
                shade: 0.45,
                tint: 0.3,
                z: 62,
            },
        );
        canvas.plot(
            fc,
            foot_row,
            SimCell {
                kind: CellKind::PotShadow,
                ch: '_',
                shade: 0.38,
                tint: 0.5,
                z: 62,
            },
        );
        canvas.plot(
            fc + 1,
            foot_row,
            SimCell {
                kind: CellKind::PotShadow,
                ch: '|',
                shade: 0.32,
                tint: 0.7,
                z: 62,
            },
        );
    }

    if pot.stand_height > 0.2 && ground_row > foot_row {
        let stand_top = foot_row + 1;
        let stand_hw = (rim_hw * 1.08).max(4.0) as isize;
        for col in (center - stand_hw)..=(center + stand_hw) {
            let ch = if col == center - stand_hw || col == center + stand_hw {
                '+'
            } else {
                '='
            };
            canvas.plot(
                col,
                stand_top,
                SimCell {
                    kind: CellKind::Table,
                    ch,
                    shade: 0.76,
                    tint: 0.5,
                    z: 60,
                },
            );
        }
        for r in (stand_top + 1)..=ground_row {
            for side in [-1isize, 1isize] {
                let leg_c = center + side * (stand_hw - 1);
                canvas.plot(
                    leg_c,
                    r,
                    SimCell {
                        kind: CellKind::Table,
                        ch: '|',
                        shade: if side < 0 { 0.68 } else { 0.46 },
                        tint: 0.5,
                        z: 60,
                    },
                );
            }
        }
    }
}

fn draw_nebari(
    canvas: &mut Canvas,
    vp: &Viewport,
    tree: &BonsaiTree,
    layer: DepthLayer,
    z: i16,
) {
    let kind = if layer == DepthLayer::Back {
        CellKind::BarkBack
    } else {
        CellKind::Bark
    };
    for root in &tree.nebari {
        if root.depth != layer {
            continue;
        }
        let side = root
            .points
            .last()
            .map(|p| (p.x - tree.base_x).signum())
            .unwrap_or(1.0);
        for (si, win) in root.points.windows(2).enumerate() {
            let a = win[0];
            let b = win[1];
            let (c0, r0) = vp.world_to_cell(a.x, a.y);
            let (c1, r1) = vp.world_to_cell(b.x, b.y);
            let steps = (((c1 - c0).hypot(r1 - r0)) * 1.5).ceil().max(1.0) as usize;
            for k in 0..=steps {
                let u = k as f32 / steps as f32;
                let col = (c0 + (c1 - c0) * u).round() as isize;
                let row = (r0 + (r1 - r0) * u).round() as isize;
                let ch = if si + 2 >= root.points.len() {
                    '_'
                } else if side < 0.0 {
                    '/'
                } else {
                    '\\'
                };
                let shade = if layer == DepthLayer::Back {
                    0.34
                } else if side < 0.0 {
                    0.70 - 0.12 * u
                } else {
                    0.46 - 0.10 * u
                };
                canvas.plot(
                    col,
                    row,
                    SimCell {
                        kind,
                        ch,
                        shade,
                        tint: 0.4,
                        z,
                    },
                );
            }
        }
    }
}

fn draw_trunk(canvas: &mut Canvas, vp: &Viewport, tree: &BonsaiTree, z: i16) {
    let n = tree.trunk.len();
    for i in 0..n.saturating_sub(1) {
        let (x0, y0) = deformed_trunk_pos(tree, i);
        let (x1, y1) = deformed_trunk_pos(tree, i + 1);
        draw_tapered_segment(
            canvas,
            vp,
            (x0, y0, tree.trunk[i].radius),
            (x1, y1, tree.trunk[i + 1].radius),
            CellKind::Bark,
            z,
            false,
            i as u32,
        );
    }
}

fn draw_branches_layer(
    canvas: &mut Canvas,
    vp: &Viewport,
    tree: &BonsaiTree,
    layer: DepthLayer,
    z: i16,
) {
    let kind = if layer == DepthLayer::Back {
        CellKind::BarkBack
    } else {
        CellKind::Bark
    };
    let is_back = layer == DepthLayer::Back;

    for (bi, branch) in tree.branches.iter().enumerate() {
        if branch.depth != layer {
            continue;
        }
        for i in 0..branch.nodes.len().saturating_sub(1) {
            let (x0, y0) = deformed_branch_pos(tree, branch, i);
            let (x1, y1) = deformed_branch_pos(tree, branch, i + 1);
            let seg_z = if !is_back && branch.nodes[i].t < 0.18 {
                42
            } else {
                z
            };
            draw_tapered_segment(
                canvas,
                vp,
                (x0, y0, branch.nodes[i].radius),
                (x1, y1, branch.nodes[i + 1].radius),
                kind,
                seg_z,
                is_back,
                (bi * 31 + i) as u32,
            );
        }

        for twig in &branch.twigs {
            let mut prev = deformed_branch_pos(tree, branch, twig.attach_idx);
            let mut prev_r = branch.nodes[twig.attach_idx].radius * 0.68;
            for (ki, &(dx, dy, r)) in twig.offsets.iter().enumerate() {
                let next = deformed_tuft_pos(tree, branch, twig.attach_idx, dx, dy);
                draw_tapered_segment(
                    canvas,
                    vp,
                    (prev.0, prev.1, prev_r),
                    (next.0, next.1, r),
                    kind,
                    z - 1,
                    is_back,
                    (bi * 53 + ki) as u32,
                );
                prev = next;
                prev_r = r;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tapered_segment(
    canvas: &mut Canvas,
    vp: &Viewport,
    p0: (f32, f32, f32),
    p1: (f32, f32, f32),
    kind: CellKind,
    z: i16,
    is_back: bool,
    tex_seed: u32,
) {
    let (c0, r0) = vp.world_to_cell(p0.0, p0.1);
    let (c1, r1) = vp.world_to_cell(p1.0, p1.1);
    let dc = c1 - c0;
    let dr = r1 - r0;
    let dist_cells = (dc * dc + dr * dr).sqrt();
    let steps = (dist_cells * 1.9).ceil().max(1.0) as usize;
    let stroke = directional_wood_char(dc, dr);
    let is_shallow = dc.abs() > 0.35 && dr.abs() < dc.abs() * 0.34;

    for s in 0..=steps {
        let u = s as f32 / steps as f32;
        let cf = c0 + dc * u;
        let rf = r0 + dr * u;
        let rad_phys = p0.2 + (p1.2 - p0.2) * u;
        let half_cols = rad_phys * vp.scale * CELL_ASPECT;
        let half_rows = rad_phys * vp.scale;

        let row = rf.round() as isize;
        let center_col = cf.round() as isize;

        if is_shallow {
            let row_span = (half_rows * 0.85).round() as isize;
            for oy in -row_span..=row_span {
                let r = row + oy;
                let shade = if is_back {
                    0.36
                } else if oy < 0 {
                    0.68
                } else if oy > 0 {
                    0.34
                } else {
                    0.54
                };
                let ch = if row_span > 0 && oy == 0 {
                    '='
                } else if oy > 0 {
                    '_'
                } else {
                    stroke
                };
                canvas.plot(
                    center_col,
                    r,
                    SimCell {
                        kind,
                        ch,
                        shade,
                        tint: 0.45,
                        z,
                    },
                );
            }
            continue;
        }

        if half_cols < 0.78 {
            let shade = if is_back { 0.36 } else { 0.62 };
            canvas.plot(
                center_col,
                row,
                SimCell {
                    kind,
                    ch: stroke,
                    shade,
                    tint: 0.45,
                    z,
                },
            );
        } else {
            let span = half_cols.round() as isize;
            for ox in -span..=span {
                let col = center_col + ox;
                let frac = (ox as f32 / span.max(1) as f32).clamp(-1.0, 1.0);
                let is_left_edge = ox == -span;
                let is_right_edge = ox == span;

                let mut shade = 0.64 - 0.36 * frac;
                if is_back {
                    shade *= 0.65;
                }

                let ch = if is_left_edge {
                    if stroke == '/' || stroke == '\\' {
                        stroke
                    } else if span >= 2 && (row.abs() % 4 == 0) {
                        '('
                    } else {
                        '|'
                    }
                } else if is_right_edge {
                    if stroke == '/' || stroke == '\\' {
                        stroke
                    } else if span >= 2 && (row.abs() % 4 == 2) {
                        ')'
                    } else {
                        '|'
                    }
                } else {
                    let h = ((tex_seed.wrapping_mul(17)
                        ^ (ox.unsigned_abs() as u32).wrapping_mul(31)
                        ^ (row.unsigned_abs() as u32).wrapping_mul(11))
                        % 8) as usize;
                    match h {
                        0 | 1 => '#',
                        2 | 3 => '|',
                        4 => ':',
                        5 => ';',
                        6 => '%',
                        _ => stroke,
                    }
                };

                canvas.plot(
                    col,
                    row,
                    SimCell {
                        kind,
                        ch,
                        shade: shade.clamp(0.15, 0.95),
                        tint: 0.5 - 0.25 * frac,
                        z: if is_left_edge || is_right_edge {
                            z + 1
                        } else {
                            z
                        },
                    },
                );
            }
        }
    }
}

#[inline]
fn directional_wood_char(dc: f32, dr: f32) -> char {
    let abs_c = dc.abs();
    let abs_r = dr.abs();
    if abs_c < 0.15 && abs_r < 0.15 {
        return '|';
    }
    let slope = abs_r / (abs_c + 0.0001);
    if slope > 1.75 {
        '|'
    } else if slope < 0.36 {
        if dr > 0.08 {
            '_'
        } else {
            '-'
        }
    } else if (dc > 0.0 && dr < 0.0) || (dc < 0.0 && dr > 0.0) {
        '/'
    } else {
        '\\'
    }
}

fn draw_foliage_layer(
    canvas: &mut Canvas,
    vp: &Viewport,
    tree: &BonsaiTree,
    wind: &WindField,
    time: f32,
    layer: DepthLayer,
    base_z: i16,
) {
    let kind = if layer == DepthLayer::Back {
        CellKind::FoliageBack
    } else {
        CellKind::Foliage
    };

    for (bi, branch) in tree.branches.iter().enumerate() {
        for (pi, pad) in branch.pads.iter().enumerate() {
            if pad.depth != layer {
                continue;
            }
            let pad_z = base_z + ((bi + pi) as i16 % 4);
            rasterize_cloud_pad(canvas, vp, tree, branch, pad, wind, time, kind, layer, pad_z);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn rasterize_cloud_pad(
    canvas: &mut Canvas,
    vp: &Viewport,
    tree: &BonsaiTree,
    branch: &Branch,
    pad: &FoliagePad,
    wind: &WindField,
    time: f32,
    kind: CellKind,
    layer: DepthLayer,
    base_z: i16,
) {
    let (px, py) = deformed_branch_pos(tree, branch, pad.attach_idx);
    let ang = branch_pad_angle(tree, branch, pad.attach_idx);
    let cos_a = ang.cos();
    let sin_a = ang.sin();

    let (cx_w, cy_w) = (
        px + pad.center_ox * cos_a + pad.center_oy * sin_a,
        py - pad.center_ox * sin_a + pad.center_oy * cos_a,
    );

    let pad_rustle = wind.rustle(cx_w, cy_w);
    let bound_rx = pad.rx * 1.28 + 0.5;
    let bound_ry = pad.ry * 1.32 + 0.5;

    let (min_c_f, max_r_f) = vp.world_to_cell(cx_w - bound_rx, cy_w - bound_ry);
    let (max_c_f, min_r_f) = vp.world_to_cell(cx_w + bound_rx, cy_w + bound_ry);

    let c0 = (min_c_f.floor() as isize).max(0);
    let c1 = (max_c_f.ceil() as isize).min(vp.width as isize - 1);
    let r0 = (min_r_f.floor() as isize).max(0);
    let r1 = (max_r_f.ceil() as isize).min(vp.height as isize - 1);

    let seed_f = (pad.seed % 1024) as f32 * 0.073;
    let fullness_bias = (1.0 - pad.fullness) * 0.14;

    for row in r0..=r1 {
        for col in c0..=c1 {
            let (wx, wy) = vp.cell_to_world(col as f32, row as f32);
            let dx = wx - px;
            let dy = wy - py;

            let mut lx = dx * cos_a - dy * sin_a;
            let ly = dx * sin_a + dy * cos_a;

            if pad.windswept {
                lx -= (ly - pad.center_oy) * 0.24 * branch.side;
            }

            let mut field = 0.0f32;
            for lobe in &pad.lobes {
                let ux = (lx - lobe.ox) / lobe.rx.max(0.4);
                let raw_uy = (ly - lobe.oy) / lobe.ry.max(0.35);
                let uy = if raw_uy < 0.0 {
                    raw_uy * 1.48
                } else {
                    raw_uy * 0.96
                };
                let r2 = ux * ux + uy * uy;
                if r2 < 3.6 {
                    field += (-r2 * 1.42).exp();
                }
            }

            if field < 0.18 {
                continue;
            }

            let organic = 0.095 * (lx * 2.1 + seed_f).sin() * (ly * 2.7 - seed_f * 0.6).cos()
                + 0.055 * (lx * 4.3 - ly * 3.8 + seed_f).sin();
            let flutter = if pad_rustle.abs() > 0.22 {
                0.045 * pad_rustle * (lx * 1.8 + time * 2.4 + seed_f).sin()
            } else {
                0.0
            };

            let density = field + organic + flutter - fullness_bias;
            let threshold = 0.56;
            if density < threshold {
                continue;
            }

            let ny = ((ly - pad.center_oy) / pad.ry.max(0.5)).clamp(-1.0, 1.0);
            let nx = ((lx - pad.center_ox) / pad.rx.max(0.5)).clamp(-1.0, 1.0);
            let edge_soft = ((density - threshold) / 0.28).clamp(0.0, 1.0);

            let mut shade = 0.46 + 0.42 * ny - 0.10 * nx + 0.12 * edge_soft;
            if pad_rustle.abs() > 0.45 && ny > 0.15 {
                shade += 0.08 * (lx * 1.6 + time * 3.1 + seed_f).sin();
            }
            if layer == DepthLayer::Back {
                shade *= 0.68;
            }
            shade = shade.clamp(0.08, 1.0);

            let gx = (lx * 2.8).round() as i32;
            let gy = (ly * 2.8).round() as i32;
            let cell_hash = (pad.seed
                ^ (gx.wrapping_mul(73856093) as u32)
                ^ (gy.wrapping_mul(19349663) as u32))
                .wrapping_mul(2654435761)
                >> 24;

            let shimmer = if pad_rustle.abs() > 0.68
                && (lx * 2.2 + time * 3.4 + seed_f).sin() > 0.68
            {
                1u32
            } else {
                0u32
            };
            let idx = ((cell_hash + shimmer) & 7) as usize;

            let ch = cloud_ascii_glyph(shade, edge_soft, idx, layer);
            let tint = (((cell_hash & 15) as f32) / 15.0 * 0.55 + shade * 0.45).clamp(0.0, 1.0);
            let z = base_z + if edge_soft > 0.4 { 3 } else { 1 };

            canvas.plot(
                col,
                row,
                SimCell {
                    kind,
                    ch,
                    shade,
                    tint,
                    z,
                },
            );
        }
    }
}

#[inline]
fn cloud_ascii_glyph(shade: f32, edge_soft: f32, idx: usize, layer: DepthLayer) -> char {
    if layer == DepthLayer::Back {
        const BACK: [char; 8] = ['#', '%', '&', '#', '%', '&', '@', '%'];
        return BACK[idx];
    }

    if edge_soft < 0.26 {
        if shade > 0.56 {
            const TOP_RIM: [char; 8] = ['*', '&', '+', '~', '^', '*', '&', '*'];
            return TOP_RIM[idx];
        } else {
            const BOT_RIM: [char; 8] = ['&', '%', '*', '#', '&', '~', '%', '&'];
            return BOT_RIM[idx];
        }
    }

    if shade < 0.36 {
        const UNDERSIDE: [char; 8] = ['#', '%', '&', '#', '%', '&', '@', '#'];
        UNDERSIDE[idx]
    } else if shade < 0.72 {
        const HEART: [char; 8] = ['&', '@', '&', '%', '#', '&', '*', '@'];
        HEART[idx]
    } else {
        const CROWN: [char; 8] = ['*', '&', '@', '+', '*', '&', '^', '*'];
        CROWN[idx]
    }
}

fn draw_leaves(
    canvas: &mut Canvas,
    vp: &Viewport,
    leaves: &[FallingLeaf],
    front: bool,
    z: i16,
) {
    for leaf in leaves {
        if leaf.state != LeafState::Falling || leaf.in_front != front {
            continue;
        }
        let (cf, rf) = vp.world_to_cell(leaf.x, leaf.y);
        let shade = (0.55 + 0.42 * leaf.alpha() * (0.7 + 0.3 * leaf.flutter_phase.cos()))
            .clamp(0.2, 1.0);
        canvas.plot(
            cf.round() as isize,
            rf.round() as isize,
            SimCell {
                kind: CellKind::FallingLeaf,
                ch: leaf.glyph(),
                shade,
                tint: leaf.tint,
                z,
            },
        );
    }
}

fn draw_settled_leaves(
    canvas: &mut Canvas,
    vp: &Viewport,
    tree: &BonsaiTree,
    leaves: &[FallingLeaf],
    z: i16,
) {
    let (soil_row, _, _, _, table_row) = pot_row_layout(vp, tree);
    for leaf in leaves {
        if leaf.state == LeafState::Falling {
            continue;
        }
        let alpha = leaf.alpha();
        if alpha <= 0.05 {
            continue;
        }
        let (cf, _) = vp.world_to_cell(leaf.x, leaf.y);
        let row = match leaf.state {
            LeafState::SettledSoil => soil_row,
            LeafState::SettledGround => table_row,
            LeafState::Falling => continue,
        };
        canvas.plot(
            cf.round() as isize,
            row,
            SimCell {
                kind: CellKind::SettledLeaf,
                ch: leaf.glyph(),
                shade: (0.25 + 0.65 * alpha).clamp(0.15, 0.95),
                tint: leaf.tint,
                z,
            },
        );
    }
}
