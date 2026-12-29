//! The soft snow around the rider. A small square of ground, eight points to a metre, that really sinks where the board goes, and a wider picture of every track and shadow.
//! Both wrap round like a scroll: moving a metre only fills in the metre that came into view.
use crate::math::*;
use crate::peak::*;
use crate::world::{shape, Prop};

pub const N: usize = 192; pub const M: usize = 1024; pub const C: f64 = 0.125; pub const DEEP: f64 = 0.95; pub const RIM: f64 = 0.32; const BLOCK: i64 = 8;
pub struct Drift { pub ground: Vec<f32>, pub map: Vec<u8>, g0: (i64, i64), m0: (i64, i64), pub ground_new: Vec<[i32; 4]>, pub map_new: Vec<[i32; 4]>, fresh: bool, touched: Option<(i64, i64, i64, i64)>, last: Option<V3> }
fn wrap_n(i: i64, n: usize) -> usize { i.rem_euclid(n as i64) as usize }
/// Split a stretch that runs off the end of the scroll into pieces that don't
fn pieces(list: &mut Vec<[i32; 4]>, x: i64, z: i64, w: i64, h: i64, n: usize) { let (w, h) = (w.min(n as i64), h.min(n as i64)); let (x, z) = (wrap_n(x, n) as i64, wrap_n(z, n) as i64); let n = n as i64; for (a, wa) in [(x, w.min(n - x)), (0, w - (n - x))] { if wa <= 0 { continue; } for (b, hb) in [(z, h.min(n - z)), (0, h - (n - z))] { if hb > 0 { list.push([a as i32, b as i32, wa as i32, hb as i32]); } } } }

