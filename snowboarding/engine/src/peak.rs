//! Heli Drop: one whole open mountain made from a number. There is no trail: ridges, gullies, cliff bands, glades and deep snow, from the summit down to a valley where the helicopter waits.
use crate::math::*;
use crate::world::{prop, shape, Prop};
use std::collections::HashMap;

pub const FOOT: f64 = 2750.0;                                    // metres from the summit to the valley, on the map
pub const CELL: f64 = 32.0;                                      // trees and rocks are planted in squares this big, only when somebody comes near
#[derive(Clone, Copy, Default)]
struct Band { s: f64, h: f64, k: f64 }
#[derive(Default)]
pub struct Cell { pub props: Vec<Prop>, pub low: f64, pub high: f64, pub used: u32 }
pub struct Peak { lat: Vec<f64>, off: [f64; 8], base: Vec<f64>, bands: Vec<Band>, pub cells: HashMap<(i32, i32), Cell>, pub seed: u32, pub drop: f64, pub hour: f64, pub home: V3, spare: Vec<Vec<Prop>>, spiny: f64, woody: f64 }

impl Peak {
    pub fn new(lat: &[f64]) -> Peak { Peak { lat: lat.to_vec(), off: [0.0; 8], base: vec![], bands: vec![], cells: HashMap::new(), seed: 0, drop: 0.0, hour: 1.0, home: V3::default(), spare: vec![], spiny: 1.0, woody: 1.0 } }
    pub fn make(&mut self, seed: u32, hour: f64) {
        let mut g = Rng(seed.wrapping_mul(0x9E37_79B1) ^ 0x51ED_270B); for _ in 0..4 { g.f(); } self.seed = seed; self.spiny = g.range(0.55, 1.35); self.woody = g.range(0.75, 1.25);
        self.hour = if hour >= 0.0 { hour } else { [0.35, 0.85, 1.05, 1.2, 1.8, 2.55][g.pick(6)] };
        // how steep it is on the way down: a steep face, rolling middle, long runout
        let (top, mid, steep) = (g.range(560.0, 760.0), g.range(1500.0, 1800.0), g.range(0.74, 0.88)); 
        for _ in 0..5 { for o in self.off.iter_mut() { *o = g.range(0.0, 900.0); } let mut y = 0.0; self.base.clear(); for i in 0..4400 { let s = i as f64; let k = steep * ease(0.0, 45.0, s) * (1.0 - ease(top - 160.0, top + 220.0, s)) + 0.56 * ease(top - 160.0, top + 220.0, s) * (1.0 - ease(mid - 200.0, mid + 250.0, s)) + 0.41 * ease(mid - 200.0, mid + 250.0, s) * (1.0 - ease(FOOT - 330.0, FOOT - 60.0, s)) + 0.07 * (s / 60.0 + self.off[7]).sin() * ease(80.0, 200.0, s) * (1.0 - ease(FOOT - 500.0, FOOT - 200.0, s)); self.base.push(y); y -= k; }
            self.bands.clear(); let mut s = g.range(230.0, 330.0); while s < FOOT - 720.0 { self.bands.push(Band { s, h: g.range(4.5, 9.0) + g.f() * g.f() * 9.0, k: g.range(0.0, 500.0) }); s += g.range(190.0, 380.0); }
            if self.hollow() < 1.5 { break; } }                                                       // no pits to get stuck in: roll again if there is one
        self.drop = -self.base[FOOT as usize];
        for (_, mut c) in self.cells.drain() { c.props.clear(); if self.spare.len() < 900 { self.spare.push(c.props); } } self.home = V3::default(); let x = g.range(-60.0, 60.0); let z = -(FOOT - 20.0); self.home = v(x, self.height(x, z), z);
    }
    /// Pour water on the mountain: how deep is the deepest puddle?
    pub fn hollow(&self) -> f64 {
        const C: f64 = 12.0; const W: usize = 76; const H: usize = 226; let y: Vec<f32> = (0..W * H).map(|k| self.height(((k % W) as f64 - 37.5) * C, -((k / W) as f64 * C)) as f32).collect(); let mut fill = vec![f32::MAX; W * H]; let mut done = vec![false; W * H]; let mut heap = std::collections::BinaryHeap::new(); let key = |f: f32| (-f * 256.0) as i64; let mut worst: f32 = 0.0;
        for k in 0..W * H { let (i, j) = (k % W, k / W); if i == 0 || i == W - 1 || j == H - 1 { fill[k] = y[k]; heap.push((key(y[k]), k)); } }
        while let Some((_, k)) = heap.pop() { if done[k] { continue; } done[k] = true; let (i, j) = ((k % W) as i32, (k / W) as i32); for (a, b) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (1, -1), (-1, 1), (-1, -1)] { let (i, j) = (i + a, j + b); if i < 0 || j < 0 || i >= W as i32 || j >= H as i32 { continue; } let m = j as usize * W + i as usize; let f = y[m].max(fill[k]); if !done[m] && f < fill[m] { fill[m] = f; worst = worst.max(f - y[m]); heap.push((key(f), m)); } } } worst as f64
    }
    fn at(&self, i: i64, j: i64) -> f64 { self.lat[((i * 71 + j * 193) & 4095) as usize] }
    #[inline]
    fn noise(&self, x: f64, y: f64) -> f64 { let (i, j) = (x.floor(), y.floor()); let (u, w) = (x - i, y - j); let (i, j) = (i as i64, j as i64); let (a, b) = (u * u * (3.0 - 2.0 * u), w * w * (3.0 - 2.0 * w)); mix(mix(self.at(i, j), self.at(i + 1, j), a), mix(self.at(i, j + 1), self.at(i + 1, j + 1), a), b) }
    fn base_at(&self, s: f64) -> f64 { if s < 0.0 { return s * 0.62 + (1.0 - (s / 30.0).exp()) * 14.0; } let s = s.min(4398.0); let i = s as usize; mix(self.base[i], self.base[i + 1], s - i as f64) }
    /// How rough the ground is here: nothing at the summit or in the valley
    fn wild(s: f64) -> f64 { ease(30.0, 330.0, s) * (1.0 - 0.45 * ease(1500.0, 2200.0, s)) * (1.0 - ease(FOOT - 420.0, FOOT - 110.0, s)) }
    fn spine(&self, x: f64, s: f64) -> (f64, f64) { let bent = x + self.noise(x / 230.0 + self.off[0], s / 230.0) * 58.0; let n = self.noise(bent / 150.0 + self.off[1], s / 760.0 + self.off[2]); ((n * n + 0.0025).sqrt(), bent) }
    /// The sides of the valley. They lean in, so wherever you go down the front you end up at the helicopter
    fn flank(&self, x: f64, s: f64) -> f64 { let on = ease(220.0, 1000.0, s); if on <= 0.0 { return 0.0; } let q = ((x + 130.0 * self.noise(s / 620.0 + self.off[6], 5.0)).abs() - 420.0).max(0.0); if q <= 0.0 { 0.0 } else { ((q * q + 8100.0).sqrt() - 90.0) * 0.46 * on } }
    /// Big shapes only: enough for shadows cast by ridges, at half the work
    pub fn rough(&self, x: f64, z: f64) -> f64 { let s = -z; let w = Peak::wild(s); let mut y = self.base_at(s) - ((x * x + 1600.0).sqrt() - 40.0) * 0.60 * (-s.max(0.0) / 430.0).exp() + self.flank(x, s); if w > 0.0 { let (n, _) = self.spine(x, s); y += w * (62.0 * (1.0 - 1.7 * n).max(-0.35) + 9.0 * self.noise(x / 95.0, s / 95.0 + self.off[4])); } y }
    pub fn height(&self, x: f64, z: f64) -> f64 {
        let s = -z; let w = Peak::wild(s); let mut y = self.base_at(s) - ((x * x + 1600.0).sqrt() - 40.0) * 0.60 * (-s.max(0.0) / 430.0).exp() + self.flank(x, s);
        if w > 0.0 {
            let (n, bent) = self.spine(x, s); y += w * (62.0 * (1.0 - 1.7 * n).max(-0.35) + 9.0 * self.noise(x / 95.0, s / 95.0 + self.off[4]));
            let m = self.noise(bent / 47.0 + self.off[3], s / 260.0); y += w * self.spiny * 11.0 * (1.0 - 2.0 * (m * m + 0.004).sqrt()).max(-0.3) * ease(140.0, 420.0, s) * (1.0 - ease(1500.0, 2000.0, s));                                        // spines: little ridges side by side
            for b in self.bands.iter() { let far = s - b.s; if far < -165.0 { break; } if far > 95.0 { continue; } let on = ease(-0.02, 0.30, self.noise(x / 82.0 + b.k, b.k)); if on <= 0.0 { continue; } let d = far - self.noise(x / 170.0, b.k + 3.0) * 62.0 - self.noise(x / 41.0, b.k + 7.0) * 9.0; y += on * b.h * w * (ease(-64.0, -1.6, d) - ease(-1.6, 0.9, d)); }
            y += w * 2.3 * self.noise(x / 33.0 + 5.0, s / 33.0);
        }
        y + (0.16 + 0.40 * w) * self.noise(x / 12.5, s / 12.5 + 9.0)                                                                // drifts and pillows
    }
    pub fn normal(&self, x: f64, z: f64, e: f64) -> V3 { v(self.height(x - e, z) - self.height(x + e, z), 2.0 * e, self.height(x, z - e) - self.height(x, z + e)).unit() }
    /// How deep the soft snow is. The wind strips ridges and fills hollows
    pub fn depth(&self, x: f64, z: f64) -> f64 { let s = -z; let w = Peak::wild(s); let (n, _) = self.spine(x, s); let d = mix(0.46, 0.14 + 0.82 * ease(0.03, 0.42, n), w) + 0.10 * self.noise(x / 21.0, s / 21.0); (d * (0.45 + 0.55 * ease(0.0, 160.0, s)) * (1.0 - 0.6 * ease(FOOT - 200.0, FOOT - 40.0, s))).clamp(0.05, 0.92) }
    /// How thick the forest is, 0 to 1
    pub fn forest(&self, x: f64, z: f64) -> f64 { let s = -z; let line = 0.36 + 0.05 * self.noise(x / 200.0, 3.0); let up = ease(line * FOOT, (line + 0.20) * FOOT, s); if up <= 0.0 { return 0.0; } let clear = 1.0 - ease(90.0, 40.0, (x - self.home.x).hypot(z - self.home.z)); up * ease(-0.18, 0.38, self.noise(x / 125.0 + self.off[5], s / 210.0)) * self.woody.min(1.1) * clear }

    // ---------------------------------------------------------- trees and rocks
    pub fn plant(&mut self, i: i32, j: i32) {
        if self.cells.contains_key(&(i, j)) { return; } let mut out = self.spare.pop().unwrap_or_default(); let (x0, z0) = (i as f64 * CELL, j as f64 * CELL); let mut g = Rng(self.seed ^ (i as u32).wrapping_mul(0x8DA6_B343) ^ (j as u32).wrapping_mul(0xD816_3841)); for _ in 0..3 { g.f(); }
        let (cx, cz) = (x0 + CELL / 2.0, z0 + CELL / 2.0); let f = self.forest(cx, cz); let s = -cz; let n = (f * 9.5 + g.f() * 0.95 * (f > 0.02) as u8 as f64) as usize; let mut low = f64::MAX; let mut high = f64::MIN;
        for _ in 0..n { let (x, z) = (x0 + g.f() * CELL, z0 + g.f() * CELL); let (k, yaw, tint, h) = (g.f(), g.range(0.0, TAU), g.f(), g.range(4.5, 12.5)); let m = self.normal(x, z, 1.5); if m.y < 0.70 || out.iter().any(|q: &Prop| (q.p.x - x).hypot(q.p.z - z) < 3.6) { continue; } let kind = if k < 0.40 { shape::PINE[0] } else if k < 0.64 { shape::PINE[1] } else if k < 0.96 { shape::PINE[2] } else { shape::LARCH }; let y = self.height(x, z) - 0.55; out.push(Prop { r: 0.16 + h * 0.020, h: h * 0.75, tint, ..prop(kind, v(x, y, z), yaw, h) }); }
        if s > 60.0 && s < FOOT - 250.0 { let (n1, _) = self.spine(cx, s); if n1 < 0.20 || g.f() < 0.10 { for _ in 0..1 + g.pick(3) { if g.f() < 0.45 { continue; } let (x, z, k, yaw, tint) = (x0 + g.f() * CELL, z0 + g.f() * CELL, g.range(0.6, 2.9), g.range(0.0, TAU), g.f()); let y = self.height(x, z) - 0.35 * k; out.push(Prop { r: k * 0.85, h: k * 0.95, tint, ..prop(shape::ROCK[g.pick(3)], v(x, y, z), yaw, k) }); } } }
        let (hx, hz) = (self.home.x, self.home.z); let mut camp = |kind: u8, dx: f64, dz: f64, yaw: f64, k: f64, r: f64| { let (x, z) = (hx + dx, hz + dz); if x >= x0 && x < x0 + CELL && z >= z0 && z < z0 + CELL { out.push(Prop { r, h: 5.0, ..prop(kind, v(x, self.height(x, z) - 0.15, z), yaw, k) }); } };
        for (dx, dz, yaw) in [(-34.0, -30.0, 0.5), (30.0, -38.0, -0.45), (-4.0, -52.0, 0.05)] { camp(shape::CABIN, dx, dz, yaw, 1.15, 4.6); } for a in 0..12 { let t = a as f64 / 12.0 * TAU; camp(if a % 2 == 0 { shape::FLAG_R } else { shape::FLAG_B }, 15.0 * t.cos(), 15.0 * t.sin(), t, 1.2, 0.0); } for (dx, dz) in [(-18.0, -22.0), (18.0, -24.0), (-22.0, 12.0), (24.0, 10.0)] { camp(shape::LAMP, dx, dz, 0.0, 1.3, 0.25); } camp(shape::SNOWMAN, 11.0, -31.0, 0.0, 1.2, 0.75); camp(shape::GROOMER, 44.0, 6.0, 0.9, 1.1, 2.8);
        for p in out.iter() { low = low.min(p.p.y); high = high.max(p.p.y + if p.kind <= shape::LARCH { p.scale } else { 6.0 }); } self.cells.insert((i, j), Cell { props: out, low, high, used: 0 });
    }
    pub fn cell_of(x: f64, z: f64) -> (i32, i32) { ((x / CELL).floor() as i32, (z / CELL).floor() as i32) }
    /// Drop squares nobody has been near for a while
    pub fn prune(&mut self, now: u32, keep: usize) { if self.cells.len() < keep { return; } let spare = &mut self.spare; self.cells.retain(|_, c| { if now.wrapping_sub(c.used) < 240 { return true; } let mut p = std::mem::take(&mut c.props); p.clear(); if spare.len() < 900 { spare.push(p); } false }); }
}
