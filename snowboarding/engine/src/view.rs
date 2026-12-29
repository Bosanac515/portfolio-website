//! What the player sees: the rider between two physics steps, how the body bends, and a camera on springs.
use crate::math::*;
use crate::rider::*;
use crate::world::*;

/// A critically damped spring: glides to the target, never jumps, never overshoots
#[derive(Clone, Copy, Default)]
pub struct Glide { pub at: f64, pub v: f64 }
impl Glide {
    pub fn new(at: f64) -> Glide { Glide { at, v: 0.0 } }
    pub fn to(&mut self, to: f64, time: f64, dt: f64) -> f64 { let w = 2.0 / time; let x = w * dt; let e = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x); let d = self.at - to; let t = (self.v + w * d) * dt; self.v = (self.v - w * t) * e; self.at = to + (d + t) * e; self.at }
}

#[derive(Clone, Copy, Default)]
pub struct Snap { pub p: V3, pub q: Q, pub n: V3, pub v: V3, pub edge: f64, pub crouch: f64, pub grab: f64 }
pub fn snap(r: &Rider) -> Snap { Snap { p: r.p, q: r.q, n: r.n, v: r.v, edge: r.edge, crouch: r.crouch, grab: r.grab } }
#[derive(Clone, Copy, Default)]
pub struct Seen { pub s: Snap, pub air: f64, pub rail: f64, pub down: f64, pub look: f64, pub twist: f64, pub legs: f64, pub gap: f64, sink: f64, pub reach: u8 }
impl Seen {
    pub fn new(r: &Rider) -> Seen { Seen { s: snap(r), look: 1.0, sink: r.v.y, ..Default::default() } }
    /// `a`: how far we are between the step before (`old`) and the newest one (`r`)
    pub fn see(&mut self, w: &World, old: &Snap, r: &Rider, a: f64, dt: f64) {
        self.s = Snap { p: old.p.lerp(r.p, a), q: old.q.toward(r.q, a), n: old.n.lerp(r.n, a).unit(), v: old.v.lerp(r.v, a), edge: mix(old.edge, r.edge, a), crouch: mix(old.crouch, r.crouch, a), grab: mix(old.grab, r.grab, a) };
        self.gap = self.s.p.y - w.height(self.s.p.x, self.s.p.z); let flying = r.state == State::Air && (self.gap > 0.4 || r.air > 0.25); if r.grab_name > 0 { self.reach = r.grab_name; } let on = |b: bool| if b { 1.0 } else { 0.0 };
        self.air = toward(self.air, on(flying), 8.0, dt); self.rail = toward(self.rail, on(r.state == State::Grind), 9.0, dt); self.down = toward(self.down, on(r.state == State::Down), 9.0, dt); self.look = toward(self.look, r.sw, 6.0, dt); self.twist = toward(self.twist, match r.state { State::Air => (r.w[0] / 7.0).clamp(-1.0, 1.0), State::Grind => r.turn * 0.5, _ => r.edge * 0.5 }, 7.0, dt);
        let jolt = self.s.v.y - self.sink; self.sink = toward(self.sink, self.s.v.y, 5.0, dt); self.legs = ((self.legs - jolt * dt * 1.3) * (-dt * 6.0).exp()).clamp(-0.30, 0.16);               // knees soak up bumps and landings
    }
}

pub struct Cam { pub eye: V3, pub f: V3, pub r: V3, pub u: V3, pub t: f64, pub aspect: f64, pub sx: f64, pub sy: f64, pub vp: [f64; 16] }
/// Everything is drawn relative to the eye, so far-away places never lose precision
pub fn camera(eye: V3, target: V3, fov: f64, aspect: f64, near: f64, far: f64, sx: f64, sy: f64, roll: f64) -> Cam {
    let f = (target - eye).unit(); let mut r = f.cross(UP).unit(); let mut u = r.cross(f); if roll != 0.0 { let (s, c) = roll.sin_cos(); let (a, b) = (r * c + u * s, u * c - r * s); r = a; u = b; }
    let t = (fov * RAD / 2.0).tan(); let (a, b) = (1.0 / (t * aspect), 1.0 / t); let (za, zb) = ((far + near) / (near - far), 2.0 * far * near / (near - far)); let (rr, uu, bb) = ([r.x, r.y, r.z, 0.0], [u.x, u.y, u.z, 0.0], [-f.x, -f.y, -f.z, 0.0]); let mut vp = [0.0; 16];
    for c in 0..4 { vp[c * 4] = rr[c] * a - sx * bb[c]; vp[c * 4 + 1] = uu[c] * b - sy * bb[c]; vp[c * 4 + 2] = bb[c] * za + if c == 3 { zb } else { 0.0 }; vp[c * 4 + 3] = -bb[c]; } Cam { eye, f, r, u, t, aspect, sx, sy, vp }
}

