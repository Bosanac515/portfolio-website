//! The rider: carving, jumping, spinning, grinding, falling, and what it is all worth. Runs 120 times a second whatever the screen does.
use crate::math::*;
use crate::world::*;

pub const G: f64 = 9.8;
const AIR: f64 = 12.6;                                           // a bit heavier in the air: jumps feel snappy instead of floaty

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum State { Ride, Grind, Air, Down, Done, Perch }
#[derive(Clone, Copy, Default)]
pub struct Keys { pub x: f64, pub y: f64, pub jump: bool, pub grab: bool }
/// Things the screen and the speakers want to know about. Numbers, so they can cross over to the page cheaply
#[derive(Clone, Copy, Debug)]
pub struct Event { pub kind: u8, pub a: f64, pub b: f64, pub c: f64, pub p: V3 }
pub mod ev { pub const TRICK: u8 = 1; pub const LAND: u8 = 2; pub const CRASH: u8 = 3; pub const AIR: u8 = 4; pub const RAIL: u8 = 5; pub const BOLT: u8 = 6; pub const STICKER: u8 = 7; pub const PAD: u8 = 8; pub const CLOSE: u8 = 9; pub const SNOWMAN: u8 = 10; pub const DONE: u8 = 11; pub const CAUGHT: u8 = 12; pub const TIME: u8 = 13; pub const POP: u8 = 14; pub const DROP: u8 = 15; pub const CRACK: u8 = 16; pub const SAFE: u8 = 17; pub const AIRBAG: u8 = 18; pub const JUMP: u8 = 19; pub const LOST: u8 = 20; }

/// One trick, small enough to send as a number: half turns, flips, which way, which grab, which grind
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Trick { pub half: u8, pub turns: u8, pub front: bool, pub back: bool, pub switch: bool, pub grab: u8, pub grind: u8, pub plain: bool }
impl Trick { pub fn code(&self) -> f64 { (self.half.min(15) as u32 | (self.turns.min(7) as u32) << 4 | (self.front as u32) << 7 | (self.back as u32) << 8 | (self.switch as u32) << 9 | (self.grab as u32) << 10 | (self.grind as u32) << 13 | (self.plain as u32) << 16) as f64 } fn empty(&self) -> bool { self.half == 0 && self.turns == 0 && self.grab == 0 && self.grind == 0 && !self.plain } }

pub struct Rider {
    pub p: V3, pub v: V3, pub h: f64, pub sw: f64, pub state: State, pub q: Q, pub n: V3, pub edge: f64, pub lean: f64, pub crouch: f64, pub charge: f64, pub slide: f64, pub w: [f64; 2], pub spin: f64, pub flip: f64, pub air: f64, pub grab: f64, pub grab_name: u8, pub grab_time: f64, pub down: f64, pub ghost: f64, pub boost: f64,
    pub rail: Option<Rail>, last_rail: u32, pub u: f64, off: V3, pub turn: f64, pub grind: f64, across: f64, press: f64, grind_name: u8, from: f64, held: Option<(Trick, f64)>, pub tip: V3, finish: bool,
    pub flow: f64, pub burning: bool, pub score: f64, pub combo: u32, pub chain: f64, last: Trick, pub best: f64, pub best_trick: f64, pub time: f64, pub got: [bool; 8], pub events: Vec<Event>, pub tricks: u32, pub falls: u32, pub top: f64, pub big_air: f64,
    pub sink: f64, pub packed: f64, pub steep: f64, from_y: f64, pub big_drop: f64, pub fresh: f64, pub fell_y: f64, pub first: bool, pub longest_grind: f64, pub clean: u32, pub grabs: u8, pub flee: bool,
}
pub fn heading(h: f64) -> V3 { v(h.sin(), 0.0, -h.cos()) }                      // 0 is straight downhill
fn near(a: V3, b: V3, t: V3, r: f64) -> bool { if (b.z - t.z).abs() > r + 1.0 { return false; } let _ = a; (b + UP * 0.9 - t).len() < r }

