//! The snowboarding game's engine. It runs in the browser as WebAssembly: the page hands it the time and the keys, and it hands back
//! everything worth drawing as plain numbers. No drawing and no sound in here.
pub mod bot; pub mod cloth; pub mod drift; pub mod fx; pub mod horizon; pub mod math; pub mod peak; pub mod rider; pub mod sky; pub mod slab; pub mod tiles; pub mod view; pub mod world;
use cloth::Cloth; use drift::Drift; use fx::Fx; use horizon::Horizon; use math::*; use peak::{Peak, CELL, FOOT}; use tiles::Tiles; use rider::*; use slab::*; use std::cell::UnsafeCell; use view::*; use world::*;

pub const STEP: f64 = 1.0 / 120.0;
const OUT: usize = 640; pub const LINE: usize = 6000; const LAMPS: usize = 10; const RAIL_SLOTS: u32 = 14;
pub const SHAPES: usize = shape::TAIL as usize + 1; const BOLT: usize = shape::COUNT;

/// The helicopter: hovering over the summit, flying off, then waiting in the valley
#[derive(Clone, Copy, Default)]
struct Heli { p: V3, yaw: f64, pitch: f64, phase: u8, t: f64 }
/// A slab of snow that has broken loose: where its front is, and which strip of the mountain it takes
#[derive(Clone, Copy, Default)]
struct Slide { on: bool, x: f64, t: f64, at: f64, done: bool }

pub struct Game {
    pub tiles: Tiles, pub drift: Drift, pub cloth: Cloth, pub horizon: Horizon, heli: Heli, slide: Slide, pub airbag: bool, line: Vec<f32>, line_n: usize, line_sent: usize, line_last: Option<V3>, tiles_out: Vec<f32>, cloth_out: Vec<f32>, cloth_dt: f64, frame_n: u32, last_eye: V3, after: f64, pub photo: (f64, f64, f64, f64), pub hidden: (u32, u32), pub timed: bool,
    pub world: World, pub rider: Rider, old: Snap, seen: Seen, rig: Rig, pub build: Builder, fx: Fx, left: f64, clock: f64, pub keys: Keys, pub front: f64, pub time_left: f64, stopping: bool, pub over: bool, pub robot: bool,
    out: Vec<f32>, bones: Vec<f32>, inst: Vec<f32>, buckets: Vec<Vec<f32>>, dust: Vec<f32>, trail: Vec<f32>, halos: Vec<f32>, events: Vec<f32>, lamps: Vec<(f64, V3, f64)>, pads: Vec<f32>, pads_at: V3, pads_key: (i64, usize), pub rail_sent: Vec<u32>, rail_mesh: Vec<f32>, rail_n: Vec<u32>,
}

impl Game {
    pub fn new() -> Game {
        let mut world = World::new(); world.reset(Mode::Run, 1); let rider = Rider::new(&world); let old = snap(&rider); let seen = Seen::new(&rider); let rig = Rig::new(&rider);
        Game { tiles: Tiles::new(), drift: Drift::new(), cloth: Cloth::new(), horizon: Horizon::new(), heli: Heli::default(), slide: Slide::default(), airbag: true, line: Vec::with_capacity(LINE * 12), line_n: 0, line_sent: 0, line_last: None, tiles_out: vec![], cloth_out: vec![], cloth_dt: 0.0, frame_n: 0, last_eye: V3::default(), after: 0.0, photo: (0.6, 0.15, 5.0, 0.0), hidden: (0, 0), timed: false, world, rider, old, seen, rig, build: Builder::new(), fx: Fx::new(), left: 0.0, clock: 0.0, keys: Keys::default(), front: -90.0, time_left: 120.0, stopping: false, over: false, robot: false, out: vec![0.0; OUT], bones: vec![0.0; 104], inst: Vec::with_capacity(8 * 4096), buckets: vec![Vec::with_capacity(8 * 256); SHAPES], dust: Vec::with_capacity(fx::DUST * 5), trail: Vec::with_capacity(fx::TRAIL * 8), halos: Vec::with_capacity(8 * 256), events: Vec::with_capacity(256), lamps: vec![], pads: vec![], pads_at: V3::default(), pads_key: (0, 99), rail_sent: vec![0; RAIL_SLOTS as usize], rail_mesh: vec![], rail_n: vec![0; RAIL_SLOTS as usize] }
    }
    pub fn start(&mut self, mode: Mode, seed: u32) {
        self.world.reset(mode, seed); self.rider = Rider::new(&self.world); self.old = snap(&self.rider); self.seen = Seen::new(&self.rider); self.rig = Rig::new(&self.rider); self.build.reset(); self.fx.clear(); self.left = 0.0; self.front = -95.0; self.time_left = 120.0; self.stopping = false; self.over = false; self.pads_key = (0, 99); self.rail_sent.fill(0); self.rail_n.fill(0);
        self.horizon.clear(); self.cloth.reset(); self.line.clear(); self.line_n = 0; self.line_sent = 0; self.line_last = None; self.after = 0.0; self.timed = mode == Mode::Jam; self.airbag = true; self.slide = Slide::default(); if mode == Mode::Peak { self.tiles.reset(); self.drift.reset(); self.board_heli(seed); }
    }
    fn board_heli(&mut self, seed: u32) {
        let y = self.world.height(0.0, 0.0); self.heli = Heli { p: v(0.4, y + 10.5, 2.5), yaw: 0.35, ..Default::default() }; let mut g = Rng(seed ^ 0xA5A5); for _ in 0..3 { g.f(); } self.slide.at = if g.f() < 0.62 { g.range(620.0, 1500.0) } else { 1e9 }; self.perch(0.0);
    }
    /// The rider waits on the skid until told to go
    fn perch(&mut self, t: f64) {
        let h = &mut self.heli; let hover = v((t * 0.7).sin() * 0.35, (t * 1.1).sin() * 0.22, (t * 0.5).cos() * 0.25); let (s, c) = h.yaw.sin_cos(); let r = &mut self.rider; let o = v(1.40, -1.43, -0.1); r.state = State::Perch; r.p = h.p + hover + v(c * o.x + s * o.z, o.y, -s * o.x + c * o.z); r.v = V3::default(); r.h = -h.yaw; let f = v(-s, 0.0, -c); r.n = UP; r.q = Q::basis(f.cross(UP), f, UP); r.crouch = 0.5; r.first = true; self.old = snap(r); self.seen = Seen::new(&self.rider);
    }
    /// Put the rider somewhere down the mountain: for pictures and tests
    pub fn place(&mut self, s: f64) { if self.world.mode == Mode::Peak { let r = &mut self.rider; r.state = State::Ride; r.p = v(0.0, self.world.height(0.0, -s), -s); r.v = v(0.0, 0.0, -14.0); r.h = 0.0; r.first = false; self.heli.phase = 2; self.old = snap(r); self.seen = Seen::new(r); self.rig = Rig::new(r); self.rig.jump_in(); return; } let mut at = 0.0; while at < s { at = (at + 40.0).min(s); self.world.extend(at + 560.0); } let r = &mut self.rider; r.p = self.world.spot(s, 0.0, 0.0); let c = (self.world.course(s + 6.0) - self.world.course(s)) / 6.0; r.h = c.atan(); r.v = heading(r.h) * 24.0; r.n = self.world.normal(r.p.x, r.p.z); self.front = s - 95.0; self.old = snap(r); self.seen = Seen::new(r); self.rig = Rig::new(r); self.rig.jump_in(); }