pub struct Rig { yaw: Glide, tilt: Glide, y: Option<Glide>, back: Glide, up: Glide, fov: Glide, roll: Glide, lift: Glide, side: Glide, pub shake: f64, swoop: f64, rear: f64, pub look_back: bool }
/// What the camera is doing: showing the rider off, chasing, waiting at the helicopter's door, looking around for a photo, or looking back up at the line you rode
#[derive(Clone, Copy)]
pub enum Shot { Menu, Play, Over, Door(V3, f64), Photo(f64, f64, f64, f64), Back(V3, V3, f64) }
#[derive(Clone, Copy)]
pub struct Look { pub dt: f64, pub clock: f64, pub aspect: f64, pub shot: Shot, pub calm: bool, pub near: f64 }
impl Rig {
    pub fn new(r: &Rider) -> Rig { let g = Glide::new; Rig { yaw: g(0.0), tilt: g(-0.28), y: Some(g(r.p.y)), back: g(5.4), up: g(1.9), fov: g(58.0), roll: g(0.0), lift: g(0.0), side: g(0.0), shake: 0.0, swoop: 0.0, rear: 0.0, look_back: false } }
    pub fn jump_in(&mut self) { self.swoop = 1.0; }
    fn chase(&mut self, w: &World, s: &Seen, r: &Rider, l: Look, tall: bool) -> (V3, V3) {
        let dt = l.dt; let sp = s.s.v.len(); let flat = s.s.v.flat(); let side = flat.len(); let air = s.air; let h = flat * (1.0 / side.max(1e-6)); let p = s.s.p;
        if side > 2.0 { let to = s.s.v.x.atan2(-s.s.v.z); let at = self.yaw.at; self.yaw.to(at + wrap(to - at), mix(0.34, 0.6, air), dt); }
        let (a, b) = (p + h * 16.0, p - h * 7.0); let slope = (w.height(a.x, a.z) - w.height(b.x, b.z)).atan2(23.0);                                              // the lie of the land, not every bump
        let open = w.mode == Mode::Peak; self.tilt.to(slope.clamp(if open { -0.80 } else { -0.62 }, 0.1), if open { 0.5 } else { 0.7 }, dt); let y = self.y.get_or_insert(Glide::new(p.y)); y.to(p.y, mix(0.10, 0.16, air), dt); if (y.at - p.y).abs() > 4.0 { y.at = p.y + sign(y.at - p.y) * 4.0; } let y = y.at;
        self.back.to(if open { 0.9 } else { 0.0 } + if tall { 6.4 } else { 4.6 } + air * 1.0 + sp * 0.016 + if r.boost > 0.0 { 0.7 } else { 0.0 }, 0.55, dt); self.up.to(1.75 + air * 0.6 + if open { 0.45 } else { 0.0 }, 0.6, dt); self.fov.to(if tall { 70.0 } else { 60.0 } + if l.calm { 0.0 } else { (sp - 8.0).clamp(0.0, 34.0) * 0.36 + if r.boost > 0.0 { 7.0 } else { 0.0 } }, 0.45, dt); self.roll.to(if l.calm { 0.0 } else { -s.s.edge * 0.085 }, 0.26, dt); self.side.to(s.s.edge * (sp / 24.0).min(1.0) * 0.85, 0.5, dt); self.shake *= (-dt * 5.0).exp();
        let (sy, cy) = self.yaw.at.sin_cos(); let (st, ct) = self.tilt.at.sin_cos(); let f = v(sy * ct, st, -cy * ct); let right = v(cy, 0.0, sy); let base = v(p.x, y + 0.1, p.z); let mut eye = base - f * self.back.at + UP * self.up.at - right * (self.side.at * 0.35);
        let floor = w.height(eye.x, eye.z); self.lift.to((floor + 1.1 - eye.y).max(0.0), 0.22, dt); eye.y = (eye.y + self.lift.at).max(floor + 0.45); (eye, base + UP * 1.62 + f * 3.0 + right * self.side.at)
    }
    /// Two cameras: the one that shows the rider off in the menu, and the one that chases. Pressing play swoops from one to the other
    pub fn look(&mut self, w: &World, s: &Seen, r: &Rider, l: Look) -> Cam {
        let tall = l.aspect < 1.0; let still = if l.calm { 0.0 } else { l.clock }; let p = s.s.p; let fwd = s.s.v.flat(); let yaw = if fwd.len() > 1.0 { fwd.x.atan2(-fwd.z) } else { r.h }; let around = |a: f64, d: f64, up: f64| p + v(-(a - yaw).sin() * d, up, (a - yaw).cos() * d); let far = if w.mode == Mode::Peak { 7000.0 } else { 1600.0 }; let clear = |mut e: V3, by: f64| { e.y = e.y.max(w.height(e.x, e.z) + by); e };
        if let Shot::Photo(a, b, d, side) = l.shot { let (sb, cb) = b.sin_cos(); let aim = p + UP * 0.95; let e = clear(aim + v(a.sin() * cb * d, sb * d, a.cos() * cb * d), 0.35); return camera(e, aim, if tall { 54.0 } else { 46.0 }, l.aspect, 0.2, far, if tall { 0.0 } else { side }, if tall { side * 1.1 } else { 0.0 }, 0.0); }
        let play = matches!(l.shot, Shot::Play);
        let (eye, aim) = match l.shot {
            Shot::Over | Shot::Back(..) => { let a = -0.5 + (still * 0.18).sin() * 0.30; (around(a, 6.4, 2.0), p + UP * 1.2) }
            Shot::Door(h, _) => { let a = 2.55 + (still * 0.16).sin() * 0.42; let e = h + v(a.sin() * 11.5, 1.1 + (still * 0.23).sin() * 0.5, a.cos() * -11.5 * -1.0); (e, h.lerp(p, 0.35) - UP * 0.3) }
            _ => { let a = 0.62 + (still * 0.13).sin() * 0.20; (around(a, if tall { 5.4 } else { 4.1 }, 1.35 + (still * 0.21).sin() * 0.12), p + UP * if tall { 1.0 } else { 1.12 }) }
        };
        let eye = clear(eye, 0.75); let (mut ce, mut ca) = self.chase(w, s, r, l, tall); self.rear += (if self.look_back && matches!(l.shot, Shot::Play) { 1.0 } else { 0.0 } - self.rear).clamp(-l.dt * 5.0, l.dt * 5.0); if self.rear > 0.0 { let t = ease(0.0, 1.0, self.rear); let q = around(PI * t, 6.2, 2.1); let up = clear(q, 1.0); ce = ce.lerp(up, ease(0.0, 0.35, t)); ca = ca.lerp(p + UP * 1.7, ease(0.0, 0.6, t)); } let to = if play { 1.0 } else { 0.0 }; self.swoop += (to - self.swoop).clamp(-l.dt / 1.4, l.dt / 0.95); let k = self.swoop * self.swoop * (3.0 - 2.0 * self.swoop);
        let j = if l.calm { 0.0 } else { self.shake + l.near * 0.07 + if r.burning { 0.008 } else { 0.0 } } * k; let jit = v((l.clock * 37.0).sin() * j, (l.clock * 31.0).cos() * j, 0.0); let rest = match l.shot { Shot::Menu => 1.0 - k, Shot::Door(_, side) => side * (1.0 - k), _ => 0.0 };
        let (mut e, mut a, mut fov) = (ce.lerp(eye, 1.0 - k) + jit, ca.lerp(aim, 1.0 - k) + jit * 0.5, mix(if tall { 62.0 } else { 52.0 }, self.fov.at, k));
        if let Shot::Back(be, ba, t) = l.shot { if t > 0.0 { let q = (e - a).unit(); let _ = q; e = clear(e.lerp(be, t), 2.0); a = a.lerp(ba, ease(0.0, 0.7, t)); fov = mix(fov, if tall { 64.0 } else { 46.0 }, t); } }
        let near = if w.mode == Mode::Peak { 0.35 } else { 0.25 }; camera(e, a, fov, l.aspect, near, far, if tall { 0.0 } else { 0.42 * rest }, if tall { 0.52 * rest } else { 0.0 }, self.roll.at * k)
    }
}

