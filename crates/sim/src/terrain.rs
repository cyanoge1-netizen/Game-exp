//! 1:1 port of deterministic PRNG, value noise, `fbm`, coastal waterline,
//! terrain height, and crater deformation (`index.html:3519-3570, 5093-5242`).

use crate::constants::{MapMeta, MAX_CRATERS, SEA_Y};

#[derive(Debug, Clone)]
pub struct SeedRng {
    state: u32,
}

impl SeedRng {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    pub fn next_f32(&mut self) -> f32 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let mut t = (self.state ^ (self.state >> 15)).wrapping_mul(1 | self.state);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        ((t ^ (t >> 14)) as f64 / 4_294_967_296.0) as f32
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next_f32()
    }
}

#[inline]
pub fn hash2(x: i32, y: i32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
    h = (h ^ ((h as u32 >> 13) as i32)).wrapping_mul(1_274_126_177);
    h ^= (h as u32 >> 16) as i32;
    ((h as u32) as f64 / 4_294_967_296.0) as f32
}

#[inline]
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn vnoise(x: f32, y: f32, period: i32) -> f32 {
    let mut xi = x.floor() as i32;
    let mut yi = y.floor() as i32;
    let xf = x - xi as f32;
    let yf = y - yi as f32;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let mut x1 = xi + 1;
    let mut y1 = yi + 1;
    if period > 0 {
        xi = xi.rem_euclid(period);
        yi = yi.rem_euclid(period);
        x1 = x1.rem_euclid(period);
        y1 = y1.rem_euclid(period);
    }
    let a = hash2(xi, yi);
    let b = hash2(x1, yi);
    let c = hash2(xi, y1);
    let d = hash2(x1, y1);
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

pub fn fbm(x: f32, y: f32, octaves: u32, period: i32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut norm = 0.0;
    let mut p = period;
    for _ in 0..octaves {
        sum += amp * vnoise(x * freq, y * freq, if period > 0 { p } else { 0 });
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
        p = p.saturating_mul(2);
    }
    sum / norm.max(1e-6)
}

#[derive(Debug, Clone)]
pub struct Crater {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub r2: f32,
    pub depth: f32,
    pub time: f32,
    pub seed: f32,
}

#[derive(Debug, Clone)]
pub struct Terrain {
    pub map: MapMeta,
    pub craters: Vec<Crater>,
    pub dirty: bool,
}

impl Terrain {
    pub fn new(map: MapMeta) -> Self {
        Self { map, craters: Vec::with_capacity(MAX_CRATERS), dirty: true }
    }

    pub fn coast_x(&self, z: f32) -> Option<f32> {
        self.map.coast_x.map(|cx| cx + (z * 0.0023 + 1.3).sin() * 22.0 + (z * 0.0071 + 0.4).sin() * 9.0)
    }

    pub fn coast_d(&self, x: f32, z: f32) -> f32 {
        self.coast_x(z).map_or(-1e9, |cx| x - cx)
    }

    pub fn beach_profile(d: f32) -> f32 {
        if d <= -120.0 {
            0.0
        } else if d <= 0.0 {
            SEA_Y * (d + 120.0) / 120.0
        } else if d <= 70.0 {
            SEA_Y - (d / 70.0) * 2.6
        } else {
            SEA_Y - 2.6 - ((d - 70.0) * 0.045).min(16.0)
        }
    }

    pub fn ground_land(&self, x: f32, z: f32) -> f32 {
        let d = (x * x + z * z).sqrt();
        let m = smoothstep(self.map.town_r, 1250.0, d);
        if m <= 0.0 {
            return 0.0;
        }
        let big = (fbm(x * 0.0016 + 11.3, z * 0.0016 - 7.1, 5, 0) - 0.5) * 120.0 * self.map.amp;
        let ridge = ((fbm(x * 0.004 - 3.0, z * 0.004 + 9.0, 3, 0) - 0.5).abs() * 2.0).powf(1.5) * 14.0 * self.map.ridge;
        let m2 = smoothstep(900.0, 2200.0, d);
        let near = if self.map.ridge > 1.5 {
            (fbm(x * 0.0065 + 4.0, z * 0.0065 - 2.0, 3, 0) - 0.5)
                * 26.0
                * self.map.amp
                * (0.35 + 0.65 * smoothstep(self.map.town_r - 120.0, self.map.town_r + 260.0, d))
        } else {
            0.0
        };
        (big * (0.25 + 0.75 * m2) + ridge * m2 + near + (fbm(x * 0.02, z * 0.02, 2, 0) - 0.5) * 2.5 * self.map.rough) * m
    }

    pub fn ground_base(&self, x: f32, z: f32) -> f32 {
        if self.map.coast_x.is_some() {
            let cd = self.coast_d(x, z);
            if cd > -320.0 {
                let keep = 1.0 - smoothstep(-320.0, -125.0, cd);
                let dune = if cd > -112.0 && cd < -6.0 {
                    (fbm(x * 0.05 + 2.0, z * 0.05 - 4.0, 2, 0) - 0.5)
                        * 0.5
                        * smoothstep(-112.0, -90.0, cd)
                        * (1.0 - smoothstep(-30.0, -6.0, cd))
                } else {
                    0.0
                };
                let land = if keep > 0.0 { self.ground_land(x, z) * keep } else { 0.0 };
                return land + Self::beach_profile(cd) + dune;
            }
        }
        self.ground_land(x, z)
    }

    pub fn crater_depth(&self, x: f32, z: f32) -> f32 {
        let mut d = 0.0;
        for c in &self.craters {
            let dx = x - c.x;
            let dz = z - c.z;
            let r2 = dx * dx + dz * dz;
            if r2 >= c.r2 {
                continue;
            }
            let t = r2.sqrt() / c.r;
            let k = 1.0 - t * t;
            d += c.depth * k * k;
        }
        d
    }

    #[inline]
    pub fn ground_h(&self, x: f32, z: f32) -> f32 {
        let b = self.ground_base(x, z);
        if self.craters.is_empty() { b } else { b - self.crater_depth(x, z) }
    }

    #[inline]
    pub fn is_water(&self, x: f32, z: f32) -> bool {
        self.map.coast_x.is_some() && self.ground_base(x, z) < SEA_Y - 0.15
    }

    #[inline]
    pub fn surf_h(&self, x: f32, z: f32) -> f32 {
        let g = self.ground_h(x, z);
        if self.map.coast_x.is_some() && g < SEA_Y { SEA_Y } else { g }
    }

    pub fn too_deep(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> bool {
        if self.map.coast_x.is_none() {
            return false;
        }
        let g1 = self.ground_base(x1, z1);
        g1 < SEA_Y - 1.1 && g1 < self.ground_base(x0, z0)
    }

    pub fn add_crater(&mut self, x: f32, z: f32, r: f32, depth: Option<f32>, time: f32, seed: f32) {
        if r < 3.0 || self.is_water(x, z) {
            return;
        }
        let depth = depth.unwrap_or_else(|| (r * 0.2).clamp(0.5, 6.0));
        for c in &mut self.craters {
            if ((c.x - x).powi(2) + (c.z - z).powi(2)).sqrt() < c.r.max(r) * 0.62 {
                c.x = (c.x + x) * 0.5;
                c.z = (c.z + z) * 0.5;
                c.r = c.r.max(r) * 1.06;
                c.r2 = c.r * c.r;
                c.depth = c.depth.max(depth) * 1.04;
                c.time = time;
                self.dirty = true;
                return;
            }
        }
        self.craters.push(Crater { x, z, r, r2: r * r, depth, time, seed });
        while self.craters.len() > MAX_CRATERS {
            self.craters.remove(0);
        }
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::MAPS;

    #[test]
    fn flat_inside_town_and_crater_digs_ground() {
        let mut t = Terrain::new(MAPS[0]);
        assert_eq!(t.ground_h(0.0, 0.0), 0.0);
        t.add_crater(10.0, 10.0, 12.0, None, 1.0, 0.5);
        assert!(t.ground_h(10.0, 10.0) < -2.0);
    }

    #[test]
    fn coast_water_surface_clamps_to_sea_y() {
        let t = Terrain::new(MAPS[5]);
        assert!(t.is_water(650.0, 0.0));
        assert_eq!(t.surf_h(650.0, 0.0), SEA_Y);
    }
}