impl Rider {
    pub fn new(w: &World) -> Rider {
        let y = w.height(0.0, -2.0); let n = w.normal(0.0, -2.0); let f = (v(0.0, 0.0, -1.0) - n * -n.z).unit();
        Rider { p: v(0.0, y, -2.0), v: f * 9.0, h: 0.0, sw: 1.0, state: State::Ride, q: Q::basis(f.cross(n), f, n), n, edge: 0.0, lean: 0.0, crouch: 0.25, charge: 0.0, slide: 0.0, w: [0.0; 2], spin: 0.0, flip: 0.0, air: 0.0, grab: 0.0, grab_name: 0, grab_time: 0.0, down: 0.0, ghost: 0.0, boost: 0.0, rail: None, last_rail: 0, u: 0.0, off: V3::default(), turn: 0.0, grind: 0.0, across: 0.0, press: 0.0, grind_name: 0, from: 1.0, held: None, tip: V3::default(), finish: false, flow: 0.35, burning: false, score: 0.0, combo: 0, chain: 0.0, last: Trick::default(), best: 0.0, best_trick: 0.0, time: 0.0, got: [false; 8], events: vec![], tricks: 0, falls: 0, top: 0.0, big_air: 0.0, sink: 0.0, packed: 0.0, steep: 0.0, from_y: 0.0, big_drop: 0.0, fresh: 0.0, fell_y: 0.0, first: true, longest_grind: 0.0, clean: 0, grabs: 0, flee: false }
    }
    fn say(&mut self, kind: u8, a: f64, b: f64, c: f64) { let p = self.p; self.events.push(Event { kind, a, b, c, p }); }
    pub fn lift_off(&mut self) { self.from_y = self.p.y; self.state = State::Air; self.charge = 0.0; self.spin = 0.0; self.flip = 0.0; self.air = 0.0; self.w = [0.0; 2]; self.grab = 0.0; self.grab_name = 0; self.grab_time = 0.0; self.from = self.sw; self.burning = false; }
    pub fn big(&self) -> bool { self.v.y > 3.0 || self.flip != 0.0 }
    pub fn times(&self) -> f64 { (1.0 + 0.5 * self.combo.saturating_sub(1) as f64).min(5.0) }

    pub fn step(&mut self, w: &mut World, keys: Keys, dt: f64) {
        if self.state == State::Done { return; } if self.state == State::Perch { if keys.jump { self.lift_off(); self.v = v(0.0, 1.2, -3.2); self.say(ev::JUMP, 0.0, 0.0, 0.0); } return; } self.time += dt; self.boost = (self.boost - dt).max(0.0); self.ghost = (self.ghost - dt).max(0.0); let was = self.p; if self.combo > 0 && self.state == State::Ride { self.chain -= dt / 7.0; if self.chain <= 0.0 { self.combo = 0; } }
        match self.state { State::Ride if w.mode == Mode::Peak => self.surf(w, keys, dt), State::Ride => self.ride(w, keys, dt), State::Grind => self.slide_rail(keys, dt), State::Air => { if self.fly(w, keys, dt) { return; } } _ => self.tumble(w, dt) }
        self.top = self.top.max(self.v.len());
        if matches!(self.state, State::Ride | State::Air) { self.catch_rail(w); }
        for i in 0..w.bolts.len() { let b = w.bolts[i]; if !b.got && near(was, self.p, b.p, 2.6) { w.bolts[i].got = true; self.boost = self.boost.max(1.0); self.flow = (self.flow + 0.10).min(1.0); self.score += 50.0; self.events.push(Event { kind: ev::BOLT, a: 0.0, b: 0.0, c: 0.0, p: b.p }); } }
        for i in 0..w.stickers.len() { let t = w.stickers[i].1; if !self.got[i] && near(was, self.p, t, 4.0) { self.got[i] = true; self.score += 500.0; self.flow = 1.0; let n = self.got.iter().filter(|g| **g).count() as f64; self.events.push(Event { kind: ev::STICKER, a: i as f64, b: n, c: 0.0, p: t }); } }
        if matches!(self.state, State::Ride | State::Air) { self.bump(w); }
    }

