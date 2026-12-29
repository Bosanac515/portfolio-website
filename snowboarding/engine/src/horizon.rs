//! What the land hides. Looks outward in every direction and remembers how high the ground reaches, so trees and tiles behind a ridge can be skipped.
use crate::math::*;
pub const RAYS: usize = 128; pub const RINGS: usize = 26; const FIRST: f64 = 7.0; const STEP: f64 = 1.27;
pub struct Horizon { up: Vec<[f32; RINGS]>, turn: usize, rings: usize, pub on: bool }
fn ring(r: f64) -> isize { ((r / FIRST).ln() / STEP.ln()).floor() as isize }
impl Horizon {
    pub fn new() -> Horizon { Horizon { up: vec![[-9.0; RINGS]; RAYS], turn: 0, rings: RINGS, on: true } }
    pub fn clear(&mut self) { self.up.iter_mut().for_each(|r| r.fill(-9.0)); }
    /// A third of the rays each frame, only those the camera can see
    pub fn look(&mut self, eye: V3, f: V3, wide: f64, far: f64, all: bool, h: impl Fn(f64, f64) -> f64) {
        self.rings = (ring(far).max(1) as usize + 1).min(RINGS); let mid = f.x.atan2(-f.z); let step = if all { 1 } else { 3 }; self.turn = (self.turn + 1) % 3;
        for i in ((if all { 0 } else { self.turn })..RAYS).step_by(step) { let a = (i as f64 + 0.5) / RAYS as f64 * TAU; let row = &mut self.up[i]; if wrap(a - mid).abs() > wide + 0.12 { row.fill(-9.0); continue; } let (s, c) = a.sin_cos(); let mut top = -9.0f64; let mut r = FIRST; for q in row.iter_mut().take(self.rings) { top = top.max((h(eye.x + s * r, eye.z - c * r) - eye.y) / r); *q = top as f32; r *= STEP; } }
    }
    /// Is everything up to `top`, at this place and this wide, below the land in front of it?
    pub fn hides(&self, eye: V3, p: V3, top: f64, wide: f64) -> bool {
        if !self.on { return false; } let (dx, dz) = (p.x - eye.x, p.z - eye.z); let d = dx.hypot(dz); let near = d - wide; if near < FIRST * 2.5 { return false; } let k = ring(near * 0.92); if k < 1 { return false; } let k = (k as usize).min(self.rings - 1); let t = top - eye.y; let up = (t / if t > 0.0 { near } else { d + wide } + 0.012) as f32;
        let a = dx.atan2(-dz).rem_euclid(TAU) / TAU * RAYS as f64; let half = (wide / near).atan() / TAU * RAYS as f64 + 0.8; let (i0, i1) = ((a - half).floor() as isize, (a + half).floor() as isize); if i1 - i0 > 40 { return false; } (i0..=i1).all(|i| self.up[i.rem_euclid(RAYS as isize) as usize][k] > up)
    }
}