    pub fn tick(&mut self, dt: f64, keys: Keys, auto: bool) {
        self.left += dt; while self.left > STEP {
            self.old = snap(&self.rider); let mut keys = if auto || self.robot { bot::drive(&self.world, &self.rider) } else { keys };
            if self.stopping { keys = Keys { y: -1.0, ..Default::default() }; if self.rider.v.len() < 1.2 && self.rider.state == State::Ride { self.rider.state = State::Done; } if matches!(self.world.mode, Mode::Endless | Mode::Peak) { self.rider.down = self.rider.down.max(0.5); if self.rider.v.len() < 0.6 { self.rider.state = State::Done; } } }
            if self.world.mode == Mode::Peak { let p = self.rider.p + self.rider.v.flat().unit() * 1.7; self.rider.packed = self.drift.packed(p.x, p.z); }
            self.rider.step(&mut self.world, keys, STEP); self.left -= STEP; if self.world.mode == Mode::Peak { self.carve(); }
            if !auto && !self.over { self.rules(STEP); }
        }
        let a = (self.left / STEP).clamp(0.0, 1.0); self.seen.see(&self.world, &self.old, &self.rider, a, dt); self.fx.riding(&self.world, &self.rider, &self.seen, dt);
        let s = -self.rider.p.z; if self.world.mode != Mode::Peak { self.world.forget(s); }
    }
    /// Press this moment's track into the snow
    fn carve(&mut self) {
        let r = &self.rider; let p = r.p; match r.state {
            State::Ride => { let nose = r.q.rot(UP); self.drift.press(p, nose, r.sink.max(0.05), r.edge, 0.0); }
            State::Down if p.y < self.world.height(p.x, p.z) + 0.5 => self.drift.press(p, r.v.flat() + v(0.01, 0.0, 0.0), 0.42, 0.0, 0.30),
            _ => self.drift.lift(),
        }
        let on = matches!(r.state, State::Ride | State::Down); if self.line_n < LINE && self.line_last.is_none_or(|l| (p - l).len() > if on { 0.8 } else { 4.0 }) { self.line_last = Some(p); let t = r.v.flat().unit(); let w = 0.24 + r.slide * 0.35; let (x, z) = (-t.z * w, t.x * w); let y = self.world.height(p.x, p.z) as f32; let a = if on { (0.35 + r.sink) as f32 } else { 0.0 }; for q in [-1.0, 1.0] { self.line.extend([p.x as f32, y, p.z as f32, (x * q) as f32, (z * q) as f32, a]); } self.line_n += 1; }
    }
    /// Over the back or off the map: the helicopter brings the rider back to the front of the mountain
    fn fetch(&mut self) { let s = (-self.rider.p.z).max(60.0); let x = self.rider.p.x.clamp(-120.0, 120.0); let r = &mut self.rider; r.state = State::Air; r.p = v(x, self.world.height(x, -s) + 3.0, -s); r.v = v(0.0, 0.0, -4.0); r.h = 0.0; r.lift_off(); r.first = true; r.ghost = 1.6; let p = r.p; r.events.push(Event { kind: ev::LOST, a: 0.0, b: 0.0, c: 0.0, p }); self.slide.on = false; self.old = snap(r); self.seen = Seen::new(r); self.rig = Rig::new(r); self.rig.jump_in(); self.drift.lift(); self.line_last = None; }
    fn fly_heli(&mut self, dt: f64) {
        let h = &mut self.heli; h.t += dt; match h.phase {
            0 => if self.rider.state != State::Perch { h.phase = 1; h.t = 0.0; },
            1 => { let a = ease(0.4, 4.0, h.t); h.p = h.p + v(-17.0 * a - 8.0 * ease(3.0, 7.0, h.t), 4.5 * ease(0.0, 1.5, h.t), -26.0 * a) * dt; h.yaw = toward(h.yaw, 0.7, 0.8, dt); h.pitch = toward(h.pitch, -0.24, 1.0, dt); if h.t > 17.0 { h.phase = 2; } }
            _ => { let o = self.world.peak.home; h.p = o + UP * 1.62; h.yaw = 2.5; h.pitch = 0.0; }
        }
    }

