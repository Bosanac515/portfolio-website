//! Vectors, turns (quaternions) and small helpers. Everything is f64 so a run of any length stays smooth; it only becomes f32 on its way to the screen.
use std::ops::{Add, Mul, Neg, Sub};

pub const PI: f64 = std::f64::consts::PI;
pub const TAU: f64 = 2.0 * PI;
pub const RAD: f64 = PI / 180.0;

pub fn mix(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
pub fn ease(a: f64, b: f64, v: f64) -> f64 { let t = ((v - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn wrap(a: f64) -> f64 { a.sin().atan2(a.cos()) }
/// How much of the way to go this moment, so that it feels the same at any frame rate
pub fn k(rate: f64, dt: f64) -> f64 { 1.0 - (-dt * rate).exp() }
pub fn toward(a: f64, b: f64, rate: f64, dt: f64) -> f64 { a + (b - a) * k(rate, dt) }
pub fn sign(v: f64) -> f64 { if v < 0.0 { -1.0 } else if v > 0.0 { 1.0 } else { 0.0 } }

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V3 { pub x: f64, pub y: f64, pub z: f64 }
pub const fn v(x: f64, y: f64, z: f64) -> V3 { V3 { x, y, z } }
pub const UP: V3 = v(0.0, 1.0, 0.0);
impl Add for V3 { type Output = V3; fn add(self, b: V3) -> V3 { v(self.x + b.x, self.y + b.y, self.z + b.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, b: V3) -> V3 { v(self.x - b.x, self.y - b.y, self.z - b.z) } }
impl Mul<f64> for V3 { type Output = V3; fn mul(self, k: f64) -> V3 { v(self.x * k, self.y * k, self.z * k) } }
impl Neg for V3 { type Output = V3; fn neg(self) -> V3 { v(-self.x, -self.y, -self.z) } }
impl V3 {
    pub fn dot(self, b: V3) -> f64 { self.x * b.x + self.y * b.y + self.z * b.z }
    pub fn cross(self, b: V3) -> V3 { v(self.y * b.z - self.z * b.y, self.z * b.x - self.x * b.z, self.x * b.y - self.y * b.x) }
    pub fn len(self) -> f64 { self.dot(self).sqrt() }
    pub fn unit(self) -> V3 { let l = self.len(); if l > 0.0 { self * (1.0 / l) } else { self } }
    pub fn lerp(self, b: V3, t: f64) -> V3 { self + (b - self) * t }
    pub fn flat(self) -> V3 { v(self.x, 0.0, self.z) }
}

#[derive(Clone, Copy, Debug)]
pub struct Q { pub v: V3, pub w: f64 }
impl Default for Q { fn default() -> Q { Q { v: V3::default(), w: 1.0 } } }
/// A turn of `a` radians around an axis
pub fn qa(axis: V3, a: f64) -> Q { let (s, c) = (a / 2.0).sin_cos(); Q { v: axis * s, w: c } }
impl Mul for Q { type Output = Q; fn mul(self, b: Q) -> Q { Q { v: b.v * self.w + self.v * b.w + self.v.cross(b.v), w: self.w * b.w - self.v.dot(b.v) } } }
impl Q {
    pub fn rot(self, p: V3) -> V3 { let t = self.v.cross(p) * 2.0; p + t * self.w + self.v.cross(t) }
    pub fn unit(self) -> Q { let l = (self.v.dot(self.v) + self.w * self.w).sqrt().max(1e-12); Q { v: self.v * (1.0 / l), w: self.w / l } }
    pub fn toward(self, b: Q, t: f64) -> Q { let k = if self.v.dot(b.v) + self.w * b.w < 0.0 { -1.0 } else { 1.0 }; Q { v: self.v + (b.v * k - self.v) * t, w: self.w + (b.w * k - self.w) * t }.unit() }
    /// The turn that carries the axes onto three perpendicular directions
    pub fn basis(x: V3, y: V3, z: V3) -> Q {
        let t = x.x + y.y + z.z;
        if t > 0.0 { let s = (t + 1.0).sqrt() * 2.0; return Q { v: v((y.z - z.y) / s, (z.x - x.z) / s, (x.y - y.x) / s), w: s / 4.0 }; }
        if x.x > y.y && x.x > z.z { let s = (1.0 + x.x - y.y - z.z).sqrt() * 2.0; return Q { v: v(s / 4.0, (y.x + x.y) / s, (z.x + x.z) / s), w: (y.z - z.y) / s }; }
        if y.y > z.z { let s = (1.0 + y.y - x.x - z.z).sqrt() * 2.0; return Q { v: v((y.x + x.y) / s, s / 4.0, (z.y + y.z) / s), w: (z.x - x.z) / s }; }
        let s = (1.0 + z.z - x.x - y.y).sqrt() * 2.0; Q { v: v((z.x + x.z) / s, (z.y + y.z) / s, s / 4.0), w: (x.y - y.x) / s }
    }
    /// The shortest turn from one direction to another
    pub fn swing(a: V3, b: V3) -> Q { let (a, b) = (a.unit(), b.unit()); Q { v: a.cross(b), w: 1.0 + a.dot(b) }.unit() }
}

/// Small, repeatable random numbers
#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn f(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x6D2B79F5); let mut t = self.0; t = (t ^ (t >> 15)).wrapping_mul(1 | t); t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t; ((t ^ (t >> 14)) as f64) / 4294967296.0 }
    pub fn range(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    pub fn pick(&mut self, n: usize) -> usize { ((self.f() * n as f64) as usize).min(n - 1) }
    pub fn side(&mut self) -> f64 { if self.f() < 0.5 { -1.0 } else { 1.0 } }
}
