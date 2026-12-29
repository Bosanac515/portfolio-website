//! A scarf or a cape: a small net of points tied to the rider's shoulders, pulled by speed and gravity.
use crate::math::*;
pub const ROWS: usize = 10; pub const COLS: usize = 5;
pub struct Cloth { p: Vec<V3>, old: Vec<V3>, pub kind: u8, started: bool }
impl Cloth {
    pub fn new() -> Cloth { Cloth { p: vec![V3::default(); ROWS * COLS], old: vec![V3::default(); ROWS * COLS], kind: 0, started: false } }
    pub fn reset(&mut self) { self.started = false; }
    /// `at`: where the top edge is tied. `back`: away from the rider's chest. `mid`: the middle of the body, to stay outside of
    pub fn step(&mut self, a: V3, b: V3, back: V3, mid: V3, up: V3, vel: V3, t: f64, dt: f64) {
        if self.kind == 0 { return; } let cape = self.kind == 2; let (long, spread) = if cape { (0.098, 1.75) } else { (0.115, 1.0) }; let pin = |c: usize| a.lerp(b, c as f64 / (COLS - 1) as f64); let k = |r: usize, c: usize| r * COLS + c; let mut settle = 0;
        if !self.started || (self.p[0] - a).len() > 3.0 { self.started = true; for r in 0..ROWS { for c in 0..COLS { self.p[k(r, c)] = pin(c) - UP * (r as f64 * long) + back * (r as f64 * 0.03); } } self.old.copy_from_slice(&self.p); settle = 90; }
        let n = if settle > 0 { settle } else { 3 }; let h = if settle > 0 { 0.012 } else { (dt / n as f64).min(0.012) }; let wide = (b - a).len() / (COLS - 1) as f64;
        for i in 0..n {
            let gust = v((t * 5.3 + i as f64).sin() * 2.0, (t * 7.1).sin() * 1.3, (t * 4.1).cos() * 2.0);
            for r in 1..ROWS { for c in 0..COLS { let q = k(r, c); let (p, o) = (self.p[q], self.old[q]); let mut v0 = (p - o) * if settle > 0 { 0.4 / h } else { 1.0 / h.max(1e-4) }; let fast = v0.len(); let most = 9.0 + vel.len() * 1.3; if fast > most { v0 = v0 * (most / fast); } let wind = (v0 * -1.0) * 3.2 + gust * (0.35 + vel.len() * 0.035) * (r as f64 / ROWS as f64) * ((t * 11.0 + r as f64 * 0.9 + c as f64 * 0.6).sin() * 0.8 + 0.7); let a = wind - UP * 9.8; self.old[q] = p; self.p[q] = p + v0 * h * 0.995 + a * (h * h); } }
            for c in 0..COLS { self.p[c] = pin(c); self.old[c] = self.p[c]; }
            for _ in 0..5 {
                for r in 1..ROWS { for c in 0..COLS { let (q, u) = (k(r, c), k(r - 1, c)); let d = self.p[q] - self.p[u]; let l = d.len().max(1e-5); let e = d * ((l - long) / l); if r == 1 { self.p[q] = self.p[q] - e; } else { self.p[q] = self.p[q] - e * 0.55; self.p[u] = self.p[u] + e * 0.45; } if c > 0 { let w = k(r, c - 1); let want = wide * mix(1.0, spread, r as f64 / ROWS as f64); let d = self.p[q] - self.p[w]; let l = d.len().max(1e-5); let e = d * ((l - want) / l * 0.5); self.p[q] = self.p[q] - e; self.p[w] = self.p[w] + e; } } }
                for r in 1..ROWS { for c in 0..COLS { let q = k(r, c); let d = self.p[q] - mid; let along = d.dot(up); let o = d - up * along; let l = o.len(); let fat = 0.23; if l < fat && along.abs() < 0.75 { let push = if l > 1e-4 { o * ((fat - l) / l) } else { back * fat }; self.p[q] = self.p[q] + (push + back * 0.01) * 0.6; } } }                       // not through the body
            }
        }
    }
    /// Where the middle of the free end is, from the shoulders
    pub fn tip(&self) -> V3 { self.p[(ROWS - 1) * COLS + COLS / 2] - self.p[COLS / 2] }
    /// Triangles: place from the eye, and which way they face
    pub fn write(&self, eye: V3, out: &mut Vec<f32>) {
        out.clear(); if self.kind == 0 || !self.started { return; } let g = |r: usize, c: usize| self.p[r.min(ROWS - 1) * COLS + c.min(COLS - 1)]; let n = |r: usize, c: usize| (g(r + 1, c) - g(r.saturating_sub(1), c)).cross(g(r, c + 1) - g(r, c.saturating_sub(1))).unit();
        for r in 0..ROWS - 1 { for c in 0..COLS - 1 { for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 0), (0, 1), (1, 1)] { let (p, m) = (g(r + a, c + b) - eye, n(r + a, c + b)); out.extend([p.x as f32, p.y as f32, p.z as f32, m.x as f32, m.y as f32, m.z as f32, (r + a) as f32 / (ROWS - 1) as f32, (c + b) as f32 / (COLS - 1) as f32]); } } }
    }
}