impl Drift {
    pub fn new() -> Drift { Drift { ground: vec![0.0; N * N], map: vec![0; M * M * 4], g0: (0, 0), m0: (0, 0), ground_new: vec![], map_new: vec![], fresh: true, touched: None, last: None } }
    pub fn reset(&mut self) { self.fresh = true; self.last = None; self.touched = None; }
    pub fn corner(&self) -> (i64, i64) { self.g0 }
    pub fn follow(&mut self, pk: &mut Peak, p: V3, ahead: V3) {
        self.ground_new.clear(); self.map_new.clear(); let c = p + ahead; let g = ((c.x / C).floor() as i64 - N as i64 / 2, (c.z / C).floor() as i64 - N as i64 / 2); let snap = |x: f64| ((x / C / BLOCK as f64).floor() as i64) * BLOCK - M as i64 / 2; let m = (snap(p.x), snap(p.z));
        if self.fresh || (g.0 - self.g0.0).abs() >= N as i64 || (g.1 - self.g0.1).abs() >= N as i64 { self.g0 = g; self.land(pk, g.0, g.1, N as i64, N as i64); } else {
            let (dx, dz) = (g.0 - self.g0.0, g.1 - self.g0.1); let old = self.g0; self.g0 = g; if dx != 0 { let x = if dx > 0 { old.0 + N as i64 } else { g.0 }; self.land(pk, x, g.1, dx.abs(), N as i64); } if dz != 0 { let z = if dz > 0 { old.1 + N as i64 } else { g.1 }; self.land(pk, g.0, z, N as i64, dz.abs()); }
        }
        if self.fresh || (m.0 - self.m0.0).abs() >= M as i64 || (m.1 - self.m0.1).abs() >= M as i64 { self.m0 = m; self.paint(pk, m.0, m.1, M as i64, M as i64); } else {
            let (dx, dz) = (m.0 - self.m0.0, m.1 - self.m0.1); let old = self.m0; self.m0 = m; if dx != 0 { let x = if dx > 0 { old.0 + M as i64 } else { m.0 }; self.paint(pk, x, m.1, dx.abs(), M as i64); } if dz != 0 { let z = if dz > 0 { old.1 + M as i64 } else { m.1 }; self.paint(pk, m.0, z, M as i64, dz.abs()); }
        }
        self.fresh = false;
    }
    fn land(&mut self, pk: &Peak, x: i64, z: i64, w: i64, h: i64) { for j in z..z + h { let row = wrap_n(j, N) * N; for i in x..x + w { self.ground[row + wrap_n(i, N)] = pk.height(i as f64 * C, j as f64 * C) as f32; } } pieces(&mut self.ground_new, x, z, w, h, N); }
    /// New ground in the picture: clean snow, then the shadows of whatever stands near it
    fn paint(&mut self, pk: &mut Peak, x: i64, z: i64, w: i64, h: i64) {
        for j in z..z + h { let row = wrap_n(j, M) * M; for i in x..x + w { let q = (row + wrap_n(i, M)) * 4; self.map[q..q + 4].copy_from_slice(&[0, 0, 0, 255]); } }
        let (x0, z0, x1, z1) = (x as f64 * C, z as f64 * C, (x + w) as f64 * C, (z + h) as f64 * C); let l = crate::sky::light(pk.hour); let (a, b) = (Peak::cell_of(x0 - 19.0, z0 - 19.0), Peak::cell_of(x1 + 19.0, z1 + 19.0));
        for cj in a.1..=b.1 { for ci in a.0..=b.0 { pk.plant(ci, cj); let Some(c) = pk.cells.get(&(ci, cj)) else { continue }; for p in c.props.iter() { self.cast(pk, p, l, (x, z, x + w, z + h)); } } } pieces(&mut self.map_new, x, z, w, h, M);
    }
    fn cast(&mut self, pk: &Peak, p: &Prop, l: V3, r: (i64, i64, i64, i64)) {
        let tall = p.kind <= shape::LARCH; let (h, base, tip, dark) = match p.kind { 0..=8 => (p.scale, 0.235 * p.scale, 0.0, 0.92), 9 => (p.scale, 0.05 * p.scale, 0.0, 0.6), 10..=13 => (p.scale * 0.95, p.scale * 0.85, p.scale * 0.35, 0.9), 14 => (4.6 * p.scale, 4.0 * p.scale, 2.6 * p.scale, 0.9), 17 => (3.7 * p.scale, 0.08, 0.07, 0.6), 19 => (2.2, 0.6, 0.3, 0.85), 24 => (3.0, 2.3, 1.6, 0.9), _ => return };
        let flat = l.flat().len(); let u = v(-l.x / flat, 0.0, -l.z / flat); let rise = (pk.height(p.p.x + u.x * 3.0, p.p.z + u.z * 3.0) - pk.height(p.p.x, p.p.z)) / 3.0; let long = (h / (l.y / flat + rise).max(0.12)).min(17.0); let foot = if tall { 0.06 * p.scale + 0.4 } else { base * 1.15 }; let reach = foot * 1.9; let e = p.p + u * long; let pad = base.max(reach) + 0.8;
        let lo = |a: f64, b: f64, m: i64| ((a.min(b) - pad) / C).floor().max(m as f64) as i64; let hi = |a: f64, b: f64, m: i64| ((a.max(b) + pad) / C).ceil().min(m as f64) as i64; let (x0, z0, x1, z1) = (lo(p.p.x, e.x, r.0), lo(p.p.z, e.z, r.1), hi(p.p.x, e.x, r.2), hi(p.p.z, e.z, r.3)); let wide = base.max(tip) + 0.7;
        for j in z0..z1 { let z = (j as f64 + 0.5) * C - p.p.z; let row = wrap_n(j, M) * M; for i in x0..x1 {
            let x = (i as f64 + 0.5) * C - p.p.x; let t = (x * u.x + z * u.z) / long; let side = (x * u.z - z * u.x).abs(); let q = (row + wrap_n(i, M)) * 4;
            if t > -0.3 && t < 1.1 && side < wide { let tt = t.clamp(0.0, 1.0); let mut half = mix(base, tip, tt); if tall { half *= 0.78 + 0.34 * (1.0 - (tt * 8.0).fract()); } let sf = 0.14 + tt * if tall { 0.7 } else { 0.35 }; let a = 1.0 - ((side - half + sf * 0.5) / sf).clamp(0.0, 1.0); let b = if t < 0.0 { 1.0 - ((-t * long) / (base * 0.8 + 0.2)).min(1.0) } else { 1.0 - ((t - 0.9) / 0.2).clamp(0.0, 1.0) }; let k = a * a * (3.0 - 2.0 * a) * b * dark * (1.0 - 0.25 * tt); if k > 0.004 { let o = self.map[q + 2] as f64 / 255.0; self.map[q + 2] = ((1.0 - (1.0 - o) * (1.0 - k)) * 255.0) as u8; } }
            let m = x * x + z * z; if m < reach * reach { let n = 1.0 - m.sqrt() / reach; self.map[q + 3] = (self.map[q + 3] as f64 * (1.0 - n * n * 0.7)) as u8; }
        } }
    }
    fn index(&self, x: f64, z: f64) -> Option<usize> { let (i, j) = ((x / C).floor() as i64, (z / C).floor() as i64); if i <= self.m0.0 || j <= self.m0.1 || i >= self.m0.0 + M as i64 - 1 || j >= self.m0.1 + M as i64 - 1 { None } else { Some((wrap_n(j, M) * M + wrap_n(i, M)) * 4) } }
    /// Has somebody already ridden here? 0 to 1
    pub fn packed(&self, x: f64, z: f64) -> f64 { self.index(x, z).map_or(0.0, |q| (self.map[q] as f64 / 60.0).min(1.0)) }
    /// Press the board into the snow, all the way from the last place to this one. `nose` is where the board points, `side` which way it pushes snow (-1..1)
    pub fn press(&mut self, p: V3, nose: V3, sink: f64, side: f64, body: f64) {
        let from = self.last.unwrap_or(p); self.last = Some(p); if (p - from).len() > 4.0 { return; } let n = nose.flat().unit(); let across = v(-n.z, 0.0, n.x); let steps = ((p - from).len() / 0.10).ceil().max(1.0) as usize; let (long, half) = (0.72 + body, 0.17 + body * 0.8);
        for s in 1..=steps { let c = from.lerp(p, s as f64 / steps as f64); let r = long + 0.75; let (x0, z0, x1, z1) = (((c.x - r) / C).floor() as i64, ((c.z - r) / C).floor() as i64, ((c.x + r) / C).ceil() as i64, ((c.z + r) / C).ceil() as i64); self.touched = Some(self.touched.map_or((x0, z0, x1, z1), |t| (t.0.min(x0), t.1.min(z0), t.2.max(x1), t.3.max(z1))));
            for j in z0..z1 { for i in x0..x1 {
                let (x, z) = ((i as f64 + 0.5) * C, (j as f64 + 0.5) * C); let Some(q) = self.index(x, z) else { continue }; let (dx, dz) = (x - c.x, z - c.z); let (a, b) = ((dx * n.x + dz * n.z).abs() / long, dx * across.x + dz * across.z); let end = 1.0 - ease(0.80, 1.08, a); if end <= 0.0 { continue; }
                let e = b.abs(); let hole = (1.0 - ease(half - 0.03, half + 0.05 + sink * 0.34, e)) * end * sink / DEEP; let old = self.map[q] as f64 / 255.0; if hole > old { self.map[q] = (hole * 255.0) as u8; self.map[q + 1] = (self.map[q + 1] as f64 * (1.0 - hole / (hole + 0.05))) as u8; }
                let lean = 0.45 + 0.75 * (b * side).signum() * side.abs(); let far = half + 0.12 + sink * 0.34; let rim = ease(far - 0.12, far + 0.05, e) * (1.0 - ease(far + 0.08, far + 0.34, e)) * end * lean.max(0.0) * (sink * 0.55).min(RIM) / RIM * (1.0 - (old * 5.0).min(1.0)); let was = self.map[q + 1] as f64 / 255.0; if rim > was { self.map[q + 1] = (rim * 255.0) as u8; }                    // pushed-up snow along the edge
            } }
        }
    }
    pub fn lift(&mut self) { self.last = None; }
    pub fn seal(&mut self) { if let Some((x0, z0, x1, z1)) = self.touched.take() { let (a, b) = self.m0; let (x0, z0, x1, z1) = (x0.max(a), z0.max(b), x1.min(a + M as i64), z1.min(b + M as i64)); if x1 > x0 && z1 > z0 { pieces(&mut self.map_new, x0, z0, x1 - x0, z1 - z0, M); } } }
}