    fn rules(&mut self, dt: f64) {
        let s = -self.rider.p.z; match self.world.mode {
            Mode::Endless => {                                                      // the avalanche speeds up slowly and never falls too far behind
                let t = self.rider.time; if t > 2.5 { let fast = 21.5 + 8.5 * (1.0 - (-s / 2600.0).exp()) + 5.0 * ease(140.0, 480.0, t); self.front += fast * dt; } self.front = self.front.max(s - mix(120.0, 70.0, (s / 7000.0).min(1.0)));
                if s - self.front < 2.5 && t > 2.5 { self.over = true; self.stopping = true; let push = heading(self.rider.h) * 9.0 + UP * 3.5; self.rider.fall(); self.rider.v = self.rider.v * 0.5 + push; self.rider.tip = v(-6.5, 1.5, 1.0); self.rider.down = 9.0; self.rider.events.pop(); let p = self.rider.p; self.rider.events.push(Event { kind: ev::CAUGHT, a: s, b: 0.0, c: 0.0, p }); }
            }
            Mode::Peak => {
                let r = &mut self.rider; if r.state == State::Done { self.over = true; return; } if s < -45.0 && r.p.y < -30.0 || r.p.x.abs() > 1500.0 { self.fetch(); return; } let sl = &mut self.slide;
                if !sl.on && !sl.done && s > sl.at && r.state == State::Ride && r.steep > 0.42 && s < FOOT - 700.0 { sl.on = true; sl.x = r.p.x; sl.t = 0.0; self.front = s - 34.0; let p = r.p; r.events.push(Event { kind: ev::CRACK, a: 0.0, b: 0.0, c: 0.0, p }); }          // the slope lets go behind you: outrun it, or get out to the side
                r.flee = sl.on; if sl.on { sl.t += dt; let fast = 27.0 * (1.0 - ease(9.0, 17.0, sl.t)); self.front += fast * dt * 0.92; sl.x += (r.p.x - sl.x).clamp(-5.0 * dt, 5.0 * dt); let aside = (r.p.x - sl.x).abs(); let gap = s - self.front; let p = r.p;
                    if gap > 130.0 || sl.t > 16.0 || aside > 48.0 { sl.on = false; sl.done = true; r.score += 1000.0; r.events.push(Event { kind: ev::SAFE, a: 1000.0, b: (aside > 48.0) as u8 as f64, c: 0.0, p }); }
                    else if gap < 1.5 { if self.airbag { self.airbag = false; sl.on = false; sl.done = true; r.fall(); r.events.pop(); r.v = r.v + v(0.0, 6.0, -9.0); r.events.push(Event { kind: ev::AIRBAG, a: 0.0, b: 0.0, c: 0.0, p }); } else { self.over = true; self.stopping = true; r.fall(); r.down = 9.0; r.events.pop(); r.events.push(Event { kind: ev::CAUGHT, a: s, b: 0.0, c: 0.0, p }); } } }
            }
            _ if self.timed => { self.time_left -= dt; let late = self.time_left < -3.0; if self.time_left <= 0.0 && (late || matches!(self.rider.state, State::Ride)) { self.over = true; self.stopping = true; let p = self.rider.p; self.rider.events.push(Event { kind: ev::TIME, a: 0.0, b: 0.0, c: 0.0, p }); } }
            _ => if self.rider.state == State::Done { self.over = true; }
        }
    }
    /// What happened in the last frame, for tests: kind and first number
    pub fn happened(&self) -> Vec<(u8, f64)> { self.events.chunks(4).map(|e| (e[0] as u8, e[1] as f64)).collect() }
    pub fn gap(&self) -> f64 { if self.world.mode == Mode::Endless || self.slide.on { -self.rider.p.z - self.front } else { 999.0 } }

    pub fn frame(&mut self, dt: f64, aspect: f64, ui: u8, calm: bool, detail: f64) {
        self.cloth_dt = if ui == 4 && self.photo.3 == 0.0 { 0.0 } else { dt }; self.clock += dt; self.frame_n = self.frame_n.wrapping_add(1); let peak = self.world.mode == Mode::Peak; let near = if ui == 1 { 1.0 - ease(4.0, 45.0, self.gap()) } else { 0.0 };
        if peak { if ui != 4 { self.fly_heli(dt); } if self.rider.state == State::Perch && (ui == 1 || ui == 0) { self.perch(self.clock); } }
        match ui { 1 => self.tick(dt, self.keys, false), 0 if !calm && !(peak && self.rider.state == State::Perch) => self.tick(dt, Keys::default(), true), 3 => { self.after += dt; if self.over && self.world.mode == Mode::Endless { self.front += (self.gap() + 26.0).max(0.0) * dt * 0.9; } self.tick(dt, Keys::default(), false); } 4 => {} _ => { let r = &self.rider; self.seen.see(&self.world, &self.old, r, 1.0, dt); } }
        if peak { let p = self.seen.s.p; let on = self.rider.state != State::Perch; let v0 = self.seen.s.v.flat(); let ahead = if v0.len() > 0.5 { v0.unit() * 2.5 } else { V3::default() }; if on || p.y < self.world.height(p.x, p.z) + 40.0 { self.drift.follow(&mut self.world.peak, p, ahead); } self.drift.seal(); }
        self.events.clear(); let evs = std::mem::take(&mut self.rider.events); for e in evs.iter() { self.fx.event(e, &self.rider, &self.seen); match e.kind { ev::CRASH | ev::CAUGHT => self.rig.shake = 0.24, ev::LAND if e.a > 3.0 => self.rig.shake = self.rig.shake.max((e.a * 0.010).min(0.13)), ev::SNOWMAN => self.rig.shake = self.rig.shake.max(0.06), ev::CRACK | ev::AIRBAG => self.rig.shake = 0.2, ev::DROP => self.rig.shake = self.rig.shake.max(0.16), _ => {} } self.events.extend([e.kind as f32, e.a as f32, e.b as f32, e.c as f32]); }
        if (self.world.mode == Mode::Endless || self.slide.on) && (ui == 1 || ui == 3) { let gap = self.gap(); self.fx.slide(&self.world, &self.seen, gap, self.front, dt); } if peak && self.frame_n % 5 == 0 && ui != 4 { let h = self.world.peak.home; if (h - self.seen.s.p).len() < 1500.0 { let p = h + v(9.0, 0.3, 9.0); self.fx.puff(p, v(0.8, 1.4, 0.2), 1, 0.8, fx::kind::SMOKE, 3.6); } } if ui != 4 { self.fx.age(dt); }
        let shot = match ui { 1 if self.rider.state == State::Perch => Shot::Door(self.heli.p, 0.0), 1 => Shot::Play, 0 if peak && self.rider.state == State::Perch => Shot::Door(self.heli.p, 1.0), 3 if peak && self.line_n > 60 => { let h = self.world.peak.home; let y = self.world.height(h.x, h.z); let t = ease(1.2, 5.0, self.after); let a = (self.after * 0.05).sin() * 260.0; Shot::Back(v(h.x + a + 60.0, y + 300.0, h.z - 620.0), v(h.x * 0.3, y * 0.52, -FOOT * 0.60), t) } 3 => Shot::Over, 4 => Shot::Photo(self.photo.0, self.photo.1, self.photo.2, self.photo.3), _ => Shot::Menu };
        let cam = self.rig.look(&self.world, &self.seen, &self.rider, Look { dt, clock: if calm { 0.0 } else { self.clock }, aspect, shot, calm, near }); self.write(&cam, ui, calm, detail, near);
    }

