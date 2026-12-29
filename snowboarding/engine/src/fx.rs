//! Snow in the air: spray off the board, sparks off rails, the avalanche, and the line the board leaves behind.
use crate::math::*;
use crate::rider::*;
use crate::view::Seen;
use crate::world::World;

pub const DUST: usize = 1900; pub const TRAIL: usize = 420;
#[derive(Clone, Copy, Default)]
struct Bit { p: V3, v: V3, life: f32, fade: f32, kind: u8, size: f32 }
pub mod kind { pub const SNOW: u8 = 0; pub const SPARK: u8 = 1; pub const GLOW: u8 = 2; pub const CLOUD: u8 = 3; pub const SMOKE: u8 = 4; }
pub struct Fx { bits: Vec<Bit>, next: usize, pub rng: Rng, trail: Vec<(V3, V3, f32)>, marks: usize, last: Option<V3>, owed: f64, cloud: f64 }

impl Fx {
    pub fn new() -> Fx { Fx { bits: vec![Bit::default(); DUST], next: 0, rng: Rng(99), trail: vec![(V3::default(), V3::default(), 0.0); TRAIL], marks: 0, last: None, owed: 0.0, cloud: 0.0 } }
    pub fn clear(&mut self) { self.bits.iter_mut().for_each(|b| b.life = 0.0); self.marks = 0; self.last = None; }
    pub fn puff(&mut self, p: V3, v0: V3, n: usize, wild: f64, kind: u8, size: f64) {
        for _ in 0..n { let r = &mut self.rng; let p = p + v((r.f() - 0.5) * 0.7, 0.06, (r.f() - 0.5) * 0.7); let vel = v0 + v((r.f() - 0.5) * wild, r.f() * wild * 0.8, (r.f() - 0.5) * wild); self.bits[self.next] = Bit { p, v: vel, life: 1.0, fade: (0.8 + r.f()) as f32, kind, size: (size * (0.6 + 0.8 * r.f())) as f32 }; self.next = (self.next + 1) % DUST; }
    }
    pub fn event(&mut self, e: &Event, r: &Rider, s: &Seen) {
        let (p, vel) = (s.s.p, s.s.v);
        match e.kind { ev::LAND if e.a > 1.5 => self.puff(p, vel * 0.35, 18 + (e.a.min(14.0) * 5.0) as usize, 3.8, kind::SNOW, 1.2), ev::CRASH => self.puff(p, vel * 0.4, 130, 6.5, kind::SNOW, 1.4), ev::BOLT => self.puff(e.p, vel * 0.8, 26, 7.0, kind::GLOW, 1.0), ev::STICKER => self.puff(e.p, vel * 0.8, 60, 8.0, kind::GLOW, 1.2), ev::PAD => self.puff(p, vel * 0.5, 34, 5.0, kind::GLOW, 1.0), ev::RAIL => self.puff(p, vel * 0.5, 16, 3.0, if e.a > 0.0 { kind::SNOW } else { kind::SPARK }, 0.8), ev::SNOWMAN => { self.puff(e.p + UP * 0.5, vel * 0.55, 70, 7.0, kind::SNOW, 1.7); self.puff(e.p + UP * 1.4, vel * 0.6, 50, 8.0, kind::SNOW, 1.3); } ev::DROP => self.puff(p, vel * 0.45 + UP * 2.0, 150, 7.5, kind::SNOW, 2.2), ev::AIRBAG => self.puff(p, vel * 0.5 + UP * 3.0, 160, 9.0, kind::CLOUD, 1.6), ev::CLOSE => self.puff(e.p + UP * 1.2, vel * 0.2, 10, 3.0, kind::SNOW, 1.1), _ => {} }
        let _ = r;
    }
    pub fn riding(&mut self, w: &World, r: &Rider, s: &Seen, dt: f64) {
        let (p, vel) = (s.s.p, s.s.v); let sp = vel.len(); let t = vel.flat().unit(); let side = if s.s.edge < 0.0 { -1.0 } else { 1.0 };
        if r.state == State::Ride && w.mode == crate::world::Mode::Peak {                       // deep snow: a wave off the edge, and a plume that hangs behind
            let deep = (r.sink * 2.4).min(1.0); self.owed += (0.8 + r.slide * 3.4) * sp * (4.0 + 9.0 * deep) * dt; let n = (self.owed as usize).min(40); self.owed -= n as f64; let out = v(t.z * side, 0.0, -t.x * side); let back = p - t * 0.35 + UP * 0.05;
            self.puff(back + out * 0.2, vel * 0.42 + out * (sp * 0.30 * r.slide) + UP * (0.8 + r.slide * 3.6 + deep * 0.8), n, 1.6 + 1.6 * r.slide, kind::SNOW, 1.0 + deep * 1.1 + r.slide * 0.9);
        } else if r.state == State::Ride { self.owed += r.slide * sp * 17.0 * dt + sp * 0.35 * dt; let n = self.owed as usize; self.owed -= n as f64; let out = v(t.z * side, 0.0, -t.x * side); let back = p - t * 0.5; self.puff(back, vel * 0.32 + out * (sp * 0.20 * r.slide) + UP * (0.9 + r.slide * 2.4), n, 1.5, kind::SNOW, 0.75 + r.slide * 0.75); }
        if w.mode == crate::world::Mode::Peak { self.last = None; } let chance = |fx: &mut Fx, k: f64| fx.rng.f() < dt * k;
        if r.boost > 0.0 && r.state != State::Air && chance(self, 60.0) { self.puff(p, vel * 0.5, 2, 1.6, kind::GLOW, 0.9); } if r.state == State::Grind && r.rail.is_some_and(|k| k.kind != crate::world::Kind::Log) && chance(self, 80.0) { self.puff(p, vel * 0.6, 2, 2.6, kind::SPARK, 0.8); } if r.state == State::Down && chance(self, 40.0) { self.puff(p, vel * 0.3, 4, 3.0, kind::SNOW, 1.3); }
        if w.mode != crate::world::Mode::Peak && self.last.is_none_or(|l| (p - l).len() > 0.42) { self.last = Some(p); let half = 0.115 + r.slide * 0.24; let mk = |x: f64, z: f64| v(x, w.height(x, z) + 0.025, z); self.trail[self.marks % TRAIL] = (mk(p.x - t.z * half, p.z + t.x * half), mk(p.x + t.z * half, p.z - t.x * half), if r.state == State::Ride { 0.40 } else { 0.0 }); self.marks += 1; }
    }
    /// The avalanche: `gap` metres behind. Its front throws snow past the rider on both sides
    pub fn slide(&mut self, w: &World, s: &Seen, gap: f64, front: f64, dt: f64) {
        let near = 1.0 - ease(6.0, 62.0, gap); if near <= 0.0 { return; } self.cloud += dt * mix(24.0, if gap < 2.0 { 420.0 } else { 260.0 }, near); let n = self.cloud as usize; self.cloud -= n as f64;
        for _ in 0..n.min(14) { let d = self.rng.side() * self.rng.range(1.5, 17.0); let ahead = self.rng.range(-9.0, 5.0 + 7.0 * near); let at = front + ahead; let mut p = if w.mode == crate::world::Mode::Peak { let x = s.s.p.x + d; v(x, w.height(x, -at) + 0.4, -at) } else { w.spot(at, d, 0.4) }; p.y += self.rng.f() * 2.0 * near; let vel = s.s.v * self.rng.range(0.75, 1.15) + UP * self.rng.range(1.0, 5.0 * near + 1.5); self.puff(p, vel, 1, 4.0, kind::CLOUD, 3.0 + 5.0 * near); }
    }
    pub fn age(&mut self, dt: f64) { let drag = (-dt * 1.4).exp(); for b in self.bits.iter_mut() { if b.life <= 0.0 { continue; } b.life -= dt as f32 * b.fade * match b.kind { kind::CLOUD => 0.55, kind::SMOKE => 0.10, _ => 1.0 }; if b.kind == kind::SMOKE { let w = (b.p.y * 0.9 + b.fade as f64 * 5.0).sin(); b.v = b.v + v(3.4 + w * 1.3, 2.4, 0.9 - w) * dt; } else { b.v.y -= if b.kind == kind::CLOUD { 2.2 } else { 6.5 } * dt; } b.v = b.v * drag; b.p = b.p + b.v * dt; } }
    /// x, y, z from the eye, then kind * 2 + life, then size
    pub fn write(&self, eye: V3, out: &mut Vec<f32>) { out.clear(); for b in self.bits.iter() { if b.life > 0.0 { let p = b.p - eye; out.extend([p.x as f32, p.y as f32, p.z as f32, b.kind as f32 * 2.0 + b.life.min(1.0), b.size]); } } }
    pub fn write_trail(&self, eye: V3, out: &mut Vec<f32>) { out.clear(); let n = self.marks.min(TRAIL); for i in self.marks - n..self.marks { let (a, b, k) = self.trail[i % TRAIL]; let old = ((i + n - self.marks) as f32 / 60.0).min(1.0); for q in [a, b] { let q = q - eye; out.extend([q.x as f32, q.y as f32, q.z as f32, k * old]); } } }
}
