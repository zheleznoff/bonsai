use crate::rng::Rng;

#[derive(Debug, Clone)]
struct WindGust {
    center_x: f32,
    travel_vel: f32,
    half_width: f32,
    peak_force: f32,
    vertical_swirl: f32,
    age: f32,
    duration: f32,
}

impl WindGust {
    fn envelope(&self) -> f32 {
        if self.age <= 0.0 || self.age >= self.duration {
            return 0.0;
        }
        let u = self.age / self.duration;
        let rise = (u / 0.28).min(1.0);
        let smooth_rise = rise * rise * (3.0 - 2.0 * rise);
        let tail = ((1.0 - u) / 0.72).clamp(0.0, 1.0);
        let smooth_tail = tail * tail * (3.0 - 2.0 * tail);
        smooth_rise * smooth_tail
    }

    fn force_at(&self, wx: f32, wy: f32) -> (f32, f32) {
        let env = self.envelope();
        if env <= 0.0001 {
            return (0.0, 0.0);
        }
        let dx = (wx - self.center_x) / self.half_width.max(1.0);
        let spatial = (-dx * dx * 0.65).exp();
        let height_factor = 0.75 + 0.35 * (wy / 24.0).clamp(0.0, 1.4);
        let fx = self.peak_force * env * spatial * height_factor;
        let fy = self.vertical_swirl * env * spatial * (dx * 1.4).sin();
        (fx, fy)
    }
}

#[derive(Debug, Clone)]
pub struct WindField {
    prevailing_bias: f32,
    intensity: f32,
    ambient: f32,
    ambient_target: f32,
    gusts: Vec<WindGust>,
    next_gust_in: f32,
    phases: [f32; 6],
    phase_drift: [f32; 6],
    time: f32,
}

const BASE_FREQS: [f32; 6] = [
    0.43,
    0.43 * 1.618034,
    1.13 * 1.414214,
    1.79 * 1.732051,
    2.67 * 1.118034,
    3.91 * 1.259921,
];

impl WindField {
    pub fn new(rng: &mut Rng, prevailing_bias: f32, intensity: f32) -> Self {
        let mut phases = [0.0; 6];
        for p in &mut phases {
            *p = rng.range(0.0, std::f32::consts::TAU);
        }
        Self {
            prevailing_bias,
            intensity: intensity.clamp(0.0, 3.0),
            ambient: prevailing_bias * 0.35 + rng.range(-0.18, 0.18),
            ambient_target: prevailing_bias * 0.4 + rng.range(-0.25, 0.25),
            gusts: Vec::with_capacity(4),
            next_gust_in: rng.range(1.8, 5.5),
            phases,
            phase_drift: [0.0; 6],
            time: 0.0,
        }
    }

    pub fn set_intensity(&mut self, intensity: f32) {
        self.intensity = intensity.clamp(0.0, 3.0);
    }

    pub fn intensity(&self) -> f32 {
        self.intensity
    }

    pub fn set_prevailing_bias(&mut self, bias: f32) {
        self.prevailing_bias = bias.clamp(-1.0, 1.0);
    }

    pub fn trigger_gust(&mut self, rng: &mut Rng) {
        self.spawn_gust(rng, true);
    }

    pub fn step(&mut self, dt: f32, rng: &mut Rng) {
        if dt <= 0.0 {
            return;
        }
        self.time += dt;
        let sqrt_dt = dt.sqrt();

        let target_mean = self.prevailing_bias * 0.42;
        self.ambient_target +=
            (target_mean - self.ambient_target) * (0.09 * dt) + rng.normal() * 0.14 * sqrt_dt;
        self.ambient_target = self.ambient_target.clamp(-0.95, 0.95);

        self.ambient +=
            (self.ambient_target - self.ambient) * (0.55 * dt) + rng.normal() * 0.08 * sqrt_dt;
        self.ambient = self.ambient.clamp(-1.2, 1.2);

        for i in 0..6 {
            self.phase_drift[i] +=
                (-0.4 * self.phase_drift[i]) * dt + rng.normal() * 0.22 * sqrt_dt;
            self.phase_drift[i] = self.phase_drift[i].clamp(-0.6, 0.6);
            self.phases[i] += (BASE_FREQS[i] + self.phase_drift[i]) * dt;
            if self.phases[i] > 10_000.0 {
                self.phases[i] -= 10_000.0;
            }
        }

        for gust in &mut self.gusts {
            gust.age += dt;
            gust.center_x += gust.travel_vel * dt;
        }
        self.gusts.retain(|g| g.age < g.duration);

        self.next_gust_in -= dt;
        if self.next_gust_in <= 0.0 {
            if self.intensity > 0.05 && self.gusts.len() < 3 {
                self.spawn_gust(rng, false);
            }
            let u = rng.f32().max(0.04);
            self.next_gust_in = (-u.ln() * 4.2).clamp(2.2, 13.5);
        }
    }