    fn ride(&mut self, w: &World, keys: Keys, dt: f64) {
        let sp = self.v.len(); let n = w.normal(self.p.x, self.p.z); let s = -self.p.z; let row = w.row(s); let d = self.p.x - row.x; if keys.jump { self.charge = (self.charge + dt / 0.4).min(1.0); }
        self.burning = keys.grab && self.flow > 0.0 && keys.y > -0.5; if self.burning { self.flow = (self.flow - dt * 0.30).max(0.0); self.boost = self.boost.max(0.12); }                       // hold grab on the snow: spend what tricks earned
        self.lean += ((keys.x * (sp / 9.0).clamp(0.4, 1.0) - self.edge) * 150.0 - self.lean * 24.0) * dt; self.edge += self.lean * dt;                                  // the lean eases in and out like a real one
        self.h += self.edge * mix(2.5, 1.35, (sp / 34.0).clamp(0.0, 1.0)) * dt; if keys.x == 0.0 { self.h += wrap(-self.h) * 0.5 * dt * (8.0 / (sp + 1.0)).clamp(0.0, 1.0); }
        let hv = heading(self.h); let f = (hv - n * hv.dot(n)).unit(); let side = f.cross(n); let tuck = keys.y.max(0.0); let brake = (-keys.y).max(0.0); let off = (d.abs() - row.w).max(0.0); let end = if w.endless() { 0.0 } else { ease(END - 25.0, END + 15.0, s) };
        let quick = if w.mode == Mode::Endless { 24.0 + 7.0 * (s / 6000.0).min(1.0) } else { 24.0 };
        let (vf, vs) = (self.v.dot(f), self.v.dot(side)); let push = if end > 0.0 { 0.0 } else { (1.0 - vf / quick).max(0.0) * 9.0 * (1.0 - brake) + if self.boost > 0.0 { 15.0 * ((quick + 15.0 - vf) / 9.0).clamp(0.0, 1.0) } else { 0.0 } };
        self.v = self.v + (v(0.0, -G, 0.0) + f * (push - sign(vf) * (0.15 + mix(0.0050, 0.0034, tuck) * vf * vf + brake * 8.0 + off * 0.05 + end * 11.0))) * dt;
        let before = self.v.len(); self.v = self.v - side * (vs * k(mix(8.0, 3.0, brake), dt)); if brake == 0.0 { let l = self.v.len().max(1e-9); self.v = self.v * mix(1.0, before / l, 0.85); }                       // carving turns speed, it doesn't eat it
        self.slide = mix(self.slide, (vs.abs() / 7.0 + brake * 0.7 + self.edge.abs() * sp / 60.0).clamp(0.0, 1.0), k(8.0, dt));
        for r in w.rails.iter() { if s > r.s - 24.0 && s < r.s && r.a.z != 0.0 { let x = r.top(0.0).x - self.p.x; if x.abs() < 2.2 { let way = r.way(0.0); self.v.x += (x * 9.0 - (self.v.x - self.v.z * -(way.x / -way.z)) * 3.0) * dt * (1.0 - keys.x.abs()); } } }                        // lining up with a rail gets a little help
        self.p = self.p + self.v * dt; let y = w.height(self.p.x, self.p.z); let m = w.normal(self.p.x, self.p.z); let out = self.v.dot(m); let mut up = false;
        if !keys.jump && self.charge > 0.0 { let c = self.charge; self.v = self.v + (m + UP).unit() * (3.0 + 2.4 * c); self.p.y = self.p.y.max(y) + 0.02; up = true; self.say(ev::POP, c, 0.0, 0.0); }
        else if self.p.y <= y { self.p.y = y; if out < 0.0 { self.v = self.v - m * out; } }
        else if out > 1.2 { up = true; if self.charge > 0.0 { let c = self.charge; self.v = self.v + m * (1.4 + 2.0 * c); self.say(ev::POP, c, 0.0, 0.0); } }                       // held jump all the way off the lip: that counts as a pop
        else { self.p.y = y; }
        self.n = (self.n + (m - self.n) * k(13.0, dt)).unit(); let hv = heading(self.h); let fw = (hv - self.n * hv.dot(self.n)).unit(); let r = fw.cross(self.n); let roll = self.edge * 0.66 * (sp / 12.0).clamp(0.3, 1.0); let u = self.n * roll.cos() + r * roll.sin(); let nose = fw * self.sw;
        self.q = self.q.toward(Q::basis(nose.cross(u), nose, u), k(18.0, dt)); self.crouch += ((0.2 + self.charge * 0.55 + tuck * 0.45 + self.edge.abs() * 0.28 + brake * 0.2 + if self.boost > 0.0 { 0.15 } else { 0.0 }).clamp(0.0, 1.0) - self.crouch) * k(8.0, dt);
        for p in w.pads.iter() { if s > p.s && s < p.s + 6.0 && (d - p.d).abs() < 2.0 { if self.boost < 1.3 { let q = self.p; self.events.push(Event { kind: ev::PAD, a: 0.0, b: 0.0, c: 0.0, p: q }); } self.boost = 1.6; } }
        if up { self.lift_off(); self.last_rail = 0; self.say(ev::AIR, 0.0, 0.0, 0.0); } if !w.endless() { if s > END - 30.0 { self.finish = true; } if self.finish && self.v.len() < 0.8 { self.state = State::Done; self.say(ev::DONE, 0.0, 0.0, 0.0); } }
    }