// ---------------------------------------------------------------- the body: joints from a few simple rules, elbows and knees solved. Centimetres, board at the origin
const PEL: V3 = v(-9.0, 0.0, 88.0); const WAIST: V3 = v(-7.0, 0.0, 102.0); const NECK: V3 = v(2.0, 0.0, 146.0);
const fn side(p: V3, s: f64) -> V3 { v(p.x, p.y * s, p.z) }
const SH: V3 = v(0.0, 18.0, 139.0); const EL: V3 = v(4.0, 40.0, 121.0); const HA: V3 = v(14.0, 58.0, 106.0); const HP: V3 = v(-8.0, 10.0, 86.0); const KN: V3 = v(12.0, 28.0, 52.0); const AN: V3 = v(-3.5, 27.5, 13.0);
const X: V3 = v(1.0, 0.0, 0.0); const Y: V3 = v(0.0, 1.0, 0.0); const Z: V3 = v(0.0, 0.0, 1.0);
fn bend(a: V3, t: V3, l1: f64, l2: f64, pole: V3) -> (V3, V3) { let d = t - a; let l = d.len().clamp((l1 - l2).abs() + 1.0, l1 + l2 - 0.3); let d = d.unit(); let k = (l1 * l1 - l2 * l2 + l * l) / (2.0 * l); let p = (pole - d * pole.dot(d)).unit(); (a + d * k + p * (l1 * l1 - k * k).max(0.0).sqrt(), a + d * l) }
pub fn pose(s: &Seen, t: f64, out: &mut [f32]) {                // air, rail and down go smoothly from 0 to 1, so no pose ever snaps into another
    let (c, g, look) = (s.s.crouch, s.s.grab, s.look); let e = s.s.edge * look; let wob = (t * 2.1).sin() * 0.02; let mut set = |i: usize, q: Q, from: V3, to: V3| { let o = to - q.rot(from); for (k, x) in [q.v.x, q.v.y, q.v.z, q.w, o.x, o.y, o.z, 0.0].iter().enumerate() { out[i * 8 + k] = *x as f32; } };
    let p = v(-9.0 - c * 11.0 - g * 4.0 + e * 5.0, look * c * 5.0, (88.0 - c * 33.0 - g * 6.0 + s.legs * 100.0).clamp(40.0, 92.0)); let rp = qa(Z, look * 0.24) * qa(Y, 0.10 + c * 0.50 + g * 0.25 - s.legs * 0.5); let wa = p + rp.rot(WAIST - PEL);
    let reach = match s.reach { 1 => Some((-1.0, v(16.0, -7.0, 5.0))), 2 => Some((1.0, v(-15.0, 7.0, 5.0))), 3 => Some((1.0, v(4.0, 66.0, 8.0))), 4 => Some((-1.0, v(4.0, -66.0, 8.0))), _ => None }; let tail = reach.map_or(0.0, |r| r.0);
    let rc = rp * qa(Z, look * 0.30 - s.twist * 0.55) * (qa(X, -tail * g * 0.42 + wob + s.s.edge * 0.10) * qa(Y, 0.06 + c * 0.40 + g * 0.35)); let body = |j: V3| wa + rc.rot(j - WAIST);
    set(0, rp, PEL, p); set(1, rc, WAIST, wa); set(2, qa(Z, look * 1.12 - s.twist * 0.5) * qa(Y, 0.12 + c * 0.10), NECK, body(NECK));
    let (th, sh, ua, fa) = ((HP - KN).len(), (KN - AN).len(), (SH - EL).len(), (EL - HA).len());
    for (left, sd) in [(true, 1.0), (false, -1.0)] {
        let j = |q: V3| side(q, sd); let hip = p + rp.rot(j(HP) - PEL); let foot = j(AN); let (knee, _) = bend(hip, foot, th, sh, v(1.0, sd * 0.42, 0.15)); set(if left { 7 } else { 9 }, Q::swing(j(KN) - j(HP), knee - hip), j(HP), hip); set(if left { 8 } else { 10 }, Q::swing(foot - j(KN), foot - knee), foot, foot); set(if left { 11 } else { 12 }, Q::default(), foot, foot);
        let shoulder = body(j(SH)); let up = s.air.max(s.rail); let lift = mix(4.0 + s.s.edge.abs() * 11.0, 20.0, up) - s.legs * 45.0; let mut hand = body(j(HA)) + v(0.0, sd * 7.0 * up, lift - c * 4.0 + (t * 1.7 + sd).sin() * 1.5 + s.rail * (t * 5.0 + sd).sin() * 4.0) + v((t * 9.0 + sd).sin() * 14.0, 0.0, (t * 8.0 - sd).cos() * 16.0) * s.down;
        match reach { Some((k, to)) if k == sd => hand = hand.lerp(to, g), _ => hand = hand + v(-6.0, sd * 10.0, 22.0) * g }
        let (elbow, end) = bend(shoulder, hand, ua, fa, v(-0.55, sd * 0.5, -0.45)); set(if left { 3 } else { 5 }, Q::swing(j(EL) - j(SH), elbow - shoulder), j(SH), shoulder); set(if left { 4 } else { 6 }, Q::swing(j(HA) - j(EL), end - elbow), j(EL), elbow);
    }
}