    fn write(&mut self, cam: &Cam, ui: u8, calm: bool, detail: f64, near: f64) {
        let eye = cam.eye; let peak = self.world.mode == Mode::Peak; let gap = self.gap(); let s = -self.seen.s.p.z; let es = -eye.z; let hour = self.world.hour(s); let mut sk = sky::at(hour); let storm = self.world.storm(s); if storm > 0.0 { let g = 0.55 + 0.2 * (sk[8] + sk[9]); for k in 0..3 { sk[4 + k] *= 1.0 - 0.82 * storm; sk[8 + k] = mix(sk[8 + k], sk[28 + k] * g, storm * 0.85); sk[12 + k] = mix(sk[12 + k], sk[28 + k], storm * 0.9); sk[16 + k] *= 1.0 - 0.8 * storm; sk[20 + k] *= 1.0 + 0.25 * storm; } sk[11] *= 1.0 - storm; sk[7] *= 1.0 - storm; sk[15] = mix(sk[15], 1.0, storm); sk[19] = mix(sk[19], 1.0, storm); sk[23] *= 1.0 + 2.6 * storm; } if peak { sk[23] *= 0.092; }
        let o = &mut self.out; let mut put = |at: usize, x: &[f64]| for (k, q) in x.iter().enumerate() { o[at + k] = *q as f32; };
        put(0, &cam.vp); put(16, &[cam.f.x, cam.f.y, cam.f.z, cam.t, cam.r.x, cam.r.y, cam.r.z, cam.aspect, cam.u.x, cam.u.y, cam.u.z, cam.sx, cam.sy, self.clock, self.rig.shake, self.seen.s.v.len()]); put(32, &sk);
        // the rider turns around its middle in the air, and around the board on the snow
        let sn = &self.seen; let q = sn.s.q; let up = q.rot(v(0.0, 0.0, 1.0)); let k = (sn.air * (sn.gap / 1.1).clamp(0.0, 1.0)).max(sn.down * 0.5); let at = sn.s.p + (UP - up) * (0.85 * k) + sn.s.n * ((1.0 - sn.air) * (1.0 - sn.rail) * (sn.s.edge * 0.62).sin().abs() * 0.115) - UP * if peak { (self.rider.sink - 0.04).max(0.0) * (1.0 - sn.air) } else { 0.0 } - eye;
        let l = self.world.sun(s); let e = 1.4; let (px, pz) = (sn.s.p.x, sn.s.p.z); let m = v(self.world.height(px - e, pz) - self.world.height(px + e, pz), 2.0 * e, self.world.height(px, pz - e) - self.world.height(px, pz + e)).unit(); let floor = v(px, sn.s.p.y - sn.gap, pz) - eye; let g = floor + m * 0.05; let ln = l.dot(m).max(0.12); let nd = m.dot(g);
        let (la, ma) = ([l.x, l.y, l.z], [m.x, m.y, m.z, -nd]); let mut sh = [0.0; 16]; for c in 0..4 { for r in 0..4 { let mut x = if c == 3 { cam.vp[12 + r] } else { 0.0 }; for i in 0..3 { let f = (if i == c { 1.0 } else { 0.0 }) - la[i] * ma[c] / ln; x += cam.vp[i * 4 + r] * f; } sh[c * 4 + r] = x; } }
        put(64, &sh); put(80, &[at.x, at.y, at.z, (1.25 - sn.gap / 16.0).clamp(0.3, 1.0), q.v.x, q.v.y, q.v.z, q.w]);
        let r = &self.rider; put(88, &[r.flow, r.combo as f64, r.chain, r.times(), r.score, r.time, s, gap, r.boost, r.burning as u8 as f64, r.state as u8 as f64, r.best, r.best_trick, r.tricks as f64, r.falls as f64, r.top, r.big_air, self.time_left.max(0.0), r.got.iter().filter(|g| **g).count() as f64, storm, r.charge, near, r.slide, sn.gap]); for i in 0..8 { put(112 + i, &[r.got[i] as u8 as f64]); }
        let home = v(0.0, self.world.height(0.0, -END - 46.0), -END - 46.0) - eye; put(120, &[home.x, home.y, home.z, (self.world.mode == Mode::Run && s > END - 420.0) as u8 as f64, eye.x.rem_euclid(26.0), eye.y.rem_euclid(15.0), eye.z.rem_euclid(34.0), hour]);
        let dark = (ease(2.55, 3.25, hour.rem_euclid(5.0)) * (1.0 - ease(4.80, 5.0, hour.rem_euclid(5.0)))).max(storm * 0.7); put(128, &[dark, 0.0, peak as u8 as f64, if peak { let p = self.seen.s.p; let mut lit: f64 = 1.0; let mut r = 14.0; let flat = l.flat().len().max(1e-3); for _ in 0..9 { let y = self.world.peak.rough(p.x + l.x / flat * r, p.z + l.z / flat * r) - (floor.y + eye.y + 1.5 + l.y / flat * r); lit = lit.min(1.0 - ease(-0.045 * r, 0.03 * r + 0.5, y)); r *= 1.55; } lit } else { 1.0 }]);
        // slabs of snow, nearest first
        let mut n = 0; let first = ((es - 14.0 - START) / LONG).floor() as i64; if !peak { for i in first.max(0)..first.max(0) + SLABS as i64 - 1 { let b = self.build.slabs[Builder::slot(i)]; if b.i == i && b.ready { let p = b.o - eye; put(136 + n * 5, &[Builder::slot(i) as f64, p.x, p.y, p.z, i as f64]); n += 1; } } } put(135, &[n as f64]);

        // everything that stands on the snow: skip what the camera can't see, and use simpler shapes far away
        for b in self.buckets.iter_mut() { b.clear(); } self.lamps.clear(); self.halos.clear(); let (th, tv) = (cam.t * cam.aspect, cam.t); let clock = if calm { 0.0 } else { self.clock };
        let slack = 1.0 + cam.sx.abs(); let reach = if peak { 1500.0 } else { VIEW + 25.0 }; let seen = |p: V3, r: f64| -> f64 { let z = p.dot(cam.f); if z < -r || z > reach { return -1.0; } let zz = z.max(0.0); if p.dot(cam.r).abs() > zz * th * slack + r * 1.4 || p.dot(cam.u).abs() > zz * tv * (1.0 + cam.sy.abs()) + r * 1.4 { return -1.0; } z.max(0.01) };
        let cut = self.frame_n < 4 || (eye - self.last_eye).len() > 6.0; self.last_eye = eye; let wide = (th * slack).atan(); { let w = &self.world; self.horizon.look(eye, cam.f, wide, if peak { 2600.0 } else { VIEW }, cut, |x, z| w.height(x, z)); } let horizon = &self.horizon; let mut hidden = (0u32, 0u32);
        let buckets = &mut self.buckets; let mut add = |kind: usize, p: V3, scale: f64, yaw: f64, pitch: f64, long: f64, tint: f64| buckets[kind].extend([p.x as f32, p.y as f32, p.z as f32, scale as f32, yaw as f32, pitch as f32, long as f32, tint as f32]);
        let halos = &mut self.halos; let mut halo = |p: V3, size: f64, c: [f64; 3], a: f64| halos.extend([p.x as f32, p.y as f32, p.z as f32, size as f32, c[0] as f32, c[1] as f32, c[2] as f32, a as f32]);
        { let lamps = &mut self.lamps; let mut place = |t: &Prop| {
            use shape::*; let p = t.p - eye; let size = match t.kind { 0..=LARCH => t.scale, CABIN => 7.5, PYLON => 11.0, ARCH => 10.0, _ => 3.0 * t.scale }; let z = seen(p + UP * (size * 0.4), size * 0.75); if t.kind == LAMP && dark > 0.0 { let (sy, cy) = t.yaw.sin_cos(); let h = p + v(0.62 * cy, 3.42, -0.62 * sy) * t.scale; let far = 1.0 - ease(80.0, 140.0, p.len()); if far > 0.0 && p.z < 12.0 { lamps.push((p.len(), h - UP * 0.5, dark * far)); } if z > 0.0 { halo(h, 2.6, [1.0, 0.62, 0.26], 0.55 * dark); halo(h, 0.8, [1.0, 0.86, 0.62], 0.8 * dark); } }
            if t.kind == CABIN && dark > 0.0 { let (sy, cy) = t.yaw.sin_cos(); let h = p + v(5.6 * sy, 1.7, 5.6 * cy) * t.scale; let far = 1.0 - ease(80.0, 140.0, p.len()); if far > 0.0 && p.z < 14.0 { lamps.push((p.len() - 4.0, h, dark * far * 0.9)); } if z > 0.0 { halo(p + v(3.4 * sy, 1.6, 3.4 * cy) * t.scale, 6.5, [1.0, 0.55, 0.20], 0.20 * dark); } }
            if z < 0.0 { return; } hidden.1 += 1; if z > 45.0 && horizon.hides(eye, t.p, t.p.y + size * 1.02, size * 0.25) { hidden.0 += 1; return; } let q = z / detail; let kind = match t.kind { 0..=8 => t.kind as usize + if q < 42.0 { 0 } else if q < 165.0 { 1 } else { 2 }, LARCH if q > if peak { 420.0 } else { 200.0 } => return, 10..=12 if q > 60.0 => { if z > if peak { 620.0 } else { 260.0 } { return; } ROCK_FAR as usize } FENCE | SNOWMAN if q > 230.0 => return, x => x as usize }; add(kind, p, t.scale, t.yaw, t.pitch, t.long, t.tint);
        };
        if !peak { let a = ((es - 8.0 - START) / LONG).floor() as i64; for i in a.max(0)..a + SLABS as i64 { let k = Builder::slot(i); if self.world.slab_of[k] != i { continue; } for t in self.world.slab_props[k].iter() { place(t); } } } else {
            // squares of forest: nearest first, only the ones in view, only what no ridge is hiding. New ones are planted a few at a time
            let pk = &mut self.world.peak; let (ci, cj) = Peak::cell_of(eye.x, eye.z); let mut budget = if cut { 900 } else { 12 }; let now = self.frame_n; let fh = cam.f.flat(); let far = (640.0 * detail / CELL) as i32;
            for ring in 0..=far { for (i, j) in (-ring..=ring).flat_map(|a| if a.abs() == ring { (-ring..=ring).map(move |b| (a, b)).collect::<Vec<_>>() } else { vec![(a, -ring), (a, ring)] }) {
                let key = (ci + i, cj + j); let (x, z) = ((key.0 as f64 + 0.5) * CELL, (key.1 as f64 + 0.5) * CELL); let q = v(x - eye.x, 0.0, z - eye.z); let ahead = q.dot(fh); if ahead < -24.0 || q.dot(cam.r).abs() > ahead.max(0.0) * th * slack * 1.25 + 34.0 || ahead > far as f64 * CELL { continue; }
                let high = match pk.cells.get_mut(&key) { Some(c) => { c.used = now; if c.props.is_empty() { continue; } (c.low, c.high) } None => { if budget == 0 { continue; } budget -= 1; pk.plant(key.0, key.1); continue; } }; let mid = v(x, (high.0 + high.1) * 0.5, z); if seen(mid - eye, 24.0 + (high.1 - high.0) * 0.5) < 0.0 || ring > 2 && horizon.hides(eye, mid, high.1, 23.0) { continue; } for t in pk.cells[&key].props.iter() { place(t); }
            } } pk.prune(now, 2600);
        } }
        self.hidden = hidden;
        for l in self.world.lifts.iter() { for j in 0..l.tops.len().saturating_sub(1) {                         // the chairlift: cables that sag, chairs that ride up one side and down the other
            let (a, b) = (l.tops[j], l.tops[j + 1]); if a.z == 0.0 || b.z == 0.0 || -a.z > es + 330.0 || -b.z < es - 10.0 { continue; } let along = b - a; let len = along.len(); let right = v(-along.z, 0.0, along.x).unit(); let sag = 1.0; let at = |t: f64, sd: f64| a + along * t + right * (2.6 * sd) - UP * (4.0 * sag * t * (1.0 - t)); let yaw = (-along.x).atan2(-along.z);
            for sd in [-1.0, 1.0] { for c in 0..3 { let (p, q) = (at(c as f64 / 3.0, sd), at((c + 1) as f64 / 3.0, sd)); let d = q - p; let mid = (p + q) * 0.5 - eye; if seen(mid, 9.0) > 0.0 { add(shape::CABLE as usize, mid, 0.035, yaw, (d.y).atan2(d.flat().len()), d.len() / 0.035, 0.5); } }
                let run = clock * 2.6; let first = (j as f64 * 42.0 + run * sd).rem_euclid(17.0); let mut t = 17.0 - first; while t < len { let p = at(t / len, sd) - eye; if seen(p, 4.0) > 0.0 && p.len() < 260.0 { add(shape::CHAIR as usize, p, 1.0, yaw + if sd < 0.0 { PI } else { 0.0 }, (clock * 1.3 + t).sin() * 0.04, 1.0, 0.5); } t += 17.0; } } } }
        for b in self.world.bolts.iter() { if b.got || b.p.z == 0.0 || b.s < es - 2.0 || b.s > es + 190.0 { continue; } let p = b.p + UP * ((clock * 2.2 + b.s).sin() * 0.12) - eye; let z = seen(p, 2.0); if z > 0.0 { add(BOLT, p, 0.62, clock * 1.9 + b.s, 0.0, 1.0, 0.5); halo(p, 2.5, [0.08, 0.80, 0.62], 0.34 + 0.12 * dark); } }
        let mut tokens = 0; for (i, t) in self.world.stickers.iter().enumerate() { if self.rider.got[i] || t.0 < es - 2.0 || t.0 > es + 280.0 || t.1.z == 0.0 { continue; } let p = t.1 + UP * ((clock * 2.2 + t.0).sin() * 0.14) - eye; if seen(p, 3.0) > 0.0 { halo(p, 5.0, [1.0, 0.74, 0.30], 0.5); put(200 + tokens * 5, &[i as f64, p.x, p.y, p.z, (clock * 1.6 + t.0).sin() * 0.55]); tokens += 1; } } put(129, &[tokens as f64]);
        self.tiles_out.clear(); if peak {
            let h = self.heli; let hover = if h.phase == 0 { v((clock * 0.7).sin() * 0.35, (clock * 1.1).sin() * 0.22, (clock * 0.5).cos() * 0.25) } else { V3::default() }; let p = h.p + hover - eye; if seen(p, 9.0) > 0.0 { let (sy, cy) = h.yaw.sin_cos(); let (sp, cp) = h.pitch.sin_cos(); let at = |x: f64, y: f64, z: f64| { let (y, z) = (cp * y + sp * z, cp * z - sp * y); p + v(cy * x + sy * z, y, cy * z - sy * x) }; add(shape::HELI as usize, p, 1.0, h.yaw, h.pitch, 1.0, 0.5); add(shape::ROTOR as usize, at(0.0, 1.98, -0.35), 1.0, clock * 27.0, h.pitch * 0.6, 1.0, 0.5); add(shape::TAIL as usize, at(0.24, 1.05, 6.25), 1.0, h.yaw, clock * 41.0, 1.0, 0.5); if (clock * 1.3).fract() < 0.12 { halo(at(0.0, -0.95, 0.6), 1.8, [1.0, 0.12, 0.08], 0.7); } }
            let pick = |c: V3, e: V3, n: V3| c.dot(n) + e.x * n.x.abs() + e.y * n.y.abs() + e.z * n.z.abs() > 0.0; let (sx, sy) = (th * slack, tv * (1.0 + cam.sy.abs())); let sides = [cam.f, cam.f * sx + cam.r, cam.f * sx - cam.r, cam.f * sy + cam.u, cam.f * sy - cam.u]; let see = |lo: V3, hi: V3| { let c = (lo + hi) * 0.5 - eye; let e = (hi - lo) * 0.5; sides.iter().all(|n| pick(c, e, *n)) };
            let hid = |lo: V3, hi: V3| { let c = (lo + hi) * 0.5; horizon.hides(eye, c, hi.y, (hi.x - lo.x) * 0.71) }; self.tiles.choose(&self.world.peak, &tiles::Eye { p: eye, see: &see, hid: &hid });
            let rp = self.seen.s.p; let near = (rp - eye).len() < 40.0; { let t = &self.tiles.tiles; let far = |i: &usize| { let k = t[*i].key; let z = tiles::size(k.0); let (x, zz) = ((k.1 as f64 + 0.5) * z - eye.x, (k.2 as f64 + 0.5) * z - eye.z); (x * x + zz * zz).sqrt() - z * 0.5 }; self.tiles.draw.sort_by(|a, b| far(a).total_cmp(&far(b))); }                       // nearest first: whatever is behind them costs nothing
            for &i in self.tiles.draw.iter() { let t = &self.tiles.tiles[i]; let z = tiles::size(t.key.0); let (x0, z0) = (t.key.1 as f64 * z, t.key.2 as f64 * z); let away = |r: f64| x0 < rp.x + r && x0 + z > rp.x - r && z0 < rp.z + r && z0 + z > rp.z - r; self.tiles_out.extend([i as f32, z as f32, (x0 - eye.x) as f32, (t.y - eye.y) as f32, (z0 - eye.z) as f32, if near && away(16.0) { 2.0 } else if away(63.0) { 1.0 } else if v((x0 - eye.x).max(eye.x - x0 - z).max(0.0), 0.0, (z0 - eye.z).max(eye.z - z0 - z).max(0.0)).len() < 230.0 { 0.0 } else { 3.0 }]); }
            let c = self.drift.corner(); let (n, m) = (drift::N as i64, drift::M as i64); let wide = drift::M as f64 * drift::C; put(460, &[c.0 as f64 * drift::C - eye.x, c.1 as f64 * drift::C - eye.z, c.0.rem_euclid(n) as f64, c.1.rem_euclid(n) as f64, eye.x.rem_euclid(wide), eye.z.rem_euclid(wide), rp.x - eye.x, rp.z - eye.z, c.0.rem_euclid(m) as f64, c.1.rem_euclid(m) as f64, near as u8 as f64, eye.x, eye.y, eye.z]);
            let mut k = 512; for list in [&self.drift.ground_new, &self.drift.map_new] { for r in list.iter().take(15) { put(k, &r.map(|x| x as f64)); k += 4; } } let h = self.world.peak.home; put(474, &[(h.x - rp.x).hypot(h.z - rp.z), (h.x - rp.x).atan2(-(h.z - rp.z)), self.world.peak.drop, rp.y - self.world.peak.home.y, self.rider.big_drop, self.rider.fresh, self.rider.sink, self.airbag as u8 as f64, self.slide.on as u8 as f64, self.rider.longest_grind, self.rider.clean as f64, self.rider.grabs as f64, self.world.peak.hour]);
        } else { put(471, &[eye.x, eye.y, eye.z]); put(483, &[self.rider.longest_grind, self.rider.clean as f64, self.rider.grabs as f64]); }
        if self.rider.boost > 0.0 && ui == 1 { halo(at + v(0.0, 0.05, 0.0), 1.9, [0.06, 0.72, 0.56], 0.10 + 0.22 * dark); }
        self.inst.clear(); for (i, b) in self.buckets.iter().enumerate() { put(240 + i * 2, &[(self.inst.len() / 8) as f64, (b.len() / 8) as f64]); self.inst.extend_from_slice(b); }
        self.lamps.sort_by(|a, b| a.0.total_cmp(&b.0)); for i in 0..LAMPS { let l = self.lamps.get(i).map_or((v(0.0, -999.0, 0.0), 0.0), |l| (l.1, l.2)); put(300 + i * 4, &[l.0.x, l.0.y, l.0.z, l.1]); }
        // rails and boost pads
        let mut n = 0; for r in self.world.rails.iter() { let k = (r.id % RAIL_SLOTS) as usize; if self.rail_sent[k] == r.id && r.s < es + 330.0 && r.s + r.l > es - 6.0 && n < 12 { let p = r.a - eye; put(345 + n * 5, &[k as f64, p.x, p.y, p.z, self.rail_n[k] as f64]); n += 1; } } put(344, &[n as f64]);
        self.fx.write(eye, &mut self.dust); self.fx.write_trail(eye, &mut self.trail); pose(&self.seen, clock, &mut self.bones);
        if self.cloth.kind > 0 { let b = &self.bones; let bq = Q { v: v(b[8] as f64, b[9] as f64, b[10] as f64), w: b[11] as f64 }; let bt = v(b[12] as f64, b[13] as f64, b[14] as f64); let at = at + eye; let world = |p: V3| at + q.rot(bq.rot(p) + bt) * 0.01; let half = if self.cloth.kind == 2 { 13.0 } else { 4.2 }; let (x, z) = if self.cloth.kind == 2 { (-12.5, 146.0) } else { (-10.5, 149.0) }; let up = q.rot(bq.rot(v(0.0, 0.0, 1.0))); let back = q.rot(bq.rot(v(-1.0, 0.0, 0.0))); let dt = self.cloth_dt; self.cloth.step(world(v(x, half, z)), world(v(x, -half, z)), back, world(v(-2.0, 0.0, 112.0)), up, sn.s.v, self.clock, dt); }
        self.cloth.write(eye, &mut self.cloth_out);
        let first = self.world.pads.iter().position(|p| p.s > s - 14.0).unwrap_or(0); let some: Vec<Pad> = self.world.pads.iter().skip(first).take(6).filter(|p| p.s < s + 330.0).copied().collect(); let key = (some.first().map_or(0, |p| p.s as i64), some.len()); let mut fresh = 0.0;
        if key != self.pads_key { self.pads_key = key; fresh = 1.0; self.pads.clear(); self.pads_at = some.first().map_or(V3::default(), |p| self.world.spot(p.s, p.d, 0.0)); for p in &some { let at = |i: i32, j: i32| { let q = self.world.spot(p.s + i as f64 * 0.6, p.d + (j - 2) as f64 * 0.8, 0.05) - self.pads_at; [q.x as f32, q.y as f32, q.z as f32, j as f32 / 4.0, i as f32 / 10.0] }; for i in 0..10 { for j in 0..4 { for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 0), (0, 1), (1, 1)] { self.pads.extend(at(i + a, j + b)); } } } } }
        let p = self.pads_at - eye; put(410, &[p.x, p.y, p.z, (self.pads.len() / 5) as f64, fresh]); let sizes = [self.inst.len() / 8, self.dust.len() / 5, self.trail.len() / 4, self.halos.len() / 8, self.events.len() / 4]; put(416, &sizes.map(|x| x as f64)); put(421, &[self.tiles_out.len() as f64 / 6.0, self.line_n as f64, self.line_sent as f64, self.cloth_out.len() as f64 / 8.0, self.drift.ground_new.len().min(15) as f64, self.drift.map_new.len().min(15) as f64, self.hidden.0 as f64, self.hidden.1 as f64, self.tiles.missing as f64]); self.line_sent = self.line_n;
    }

    /// Makes the shape of one rail that the page has not been given yet. Returns its slot, or -1
    pub fn next_rail(&mut self) -> i32 {
        let sent = &self.rail_sent; let Some(r) = self.world.rails.iter().find(|r| r.a.z != 0.0 && sent[(r.id % RAIL_SLOTS) as usize] < r.id && r.s < -self.rider.p.z + 420.0).copied() else { return -1 }; let k = (r.id % RAIL_SLOTS) as usize; self.rail_sent[k] = r.id; let m = &mut self.rail_mesh; m.clear(); let base = r.a;
        let log = r.kind == Kind::Log; let rad = if log { 0.27 } else { 0.085 }; let seg = if matches!(r.kind, Kind::Flat | Kind::Log) { 4 } else { 18 }; let pts: Vec<V3> = (0..=seg).map(|i| r.top(i as f64 / seg as f64) - UP * (rad * if log { 1.0 } else { 0.8 }) - base).collect(); tube(m, &pts, rad, if log { 12 } else { 8 }, if log { 1.0 } else { 0.0 }, if log { 1.0 } else { 0.8 });
        let mut q = 1.0; while q < r.l { let p = r.top(q / r.l); if log { tube(m, &[p - base + v(-0.5, -0.52, 0.0), p - base + v(0.5, -0.52, 0.0)], 0.16, 8, 1.0, 1.0); q += r.l - 2.0; } else { let low = self.world.height(p.x, p.z) - 0.2; tube(m, &[p - base - UP * 0.1, v(p.x + 0.001, low, p.z + 0.001) - base], 0.045, 5, 2.0, 1.0); q += 3.2; } }
        self.rail_n[k] = (m.len() / 7) as u32; k as i32
    }
}
fn tube(m: &mut Vec<f32>, pts: &[V3], rad: f64, sides: usize, mat: f32, squash: f64) {
    let n = pts.len(); let ring = |i: usize| -> Vec<(V3, V3)> { let f = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).unit(); let r = if f.y.abs() > 0.99 { v(1.0, 0.0, 0.0) } else { f.cross(UP).unit() }; let u = r.cross(f); (0..=sides).map(|j| { let (s, c) = (j as f64 / sides as f64 * TAU).sin_cos(); (pts[i] + r * (c * rad) + u * (s * rad * squash), (r * c + u * s).unit()) }).collect() };
    let mut put = |p: V3, q: V3, k: f32| m.extend([p.x as f32, p.y as f32, p.z as f32, q.x as f32, q.y as f32, q.z as f32, k]); let mut a = ring(0); let ends = (a.clone(), ring(n - 1)); for i in 1..n { let b = ring(i); for j in 0..sides { for (p, q) in [a[j], a[j + 1], b[j], b[j], a[j + 1], b[j + 1]] { put(p, q, mat); } } a = b; }
    let cap = if mat == 1.0 { 3.0 } else { mat }; for (e, f) in [(&ends.0, (pts[0] - pts[1]).unit()), (&ends.1, (pts[n - 1] - pts[n - 2]).unit())] { for j in 1..sides - 1 { put(e[0].0, f, cap); put(e[j].0, f, cap); put(e[j + 1].0, f, cap); } }
}