    /// Riding deep snow. Gravity does the work: the steeper the faster, the deeper the slower, and turning costs speed
    fn surf(&mut self, w: &World, keys: Keys, dt: f64) {
        let pk = &w.peak; let sp = self.v.len(); let n = pk.normal(self.p.x, self.p.z, 0.8); if keys.jump { self.charge = (self.charge + dt / 0.4).min(1.0); } self.steep = n.y.clamp(-1.0, 1.0).acos(); self.burning = false;
        let deep = pk.depth(self.p.x, self.p.z) * (1.0 - 0.65 * self.packed); let float = (sp / 14.0).clamp(0.0, 1.0).powf(1.25); let want = deep * (0.94 - 0.52 * float) + self.edge.abs() * deep * 0.22; self.sink = toward(self.sink, want, 5.5, dt);                      // speed lifts the board out of the snow
        self.lean += ((keys.x * (sp / 7.0).clamp(0.45, 1.0) - self.edge) * 105.0 - self.lean * 20.0) * dt; self.edge += self.lean * dt; self.h += self.edge * mix(2.35, 1.12, (sp / 32.0).clamp(0.0, 1.0)) * dt; let fall = n.x.atan2(-n.z); let lazy = wrap(fall - self.h); if keys.x == 0.0 && self.steep > 0.12 { self.h += lazy * 0.28 * dt; }
        self.h = wrap(self.h); let hv = heading(self.h); let f = (hv - n * hv.dot(n)).unit(); let side = f.cross(n); let (tuck, brake) = (keys.y.max(0.0), (-keys.y).max(0.0)); let (vf, vs) = (self.v.dot(f), self.v.dot(side)); let home = (self.p.x - pk.home.x).hypot(self.p.z - pk.home.z); let end = if home < 24.0 { 1.0 } else { 0.0 };
        let skate = (1.0 - vf / 6.5).max(0.0) * (1.6 + 3.4 * tuck) * (1.0 - brake) * (1.0 - end); let slow = 0.10 + mix(0.0042, 0.0029, tuck) * vf * vf + self.sink * (0.9 + 0.058 * vf.abs()) + brake * 6.5 + end * 9.0; self.v = self.v + (v(0.0, -G, 0.0) + f * (skate - sign(vf) * slow)) * dt;
        let before = self.v.len(); self.v = self.v - side * (vs * k(mix(5.2, 2.0, brake), dt)); if brake == 0.0 { let l = self.v.len().max(1e-9); self.v = self.v * mix(1.0, before / l, 0.62); }
        self.slide = mix(self.slide, (vs.abs() / 5.0 + brake * 0.7 + self.edge.abs() * sp / 34.0).clamp(0.0, 1.0), k(8.0, dt)); if self.packed < 0.25 && self.sink > 0.05 { self.fresh += sp * dt; self.score += sp * dt * (0.45 + self.slide * 1.3); }                       // untouched snow is what it's all about
        let old = self.p; self.p = self.p + self.v * dt; let y = pk.height(self.p.x, self.p.z); let m = pk.normal(self.p.x, self.p.z, 0.8); let out = self.v.dot(m); let mut up = false; let _ = old;
        if !keys.jump && self.charge > 0.0 { let c = self.charge; self.v = self.v + (m + UP).unit() * (2.8 + 2.6 * c); self.p.y = self.p.y.max(y) + 0.02; up = true; self.say(ev::POP, c, 0.0, 0.0); } else if self.p.y <= y { self.p.y = y; if out < 0.0 { self.v = self.v - m * out; } } else if out > 2.1 { up = true; if self.charge > 0.0 { let c = self.charge; self.v = self.v + m * (1.4 + 2.0 * c); self.say(ev::POP, c, 0.0, 0.0); } } else { self.p.y = y; if out > 0.0 { self.v = self.v - m * out * k(9.0, dt); } }
        self.n = (self.n + (m - self.n) * k(9.0, dt)).unit(); let hv = heading(self.h); let fw = (hv - self.n * hv.dot(self.n)).unit(); let r = fw.cross(self.n); let roll = self.edge * 0.74 * (sp / 11.0).clamp(0.3, 1.0); let u = self.n * roll.cos() + r * roll.sin(); let nose = (fw * self.sw + self.n * 0.10 * (1.0 - float * 0.6)).unit(); let u = (u - nose * u.dot(nose)).unit();
        self.q = self.q.toward(Q::basis(nose.cross(u), nose, u), k(14.0, dt)); self.crouch += ((0.28 + self.charge * 0.5 + tuck * 0.4 + self.edge.abs() * 0.34 + brake * 0.2).clamp(0.0, 1.0) - self.crouch) * k(7.0, dt);
        if up { self.lift_off(); self.last_rail = 0; self.say(ev::AIR, 0.0, 0.0, 0.0); } let s = -self.p.z; if (end > 0.0 || s > crate::peak::FOOT - 40.0) && self.v.len() < 1.0 || s > crate::peak::FOOT + 160.0 { self.state = State::Done; self.say(ev::DONE, home, 0.0, 0.0); }
    }