    fn spawn_gust(&mut self, rng: &mut Rng, boosted: bool) {
        let dir = if self.prevailing_bias.abs() > 0.25 {
            if rng.chance(0.84) {
                self.prevailing_bias.signum()
            } else {
                -self.prevailing_bias.signum()
            }
        } else if self.ambient.abs() > 0.15 && rng.chance(0.68) {
            self.ambient.signum()
        } else {
            rng.sign()
        };

        let strength = if boosted {
            rng.range(0.95, 1.45)
        } else {
            rng.range(0.45, 1.15)
        };
        let duration = rng.range(3.8, 7.8);
        let travel_speed = rng.range(7.0, 14.0);
        let start_x = -dir * rng.range(18.0, 28.0);

        self.gusts.push(WindGust {
            center_x: start_x,
            travel_vel: dir * travel_speed,
            half_width: rng.range(10.0, 18.0),
            peak_force: dir * strength,
            vertical_swirl: rng.range(-0.28, 0.34),
            age: 0.0,
            duration,
        });
    }

    pub fn sample(&self, wx: f32, wy: f32) -> (f32, f32) {
        if self.intensity <= 0.001 {
            return (0.0, 0.0);
        }

        let sx = wx * 0.075;
        let sy = wy * 0.095;

        let wave_x = 0.26 * (self.phases[0] - sx * 1.1 + sy * 0.3).sin()
            + 0.18 * (self.phases[1] - sx * 1.7 - sy * 0.5).sin()
            + 0.11 * (self.phases[2] + sx * 0.9 + sy * 1.2).sin()
            + 0.06 * (self.phases[3] - sx * 2.3 + sy * 0.8).sin();

        let wave_y = 0.08 * (self.phases[1] + sx * 1.3 + sy * 0.7).cos()
            + 0.05 * (self.phases[4] - sx * 1.9 + sy * 1.4).sin();

        let mut gx = 0.0;
        let mut gy = 0.0;
        for gust in &self.gusts {
            let (fx, fy) = gust.force_at(wx, wy);
            gx += fx;
            gy += fy;
        }

        let height_scale = 0.72 + 0.32 * (wy / 22.0).clamp(0.0, 1.3);
        let vx = (self.ambient + wave_x * height_scale + gx) * self.intensity;
        let vy = (wave_y + gy) * self.intensity;
        (vx, vy)
    }

    pub fn rustle(&self, wx: f32, wy: f32) -> f32 {
        if self.intensity <= 0.001 {
            return 0.0;
        }
        let local_speed = self.sample(wx, wy).0.abs();
        let amp = (0.15 + local_speed * 0.65).min(1.2);
        let shimmer = 0.6 * (self.phases[4] + wx * 0.45 - wy * 0.35).sin()
            + 0.4 * (self.phases[5] - wx * 0.62 + wy * 0.51).cos();
        shimmer * amp * self.intensity
    }

    pub fn current_strength(&self) -> f32 {
        let (vx, _) = self.sample(0.0, 14.0);
        vx.abs()
    }

    pub fn label(&self) -> &'static str {
        let s = self.current_strength();
        if s < 0.20 {
            "calm"
        } else if s < 0.55 {
            "light breeze"
        } else if s < 1.05 {
            "gentle wind"
        } else {
            "passing gust"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wind_evolves_without_nan_and_responds_to_gusts() {
        let mut rng = Rng::from_seed(99);
        let mut wind = WindField::new(&mut rng, 0.2, 1.0);
        let mut samples = Vec::new();
        for step in 0..400 {
            if step == 100 {
                wind.trigger_gust(&mut rng);
            }
            wind.step(0.05, &mut rng);
            let (vx, vy) = wind.sample(2.0, 12.0);
            assert!(vx.is_finite() && vy.is_finite());
            samples.push(vx);
        }
        let min = samples.iter().copied().fold(f32::INFINITY, f32::min);
        let max = samples.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        assert!(max - min > 0.3, "wind should vary dynamically over time");
    }

    #[test]
    fn zero_intensity_wind_is_still() {
        let mut rng = Rng::from_seed(7);
        let mut wind = WindField::new(&mut rng, 0.5, 0.0);
        wind.step(0.5, &mut rng);
        assert_eq!(wind.sample(0.0, 10.0), (0.0, 0.0));
        assert_eq!(wind.rustle(0.0, 10.0), 0.0);
    }
}