// ---------------------------------------------------------------- the door between the page and the engine. The page is single-threaded, so one game is all there ever is
struct Only(UnsafeCell<Option<Game>>); unsafe impl Sync for Only {} static GAME: Only = Only(UnsafeCell::new(None));
#[allow(clippy::mut_from_ref)] fn game() -> &'static mut Game { unsafe { (*GAME.0.get()).get_or_insert_with(Game::new) } }
fn mode(m: u32) -> Mode { match m { 1 => Mode::Endless, 2 => Mode::Jam, 3 => Mode::Free, 4 => Mode::Peak, 5 => Mode::Big, _ => Mode::Run } }
#[no_mangle] pub extern "C" fn start(m: u32, seed: u32) { game().start(mode(m), seed) }
/// Let the bot ride a real game: for pictures and tests
#[no_mangle] pub extern "C" fn robot(on: u32) { game().robot = on > 0 }
#[no_mangle] pub extern "C" fn place(s: f64) { game().place(s) }
#[no_mangle] pub extern "C" fn frame(dt: f64, x: f64, y: f64, jump: u32, grab: u32, aspect: f64, ui: u32, calm: u32, detail: f64) { let g = game(); g.keys = Keys { x, y, jump: jump > 0, grab: grab > 0 }; g.frame(dt, aspect, ui as u8, calm > 0, detail) }
/// Builds the mountain ahead, a little at a time. 1 when a slab is waiting to be picked up, 0 when there is nothing left to do, 2 when there is more
#[no_mangle] pub extern "C" fn work(units: i32) -> u32 {
    let g = game(); if g.world.mode == Mode::Peak { let mut left = units; while left > 0 && g.tiles.done.is_none() { let w = g.tiles.work(&g.world.peak); if w == 0 { return 0; } left -= w; } return if g.tiles.done.is_some() { 1 } else { 2 }; }
    let s = -g.rider.p.z; let more = g.build.work(&mut g.world, s, units); if g.build.waiting() { 1 } else if more { 2 } else { 0 }
}
#[no_mangle] pub extern "C" fn made() -> u32 { let g = game(); if g.world.mode == Mode::Peak { g.tiles.done.unwrap_or(0) as u32 } else { game().build.made() as u32 } }
#[no_mangle] pub extern "C" fn taken() { let g = game(); if g.world.mode == Mode::Peak { g.tiles.taken() } else { g.build.taken() } }
/// Time of day for the next mountain, or -1 to let the mountain decide
#[no_mangle] pub extern "C" fn hour(h: f64) { game().world.ask_hour = h }
/// Seconds on the clock. 0 for no clock
#[no_mangle] pub extern "C" fn clock(s: f64) { let g = game(); g.timed = s > 0.0; g.time_left = s }
/// 0 nothing, 1 scarf, 2 cape
#[no_mangle] pub extern "C" fn wear(kind: u32) { let g = game(); g.cloth.kind = kind as u8; g.cloth.reset() }
#[no_mangle] pub extern "C" fn photo(turn: f64, tilt: f64, far: f64, side: f64) { game().photo = (turn, tilt.clamp(-0.12, 1.45), far.clamp(1.6, 40.0), side) }
/// Look behind you while riding
#[no_mangle] pub extern "C" fn look_back(on: u32) { game().rig.look_back = on > 0 }
/// Turn the hidden-land test off, to see what it saves
#[no_mangle] pub extern "C" fn cull(on: u32) { game().horizon.on = on > 0 }
/// Where on this mountain the slope lets go, in metres from the top. Below 0 for never
#[no_mangle] pub extern "C" fn slab(at: f64) { game().slide.at = if at < 0.0 { 1e9 } else { at } }
#[no_mangle] pub extern "C" fn next_rail() -> i32 { game().next_rail() }
#[no_mangle] pub extern "C" fn rail_size() -> u32 { (game().rail_mesh.len() / 7) as u32 }
/// Where things are in memory: 0 numbers, 1 bones, 2 placed shapes, 3 snow in the air, 4 track, 5 glows, 6 events, 7 slab corners, 8 slab paint, 9 rail, 10 pads, 11 tiles to draw, 12 a new tile, 13 soft ground, 14 tracks and shadows, 15 the whole line ridden, 16 scarf or cape
#[no_mangle] pub extern "C" fn at(what: u32) -> *const u8 { let g = game(); match what { 0 => g.out.as_ptr() as _, 1 => g.bones.as_ptr() as _, 2 => g.inst.as_ptr() as _, 3 => g.dust.as_ptr() as _, 4 => g.trail.as_ptr() as _, 5 => g.halos.as_ptr() as _, 6 => g.events.as_ptr() as _, 7 => g.build.verts.as_ptr() as _, 8 => g.build.paint.as_ptr(), 9 => g.rail_mesh.as_ptr() as _, 10 => g.pads.as_ptr() as _, 11 => g.tiles_out.as_ptr() as _, 12 => g.tiles.verts.as_ptr() as _, 13 => g.drift.ground.as_ptr() as _, 14 => g.drift.map.as_ptr() as _, 15 => g.line.as_ptr() as _, _ => g.cloth_out.as_ptr() as _ } }