    fn slide_rail(&mut self, keys: Keys, dt: f64) {
        let Some(rail) = self.rail else { self.state = State::Air; return }; let way = rail.way(self.u); let sp = (self.v.dot(way) + (-G * way.y - 0.5 + if self.boost > 0.0 { 8.0 } else { 0.0 }) * dt).clamp(5.0, 40.0); self.u += sp * dt * way.x.hypot(way.z) / rail.l; self.off = self.off * (-dt * 14.0).exp(); self.p = rail.top(self.u) + self.off; self.v = way * sp;
        self.turn += (keys.x * 1.5 - self.turn) * k(8.0, dt); self.press += (keys.y * 0.2 - self.press) * k(8.0, dt); self.grind += dt; self.longest_grind = self.longest_grind.max(self.grind); if self.turn.abs() > 0.8 { self.across += dt; } if keys.jump { self.charge = (self.charge + dt / 0.3).min(1.0); } self.edge *= (-dt * 6.0).exp(); self.lean = 0.0; self.slide = 0.0;
        let level = way.flat().unit(); let right = v(-level.z, 0.0, level.x); let u = right.cross(way).unit(); let nose0 = way * self.turn.cos() + right * self.turn.sin(); let nose = qa(right, -self.press * self.turn.cos()).rot(nose0 * self.sw); let up = (u - nose * u.dot(nose)).unit();
        self.q = self.q.toward(Q::basis(nose.cross(up), nose, up), k(16.0, dt)); self.n = u; self.crouch += (0.45 + self.charge * 0.4 - self.crouch) * k(8.0, dt); let pop = !keys.jump && self.charge > 0.0;
        if self.u >= 1.0 || pop { self.grind_name = if self.across > self.grind * 0.4 { 2 } else if self.press.abs() > 0.1 { if self.press > 0.0 { 3 } else { 4 } } else { 1 }; let c = self.charge; self.lift_off(); self.v.y += if pop { 3.4 + 2.0 * c } else { 1.2 }; self.last_rail = rail.id; self.rail = None; if pop { self.say(ev::POP, c, 0.0, 0.0); } }
    }

    fn fly(&mut self, w: &World, keys: Keys, dt: f64) -> bool {
        self.air += dt; let live = ease(0.10, 0.30, self.air); let (kx, ky) = (keys.x * live, keys.y * live); self.v.y -= AIR * dt;
        if w.mode != Mode::Peak { let s = -self.p.z; let a = 34.0; let d = self.p.x - w.course(s); let go = (w.course(s + a) + d.clamp(-9.0, 9.0) - self.p.x).atan2(a); let now = self.v.x.atan2(-self.v.z); let (q, c) = wrap(go - now).clamp(-0.4 * dt, 0.4 * dt).sin_cos(); self.v = v(self.v.x * c - self.v.z * q, self.v.y, self.v.z * c + self.v.x * q); }      // big jumps bend with the trail
        self.p = self.p + self.v * dt; let y = w.height(self.p.x, self.p.z); let t = self.v.flat().unit(); let right = v(-t.z, 0.0, t.x); let gap = self.p.y - y;
        self.w[0] += (kx * 8.8 - self.w[0]) * k(if kx != 0.0 { 7.0 } else { 3.6 }, dt); self.w[1] += (ky * 7.1 - self.w[1]) * k(if ky != 0.0 { 7.0 } else { 4.4 }, dt);
        self.q = (qa(right, -self.w[1] * dt) * self.q * qa(v(0.0, 0.0, 1.0), -self.w[0] * dt)).unit(); self.spin += self.w[0] * dt; self.flip += self.w[1] * dt;
        if keys.grab && self.air > 0.12 { if self.grab_name == 0 { self.grab_name = if keys.y < -0.4 { 2 } else if keys.x < -0.4 { 3 } else if keys.x > 0.4 { 4 } else { 1 }; } self.grab = (self.grab + dt / 0.2).min(1.0); if self.grab == 1.0 { self.grab_time += dt; } } else { self.grab = (self.grab - dt / 0.22).max(0.0); }
        self.crouch += (if keys.grab { 1.0 } else { 0.5 } - self.crouch) * k(7.0, dt); self.edge *= (-dt * 4.0).exp(); self.lean = 0.0; self.slide = 0.0;
        let n = w.normal(self.p.x, self.p.z); let fall = if self.v.y < 0.0 { gap / (-self.v.dot(n)).max(1.0) } else { 9.0 };                                              // hands off near the ground: help line the board up
        let nose = self.q.rot(UP); let sg = if nose.dot(t) < 0.0 { -1.0 } else { 1.0 }; let f = (t - n * t.dot(n)).unit(); let help = if kx != 0.0 || ky != 0.0 { 0.35 } else { 1.0 } * (1.0 - ease(0.10, 0.75, fall)); if help > 0.0 { let q = f * sg; self.q = self.q.toward(Q::basis(q.cross(n), q, n), k(9.5 * help, dt)); }
        if gap > 0.0 { return false; }
        let up = self.q.rot(v(0.0, 0.0, 1.0)).dot(n); let line = self.q.rot(UP).dot(f).abs(); self.p.y = y; let hit = -self.v.dot(n);
        if w.mode == Mode::Peak {                                                          // deep snow forgives a lot, hard snow doesn't
            let drop = self.from_y - y; let soft = 13.5 + 11.0 * w.peak.depth(self.p.x, self.p.z); if hit > soft && !self.first { self.fall(); return true; } let first = self.first; self.first = false; self.sink = (self.sink + hit * 0.035).min(0.8); self.v = self.v * (1.0 - 0.22 * ease(0.45, 1.0, hit / soft));
            if drop > 7.0 && self.air > 0.7 && !first { self.big_drop = self.big_drop.max(drop); let won = (drop * 45.0 / 10.0).round() * 10.0; self.score += won; self.say(ev::DROP, drop, won, 0.0); }
        }
        if self.air > 0.35 && (up < 0.35 || line < 0.38 && self.v.len() > 9.0) { self.fall(); return true; }
        self.v = self.v + n * hit; let fast = self.v.len(); if fast > 38.0 { self.v = self.v * ((38.0 + (fast - 38.0) * 0.4) / fast); } self.sw = sg; if self.air > 0.35 { self.h = t.x.atan2(-t.z); } self.state = State::Ride; self.n = (n * 0.5 + self.q.rot(v(0.0, 0.0, 1.0)) * 0.5).unit(); self.charge = 0.0; self.w = [0.0; 2]; self.big_air = self.big_air.max(self.air); let clean = up > 0.94 && line > 0.965; let air = self.air; self.say(ev::LAND, hit, air, clean as u8 as f64); self.bank(clean); self.last_rail = 0; false
    }

    fn tumble(&mut self, w: &World, dt: f64) {
        self.down -= dt; let open = w.mode == Mode::Peak; self.v = self.v * (-dt * if open { 0.75 } else { 1.1 }).exp(); self.v.y -= G * dt; self.p = self.p + self.v * dt; let y = w.height(self.p.x, self.p.z); let n = w.normal(self.p.x, self.p.z); if self.p.y < y { self.p.y = y; let o = self.v.dot(n); if o < 0.0 { self.v = self.v - n * (o * 1.2); } }
        self.n = n; self.tip = self.tip * (-dt * 1.3).exp(); let l = self.tip.len(); if l > 1e-6 { self.q = (qa(self.tip * (1.0 / l), l * dt) * self.q).unit(); } self.crouch += (0.8 - self.crouch) * dt * 8.0;
        if self.down <= 0.0 { self.state = State::Ride; let s = -self.p.z; self.h = if open { let m = w.peak.normal(self.p.x, self.p.z, 5.0); m.x.atan2(-m.z) } else { (w.course(s + 26.0) - self.p.x).atan2(26.0).clamp(-1.0, 1.0) }; self.sw = 1.0; self.ghost = 1.6; self.v = heading(self.h) * if open { 6.0 } else { 10.0 }; self.charge = 0.0; self.edge = 0.0; self.lean = 0.0; }
    }
    pub fn fall(&mut self) { self.state = State::Down; self.down = 1.05; let c = |q: f64| q.clamp(-7.0, 7.0); self.tip = v(c(self.v.z * 0.30), c(if self.w[0] != 0.0 { self.w[0] } else { 0.5 } * 0.6), c(self.v.x * -0.30)); self.combo = 0; self.chain = 0.0; self.grab = 0.0; self.w = [0.0; 2]; self.boost = 0.0; self.burning = false; self.grind_name = 0; self.held = None; self.falls += 1; self.say(ev::CRASH, 0.0, 0.0, 0.0); }

    fn catch_rail(&mut self, w: &World) {
        for r in w.rails.iter() {                                                          // close enough to a rail, from above or off its ramp: hop on
            if r.a.z == 0.0 { continue; } let u = (-self.p.z - r.s) / r.l; if !(-0.01..=0.93).contains(&u) || r.id == self.last_rail { continue; } let top = r.top(u); let o = self.p - top; let way = r.way(u); let sink = self.v.y - way.y * self.v.len();
            if o.x.abs() < 1.15 && o.y > -0.42 && o.y < 0.55 && sink < 3.5 { self.state = State::Grind; self.rail = Some(*r); self.u = u; self.off = o; self.turn = 0.0; self.press = 0.0; self.grind = 0.0; self.across = 0.0; self.charge = 0.0; self.grab = 0.0; if self.air > 0.35 { self.grind_name = 0; let (t, pts) = self.trick(); if pts > 20.0 && !t.plain && !t.empty() { self.held = Some((t, pts)); } } self.air = 0.0; self.say(ev::RAIL, (r.kind == Kind::Log) as u8 as f64, 0.0, 0.0); break; }
        }
    }
    fn bump(&mut self, w: &mut World) {
        if w.mode == Mode::Peak {
            let (ci, cj) = crate::peak::Peak::cell_of(self.p.x, self.p.z); for (a, b) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                let Some(c) = w.peak.cells.get_mut(&(ci + a, cj + b)) else { continue }; for t in c.props.iter_mut() {
                    if t.r <= 0.0 { continue; } let (dx, dz) = (t.p.x - self.p.x, t.p.z - self.p.z); if dx.abs() > t.r + 3.0 || dz.abs() > t.r + 3.0 { continue; } let gap = dx.hypot(dz) - t.r; let below = self.p.y < t.p.y + t.h;
                    if t.kind == shape::SNOWMAN { if gap < 0.7 && self.p.y < t.p.y + 2.6 { let p = t.p; t.p.y -= 500.0; t.r = 0.0; self.score += 150.0; self.events.push(Event { kind: ev::SNOWMAN, a: 150.0, b: 0.0, c: 0.0, p }); return; } continue; }
                    if self.ghost <= 0.0 && gap < 0.3 && below { let away = v(-dx, 0.0, -dz).unit(); self.v = self.v * 0.12 + away * 3.0 + UP * 2.0; self.fall(); return; }
                    if !t.near && gap < 1.5 && below && self.v.len() > 11.0 && self.v.x * dx + self.v.z * dz < 0.0 && t.kind <= shape::ROCK_FAR { t.near = true; self.score += 40.0; self.events.push(Event { kind: ev::CLOSE, a: 40.0, b: 0.0, c: 0.0, p: t.p }); }
                }
            } return;
        }
        let i = ((-self.p.z - START) / LONG).floor() as i64;
        for q in i - 1..=i + 1 {
            if q < 0 { continue; } let slot = q.rem_euclid(SLABS as i64) as usize; if w.slab_of[slot] != q { continue; }
            for j in 0..w.slab_props[slot].len() {
                let t = w.slab_props[slot][j]; if t.r <= 0.0 { continue; } let (dx, dz) = (t.p.x - self.p.x, t.p.z - self.p.z); if dz.abs() > t.r + 3.0 { continue; } let gap = dx.hypot(dz) - t.r; let below = self.p.y < t.p.y + t.h;
                if t.kind == shape::SNOWMAN { if gap < 0.7 && self.p.y < t.p.y + 2.6 { w.slab_props[slot].remove(j); self.score += 150.0; self.flow = (self.flow + 0.15).min(1.0); self.boost = self.boost.max(0.5); self.events.push(Event { kind: ev::SNOWMAN, a: 150.0, b: 0.0, c: 0.0, p: t.p }); return; } continue; }
                if self.ghost <= 0.0 && gap < 0.3 && below { self.v = self.v * -0.25 + v(sign(self.p.x - t.p.x) * 3.0, 2.0, 0.0); self.fall(); return; }
                if !t.near && gap < 1.35 && dz > 0.0 && below && self.v.len() > 13.0 && t.kind <= shape::ROCK_FAR { w.slab_props[slot][j].near = true; self.score += 40.0; self.flow = (self.flow + 0.06).min(1.0); self.events.push(Event { kind: ev::CLOSE, a: 40.0, b: 0.0, c: 0.0, p: t.p }); }
            }
        }
    }

    /// What was that, and what is it worth
    pub fn trick(&self) -> (Trick, f64) {
        let half = (self.spin.abs() / PI).round(); let turns = (self.flip.abs() / TAU).round(); let sw = self.from < 0.0; let held = self.grab_time > 0.18;
        let mut t = Trick { half: half as u8, turns: turns as u8, front: (self.spin < 0.0) != sw, back: self.flip < 0.0, switch: sw, grab: if held { self.grab_name } else { 0 }, grind: self.grind_name, plain: false };
        let mut pts = half * 100.0 * (1.0 + 0.12 * (half - 1.0)) + turns * 420.0 * (1.0 + 0.25 * (turns - 1.0)) + if half > 0.0 && turns > 0.0 { 150.0 } else { 0.0 } + if held { 90.0 + self.grab_time.min(2.0) * 160.0 } else { 0.0 } + (self.air - 0.9).max(0.0) * 110.0;
        if self.grind_name > 0 { pts += 140.0 + self.grind * 320.0 + if self.grind_name == 1 { 0.0 } else { 120.0 }; if let Some(h) = self.held { pts += h.1; } }
        if t.empty() && self.air > 1.3 { t.plain = true; } (t, pts.max(0.0))
    }
    fn bank(&mut self, clean: bool) {
        let (t, pts) = self.trick(); let held = self.held.take(); self.grind_name = 0; if t.empty() || pts < 20.0 { return; }
        let again = t == self.last; self.combo += 1; self.chain = 1.0; let times = self.times(); let won = (pts * times * if again { 0.5 } else { 1.0 } * if clean { 1.2 } else { 1.0 } / 10.0).round() * 10.0; self.last = t; self.score += won; self.tricks += 1; if clean { self.clean += 1; } if t.grab > 0 { self.grabs |= 1 << t.grab; } if won > self.best { self.best = won; self.best_trick = t.code(); }
        self.flow = (self.flow + pts / 3200.0).min(1.0); if pts > 250.0 { self.boost = self.boost.max((0.4 + pts / 2200.0).min(1.3)); }                          // landing something good gives speed
        self.say(ev::TRICK, t.code() + if clean { 131072.0 } else { 0.0 }, held.map_or(0.0, |h| h.0.code()), won * 16.0 + (times * 2.0).round());
    }
}
