//! The mountain. It is made a little ahead of the rider and forgotten behind, so it can go on for ever. Metres; downhill is -z, and `s` is metres down.
use crate::math::*;
use crate::peak::Peak;
use crate::sky;
use std::collections::VecDeque;

pub const END: f64 = 2840.0;                                     // where The Run finishes, at the front door
pub const ROW: f64 = 0.75;
pub const ROWS: usize = 64;                                      // one slab of snow is 64 rows
pub const LONG: f64 = ROW * ROWS as f64;
pub const COLS: usize = 95;
pub const START: f64 = -48.0;
pub const SLABS: usize = 12;                                     // slabs kept at once
const RING: usize = 2048;
const BIN: f64 = 32.0;

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Mode { Run, Endless, Jam, Free, Peak, Big }

#[derive(Clone, Copy, Default)]
pub struct Row { pub x: f64, pub w: f64, pub y: f64, pub quiet: f64, pub open: f64, pub gully: f64, pub walls: f64 }
#[derive(Clone, Copy, Default, Debug)]
pub struct Kicker { pub s: f64, pub d: f64, pub w: f64, pub l: f64, pub h: f64, pub t: f64, pub lead: bool }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Flat, Rainbow, Kink, Log }
#[derive(Clone, Copy, Debug)]
pub struct Rail { pub id: u32, pub s: f64, pub d: f64, pub l: f64, pub kind: Kind, pub h: f64, pub a: V3, pub b: V3 }
#[derive(Clone, Copy, Debug)]
pub struct Bolt { pub s: f64, pub p: V3, pub got: bool }
#[derive(Clone, Copy, Debug)]
pub struct Pad { pub s: f64, pub d: f64 }
#[derive(Clone, Copy, Debug)]
pub struct Prop { pub kind: u8, pub p: V3, pub yaw: f64, pub pitch: f64, pub scale: f64, pub long: f64, pub tint: f64, pub r: f64, pub h: f64, pub near: bool }
pub struct Lift { pub s0: f64, pub side: f64, pub tops: Vec<V3> }

/// The order of the shapes in props.mesh
pub mod shape { pub const PINE: [u8; 3] = [0, 3, 6]; pub const LARCH: u8 = 9; pub const ROCK: [u8; 3] = [10, 11, 12]; pub const ROCK_FAR: u8 = 13; pub const CABIN: u8 = 14; pub const PYLON: u8 = 15; pub const CHAIR: u8 = 16; pub const LAMP: u8 = 17; pub const FENCE: u8 = 18; pub const SNOWMAN: u8 = 19; pub const ARCH: u8 = 20; pub const FLAG_R: u8 = 21; pub const FLAG_B: u8 = 22; pub const CABLE: u8 = 23; pub const GROOMER: u8 = 24; pub const COUNT: usize = 25; pub const HELI: u8 = 26; pub const ROTOR: u8 = 27; pub const TAIL: u8 = 28; }

impl Rail {
    pub fn top(&self, u: f64) -> V3 {
        let u = u.clamp(0.0, 1.0); let mut p = self.a.lerp(self.b, u);
        p.y += match self.kind { Kind::Rainbow => self.l * 0.085 * (PI * u).sin(), Kind::Kink => 0.55 * ease(0.22, 0.5, u) * (1.0 - ease(0.72, 1.0, u)), _ => 0.0 }; p
    }
    pub fn way(&self, u: f64) -> V3 { (self.top((u + 0.02).min(1.0)) - self.top((u - 0.02).max(0.0))).unit() }
}

const LAT_N: usize = 4096;
pub struct World {
    pub peak: Peak, pub mode: Mode, seed: u32, lat: Vec<f64>, rng: Rng,
    rows: Vec<Row>, made: i64,                                   // rows made so far, one per metre
    pub kickers: VecDeque<Kicker>, pub rails: VecDeque<Rail>, pub bolts: VecDeque<Bolt>, pub pads: VecDeque<Pad>, pub stickers: Vec<(f64, V3)>,
    pub decor: VecDeque<Prop>, pub lifts: VecDeque<Lift>, slalom: VecDeque<(f64, f64, f64)>, // decor: things placed by hand. slalom: stretches of trees on the trail (from, to, how wild)
    bins: Vec<[u8; 14]>, binned: Vec<i64>, kick_ring: Vec<Kicker>, kick_n: usize,
    cliffs: VecDeque<(f64, f64)>, plan: VecDeque<(f64, f64, f64, f64)>, planned: f64, last: u8, next_lift: f64, sections: u32, width: f64, rail_ids: u32,
    pub ask_hour: f64, pub slab_props: Vec<Vec<Prop>>, pub slab_of: Vec<i64>, phase: [f64; 2],
}

// The Run, set by hand: metres down, metres right of the middle, length
const RUN_CLIFFS: [(f64, f64); 3] = [(500.0, 4.5), (1060.0, 5.5), (1930.0, 6.0)];
const RUN_RAILS: [(f64, f64, f64, Kind); 11] = [(250.0, -3.5, 18.0, Kind::Flat), (600.0, -6.0, 16.0, Kind::Rainbow), (600.0, 6.0, 20.0, Kind::Kink), (880.0, 4.0, 14.0, Kind::Log), (1180.0, 0.0, 40.0, Kind::Flat), (1480.0, -5.0, 18.0, Kind::Flat), (1512.0, -5.0, 18.0, Kind::Kink), (2050.0, 0.0, 24.0, Kind::Rainbow), (2050.0, -7.0, 16.0, Kind::Log), (2050.0, 7.0, 16.0, Kind::Log), (2470.0, 0.0, 30.0, Kind::Flat)];
const RUN_KICKERS: [[f64; 6]; 20] = [[130., 0., 3.4, 8., 1.2, 0.], [330., 0., 4.4, 11., 2., 9.], [600., 0., 3., 10., 1.9, 0.], [760., 0., 5., 13., 2.8, 14.], [880., -4., 3.2, 9., 1.7, 0.], [1290., -5., 3., 9., 1.6, 0.], [1290., 5., 3., 9., 1.6, 0.], [1380., -7., 3., 9., 1.7, 0.], [1380., 0., 3.2, 11., 2.4, 0.], [1380., 7., 3., 9., 1.7, 0.], [1640., 0., 5.4, 14., 3., 16.], [1760., 0., 4., 7., 1., 0.], [1802., 0., 4., 7., 1., 0.], [1844., 0., 4., 7., 1.1, 0.], [2160., -4., 3.4, 10., 2., 0.], [2160., 5., 3.4, 10., 2., 0.], [2350., 0., 6., 14., 3.1, 18.], [2470., -7., 3., 10., 1.8, 0.], [2470., 7., 3., 10., 1.8, 0.], [2590., 0., 7.5, 17., 4.2, 0.]];
const RUN_PADS: [(f64, f64); 15] = [(45., 0.), (420., -5.), (420., 5.), (715., 0.), (1010., -4.), (1010., 4.), (1130., 0.), (1590., 0.), (1880., 0.), (1990., -7.), (1990., 7.), (2300., -3.), (2300., 3.), (2540., 0.), (2556., 0.)];
const RUN_BOLTS: [(f64, f64, f64); 25] = [(196., -3., 1.1), (204., 0., 1.1), (212., 3., 1.1), (262., 5., 1.1), (516., 0., 6.8), (640., -6., 1.1), (640., 6., 1.1), (900., -4., 7.2), (1074., 0., 7.8), (1200., -7., 1.1), (1215., 7., 1.1), (1305., -5., 7.), (1305., 5., 7.), (1450., -5., 1.1), (1560., 6., 1.1), (1780., 0., 6.), (1822., 0., 2.4), (1946., 0., 9.6), (2090., -7., 1.1), (2090., 7., 1.1), (2178., -4., 6.9), (2178., 5., 6.9), (2440., 0., 1.1), (2490., -7., 5.8), (2490., 7., 5.8)];
const RUN_STICKERS: [(f64, f64, f64); 8] = [(352., 0., 6.8), (607., -6., 3.2), (785., 0., 11.), (965., -17., 1.2), (1214., 0., 2.2), (1665., 0., 11.2), (2262., 17., 1.2), (2622., 0., 15.4)];

impl World {
    pub fn new() -> World {
        let mut seed: u32 = 7;                                   // the same bumps as always: The Run keeps its shape
        let mut lat = vec![0.0; LAT_N]; for l in lat.iter_mut() { seed = (seed ^ (seed >> 15)).wrapping_mul(1 | seed).wrapping_add(0x6D2B79F5); *l = ((seed ^ (seed >> 14)) as f64) / 4294967296.0 * 2.0 - 1.0; }
        World { peak: Peak::new(&lat), mode: Mode::Run, seed: 0, lat, rng: Rng(1), rows: vec![Row::default(); RING], made: START as i64 - 40, kickers: VecDeque::new(), rails: VecDeque::new(), bolts: VecDeque::new(), pads: VecDeque::new(), stickers: vec![], decor: VecDeque::new(), lifts: VecDeque::new(), slalom: VecDeque::new(),
            bins: vec![[255; 14]; 128], binned: vec![i64::MIN; 128], kick_ring: vec![Kicker::default(); 240], kick_n: 0, cliffs: VecDeque::new(), plan: VecDeque::new(), planned: 0.0, last: 99, next_lift: 0.0, sections: 0, width: 18.0, rail_ids: 0, ask_hour: -1.0, slab_props: (0..SLABS).map(|_| Vec::with_capacity(220)).collect(), slab_of: vec![i64::MIN; SLABS], phase: [0.0, 1.3] }
    }
    pub fn endless(&self) -> bool { self.mode != Mode::Run }
    /// Time of day at a place on the mountain
    pub fn hour(&self, s: f64) -> f64 { let s = s.max(0.0); match self.mode { Mode::Run => 1.86 + 2.14 * ease(120.0, 1750.0, s), Mode::Endless => 0.12 + s / 1050.0, Mode::Jam => 4.0, Mode::Free => 0.95 + s / 2300.0, Mode::Peak => self.peak.hour, Mode::Big => 3.0 + s / 2600.0 } }
    pub fn storm(&self, s: f64) -> f64 { if self.mode != Mode::Endless { return 0.0; } let q = (s - 2300.0).rem_euclid(4100.0); if s < 2300.0 { 0.0 } else { ease(0.0, 160.0, q) * (1.0 - ease(520.0, 760.0, q)) } }
    pub fn sun(&self, s: f64) -> V3 { sky::light(self.hour(s)) }

    pub fn reset(&mut self, mode: Mode, seed: u32) {
        self.mode = mode; if mode == Mode::Peak { self.peak.make(seed, self.ask_hour); } self.seed = seed; self.rng = Rng(seed ^ 0x9E37_79B9); self.made = START as i64 - 40; self.kickers.clear(); self.rails.clear(); self.bolts.clear(); self.pads.clear(); self.stickers.clear(); self.decor.clear(); self.lifts.clear(); self.slalom.clear(); self.cliffs.clear(); self.plan.clear();
        self.binned.fill(i64::MIN); self.kick_n = 0; self.last = 99; self.sections = 0; self.width = 18.0; self.rail_ids = 0; self.slab_of.fill(i64::MIN); self.planned = 40.0; self.next_lift = if mode == Mode::Free { 60.0 } else { 520.0 };
        self.phase = if mode == Mode::Run { [0.0, 1.3] } else { [self.rng.range(0.0, TAU), self.rng.range(0.0, TAU)] };
        if mode == Mode::Peak { self.planned = f64::INFINITY; self.next_lift = f64::INFINITY; } else if mode == Mode::Run { self.plan_run(); self.planned = f64::INFINITY; self.next_lift = f64::INFINITY; self.extend(560.0); } else { self.extend(560.0); let y = self.height(self.course(8.0), -8.0); self.decor.push_front(prop(shape::ARCH, v(self.course(8.0), y - 0.1, -8.0), 0.0, 1.0)); }
    }

    // ---------------------------------------------------------- the shape of the snow
    fn lat(&self, i: i64, j: i64) -> f64 { self.lat[((i * 71 + j * 193) & 4095) as usize] }
    fn noise(&self, x: f64, y: f64) -> f64 { let (i, j) = (x.floor(), y.floor()); let (u, w) = (x - i, y - j); let (i, j) = (i as i64, j as i64); let (a, b) = (u * u * (3.0 - 2.0 * u), w * w * (3.0 - 2.0 * w)); mix(mix(self.lat(i, j), self.lat(i + 1, j), a), mix(self.lat(i, j + 1), self.lat(i + 1, j + 1), a), b) }
    pub fn row(&self, s: f64) -> Row {
        let s = s.clamp(START - 38.0, (self.made - 2) as f64); let i = s.floor(); let f = s - i; let i = i as i64; let (a, b) = (&self.rows[(i & 2047) as usize], &self.rows[((i + 1) & 2047) as usize]);
        Row { x: mix(a.x, b.x, f), w: mix(a.w, b.w, f), y: mix(a.y, b.y, f), quiet: mix(a.quiet, b.quiet, f), open: mix(a.open, b.open, f), gully: mix(a.gully, b.gully, f), walls: mix(a.walls, b.walls, f) }
    }
    pub fn course(&self, s: f64) -> f64 { if self.mode == Mode::Peak { 0.0 } else { self.row(s).x } }
    pub fn half(&self, s: f64) -> f64 { self.row(s).w }
    pub fn height(&self, x: f64, z: f64) -> f64 { if self.mode == Mode::Peak { return self.peak.height(x, z); } let s = -z; let r = self.row(s); self.height_in(&r, x, s) }
    #[inline]
    pub fn height_in(&self, r: &Row, x: f64, s: f64) -> f64 {
        let d = x - r.x; let a = d.abs(); let off = (a - r.w).max(0.0); let edge = ease(0.0, 9.0, off);
        let mut y = r.y + off * off / (off + 14.0) * 0.62 * mix(0.35, 1.0, r.open) * r.walls;
        let live = r.open * mix(r.quiet, 1.0, edge);
        if live > 0.0 {
            let roll = ease(0.55, 0.9, (s / 71.0 + 2.0).sin());
            y += (self.noise(x * 0.045, s * 0.045) * 0.8 + self.noise(x * 0.11 + 9.0, s * 0.11) * mix(0.06, 0.34, edge) + if roll > 0.0 { 0.42 * (s / 7.5).sin() * roll * (1.0 - r.gully) } else { 0.0 }) * live;   // drifts, and stretches of rollers
        }
        if r.gully > 0.0 { let k = (a / r.w).min(1.0); y += r.gully * 3.9 * k * k * k.sqrt(); }
        let b = ((s / BIN).floor() as i64 & 127) as usize;
        for &i in self.bins[b].iter() {
            if i == 255 { break; } let k = &self.kick_ring[i as usize]; let past = s - k.s; if past <= -k.l || past > k.t + 13.0 { continue; }
            let e = 1.0 - ease(k.w, k.w + if k.lead { 0.5 } else { 1.1 }, (d - k.d).abs()); if e <= 0.0 { continue; }
            y += k.h * e * if past < 0.0 { if k.lead { ease(-k.l, -1.0, past) } else { let q = past / k.l + 1.0; q * q } } else if k.t > 0.0 { (1.0 - 0.3 * ease(0.02, 0.8, past)) * (1.0 - ease(k.t, k.t + 13.0, past)) } else { 1.0 - ease(0.02, 0.55, past) };
        }
        y
    }
    pub fn normal(&self, x: f64, z: f64) -> V3 { let e = 0.45; v(self.height(x - e, z) - self.height(x + e, z), 2.0 * e, self.height(x, z - e) - self.height(x, z + e)).unit() }
    pub fn spot(&self, s: f64, d: f64, up: f64) -> V3 { let x = self.course(s) + d; v(x, self.height(x, -s) + up, -s) }
    pub fn slalom_line(&self, s: f64) -> Option<f64> { self.slalom.iter().find(|t| s > t.0 - 12.0 && s < t.1 + 6.0).map(|t| line(s, t.2)) }
    pub fn cliff_near(&self, s: f64) -> Option<(f64, f64)> { self.cliffs.iter().copied().find(|c| s > c.0 - 6.0 && s < c.0 + 8.0) }
    pub fn kickers_near(&self, s: f64) -> impl Iterator<Item = &Kicker> { let b = ((s / BIN).floor() as i64 & 127) as usize; self.bins[b].iter().take_while(|&&i| i != 255).map(move |&i| &self.kick_ring[i as usize]) }

    fn kick(&mut self, s: f64, d: f64, w: f64, l: f64, h: f64, t: f64, lead: bool) {
        let k = Kicker { s: (s / ROW).round() * ROW, d, w, l, h, t, lead }; let i = self.kick_n % 240; self.kick_n += 1; self.kick_ring[i] = k;
        for b in ((k.s - k.l) / BIN).floor() as i64..=((k.s + k.t + 13.0) / BIN).floor() as i64 { let q = (b & 127) as usize; if self.binned[q] != b { self.binned[q] = b; self.bins[q] = [255; 14]; } if let Some(e) = self.bins[q].iter().position(|&x| x == 255) { if e < 13 { self.bins[q][e] = i as u8; } } }
        self.kickers.push_back(k);
    }
    fn rail(&mut self, s: f64, d: f64, l: f64, kind: Kind) { let h = if kind == Kind::Log { 0.66 } else { 0.74 }; self.kick(s - 0.75, d, 1.05, 16.0, h * 0.95, 0.0, true); self.rail_ids += 1; self.rails.push_back(Rail { id: self.rail_ids, s, d, l, kind, h, a: V3::default(), b: V3::default() }); }

    // ---------------------------------------------------------- making more of it
    pub fn made_to(&self) -> f64 { (self.made - 1) as f64 }
    pub fn extend(&mut self, to: f64) {
        while self.planned < to + 420.0 { self.section(); }
        let from = self.made; if (to as i64) <= from { return; }
        for i in from..=to as i64 { let r = self.make_row(i as f64); self.rows[(i & 2047) as usize] = r; self.made = i + 1; }
        let done = (self.made - 40) as f64; let old = from as f64 - 40.0;
        // things that sit on the snow can only find their height once it is there
        for i in 0..self.rails.len() { let r = self.rails[i]; if r.s + r.l <= done && r.s + r.l > old { let (a, b) = (self.spot(r.s, r.d, r.h), self.spot(r.s + r.l, r.d, r.h)); self.rails[i].a = a; self.rails[i].b = b; } }
        for i in 0..self.bolts.len() { let b = self.bolts[i]; if b.s <= done && b.s > old && b.p.z == 0.0 { self.bolts[i].p = self.spot(b.s, b.p.x, b.p.y); } }
        for i in 0..self.stickers.len() { let (s, p) = self.stickers[i]; if s <= done && s > old { self.stickers[i].1 = self.spot(s, p.x, p.y); } }
        for i in 0..self.decor.len() { let p = self.decor[i]; let s = -p.p.z; if s <= done && s > old && p.h < 0.0 { let q = self.spot(s, p.p.x, p.p.y); self.decor[i].p = q; self.decor[i].h = -p.h; } }
        while self.next_lift + 60.0 < done - 330.0 { self.lift(); }
    }
    fn make_row(&mut self, s: f64) -> Row {
        let run = !self.endless(); let ph = self.phase;
        let mut x = ease(0.0, 160.0, s) * (20.0 * (s / 190.0 + ph[0]).sin() + 9.0 * (s / 88.0 + ph[1]).sin()); if run { x *= 1.0 - ease(END - 330.0, END - 130.0, s); } else { x -= ease(0.0, 160.0, s) * 0.0; }
        let mut w = 17.0 + 3.0 * (s / 47.0).sin(); let mut gully = 0.0; let mut walls = 1.0;
        if !run { let (a, b, g, wl) = self.plan_at(s); w = a + (s / 47.0).sin() * 1.6; gully = g; walls = wl; let _ = b; }
        let mut quiet: f64 = 1.0; let mut hush = |a: f64, l: f64| { quiet = quiet.min(1.0 - ease(-16.0, -4.0, s - a) * (1.0 - ease(4.0, 16.0, s - a - l))); };
        for k in self.kickers.iter() { if (k.s - s).abs() < 90.0 && !k.lead { hush(k.s - k.l, k.l + k.t); } } for r in self.rails.iter() { if (r.s - s).abs() < 90.0 { hush(r.s, r.l); } } for c in self.cliffs.iter() { if (c.0 - s).abs() < 90.0 { hush(c.0 - 14.0, 34.0); } }
        let mut k = 0.30 + 0.055 * (s / 83.0).sin(); for &(c, h) in self.cliffs.iter() { k += -0.13 * ease(c - 46.0, c - 18.0, s) * (1.0 - ease(c - 2.0, c, s)) + if s > c && s <= c + 2.0 { h / 2.0 } else { 0.0 } + 0.20 * ease(c + 2.0, c + 5.0, s) * (1.0 - ease(c + 34.0, c + 70.0, s)); }
        let last = if s <= START - 40.0 + 0.5 { 0.0 } else { self.rows[((s as i64 - 1) & 2047) as usize].y };
        let fall = if s < 1.0 { 0.0 } else { ease(-4.0, 30.0, s) * k * if run { 1.0 - ease(END - 130.0, END - 20.0, s) } else { 1.0 } };
        Row { x, w, y: last - fall, quiet, open: if run { 1.0 - ease(END - 70.0, END - 20.0, s) } else { 1.0 }, gully, walls }
    }

    fn plan_run(&mut self) {
        self.cliffs.extend(RUN_CLIFFS); let mut ks: Vec<([f64; 6], Option<usize>)> = RUN_KICKERS.iter().map(|k| (*k, None)).collect(); for (i, r) in RUN_RAILS.iter().enumerate() { ks.push(([r.0, 0., 0., 0., 0., 0.], Some(i))); } ks.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        for (k, r) in ks { match r { None => self.kick(k[0], k[1], k[2], k[3], k[4], k[5], false), Some(i) => { let r = RUN_RAILS[i]; self.rail(r.0, r.1, r.2, r.3); } } }
        self.pads.extend(RUN_PADS.iter().map(|p| Pad { s: p.0, d: p.1 })); self.bolts.extend(RUN_BOLTS.iter().map(|b| Bolt { s: b.0, p: v(b.1, b.2, 0.0), got: false })); self.stickers = RUN_STICKERS.iter().map(|t| (t.0, v(t.1, t.2, 0.0))).collect();
        use shape::*; let mut put = |kind: u8, s: f64, d: f64, yaw: f64, scale: f64, r: f64| self.decor.push_back(Prop { r, h: -5.0, ..prop(kind, v(d, -0.15, -s), yaw, scale) });
        for &(s, d) in &[(26.0, -26.0), (690.0, 28.0), (1236.0, -29.0), (1262.0, 30.0), (1700.0, -30.0), (2212.0, 29.0), (2236.0, -30.0)] { put(CABIN, s, d, if d < 0.0 { PI / 2.0 - 0.25 } else { -PI / 2.0 + 0.25 }, 1.0, 4.2); put(LAMP, s + 7.0, d * 0.76, if d < 0.0 { 0.0 } else { PI }, 1.1, 0.25); put(LAMP, s - 8.0, d * 0.76, if d < 0.0 { 0.0 } else { PI }, 1.1, 0.25); }
        for &(s, d) in &[(178.0, 9.0), (468.0, -11.0), (840.0, 11.0), (1145.0, -10.0), (1700.0, 8.0), (2130.0, -11.0), (2410.0, 10.0)] { put(SNOWMAN, s, d, -0.3 * sign(d), 1.0, 0.75); }
        for i in 0..11 { for sd in [-1.0, 1.0] { put(LAMP, 2650.0 + i as f64 * 19.0, sd * 12.5, if sd < 0.0 { 0.0 } else { PI }, 1.15, 0.25); } }
        for i in 0..14 { put(FENCE, 1218.0 + i as f64 * 4.0, 22.5, 0.0, 1.0, 0.0); put(FENCE, 1218.0 + i as f64 * 4.0, -22.5, PI, 1.0, 0.0); }
        for i in 0..8 { let s = 1755.0 + i as f64 * 14.0; put(if i % 2 == 0 { FLAG_R } else { FLAG_B }, s, 8.5, 0.4, 1.0, 0.0); put(if i % 2 == 0 { FLAG_B } else { FLAG_R }, s, -9.2, 0.4, 1.0, 0.0); }
        put(GROOMER, 316.0, -23.0, 0.5, 1.1, 2.6); put(GROOMER, 2030.0, 24.0, -0.35, 1.1, 2.6); put(ARCH, 8.0, 0.0, 0.0, 1.0, 0.0);
        self.next_lift = f64::INFINITY; for &(s, n, sd) in &[(330.0, 9, 1.0), (1330.0, 8, -1.0), (1960.0, 7, -1.0)] { self.lifts.push_back(Lift { s0: s, side: sd, tops: vec![V3::default(); n] }); }
    }

    // ------------------------------------------------ stretches of the endless mountain. Each entry in `plan` is where it starts, how wide, half-pipe or not, how high the sides are
    fn plan_at(&self, s: f64) -> (f64, f64, f64, f64) {
        let mut a = (18.0, 0.0, 0.0, 1.0); for &(from, w, g, wl) in self.plan.iter() { if s < from - 24.0 { break; } let t = ease(from - 24.0, from + 24.0, s); a = (mix(a.0, w, t), 0.0, mix(a.2, g, t), mix(a.3, wl, t)); } a
    }
    fn arc(&mut self, s: f64, d: f64, h: f64, speed: f64, slope: f64, n: usize) { for i in 0..n { let t = 0.30 + i as f64 * 0.24; let up = h + speed * slope * t - 6.3 * t * t; self.bolts.push_back(Bolt { s: s + speed * t, p: v(d, (up + 0.30 * speed * t + 0.9).max(1.2), 0.0), got: false }); } }
    fn put(&mut self, kind: u8, s: f64, d: f64, yaw: f64, scale: f64, r: f64) { self.decor.push_back(Prop { r, h: -5.0, ..prop(kind, v(d, -0.15, -s), yaw, scale) }); }
    fn section(&mut self) {
        let mut g = self.rng.clone(); let s0 = self.planned; let hard = (s0 / 5000.0).min(1.0); let first = self.sections == 0; self.sections += 1;
        let pool: &[u8] = match self.mode { Mode::Big => &[6, 6, 6, 0], Mode::Jam => &[1, 1, 3, 1, 1, 4, 1, 5], _ => &[0, 1, 2, 3, 4, 5, 1, 2] };
        let mut kind = if first { if self.mode == Mode::Jam { 1 } else if self.mode == Mode::Big { 6 } else { 0 } } else { pool[g.pick(pool.len())] }; if !first && kind == self.last && kind != 1 && kind != 6 { kind = pool[g.pick(pool.len())]; } self.last = kind;
        let bolt = |s: f64, d: f64, h: f64| Bolt { s, p: v(d, h, 0.0), got: false }; use shape::*;
        let (len, w, gully, walls) = match kind {
            0 => {                                                                         // open slope: big turns, lines of bolts to carve along, snowmen
                let l = g.range(210.0, 290.0); let (a, p) = (g.range(6.0, 9.5), g.range(0.0, 6.0)); let mut s = s0 + 30.0; while s < s0 + l * 0.52 { self.bolts.push_back(bolt(s, a * ((s - s0) / 24.0 + p).sin(), 1.1)); s += 13.0; }
                let k = s0 + l - 72.0; let h = g.range(1.7, 2.5); let d = g.range(-4.0, 4.0); self.kick(k, d, 4.2, 10.5, h, 0.0, false); self.arc(k, d, h, 23.0, 2.0 * h / 10.5 - 0.3, 3);
                for _ in 0..1 + g.pick(2) { let d = g.side() * g.range(6.0, 13.0); let s = g.range(s0 + 20.0, s0 + l * 0.6); self.put(SNOWMAN, s, d, 0.0, g.range(0.85, 1.15), 0.75); }
                if hard > 0.15 { for _ in 0..2 + (hard * 4.0) as usize { let s = g.range(s0 + 20.0, s0 + l - 100.0); let d = g.side() * g.range(3.0, 15.0); let k = g.range(0.8, 1.5); self.put(ROCK[g.pick(3)], s, d, g.range(0.0, 6.0), k, 0.95 * k); } }
                self.pads.push_back(Pad { s: s0 + l * 0.6, d: g.range(-6.0, 6.0) }); (l, g.range(20.0, 24.0), 0.0, 0.8)
            }
            1 => {                                                                         // terrain park
                let n = if self.mode == Mode::Jam { 4 } else { 3 }; let gap = if self.mode == Mode::Jam { 92.0 } else { 104.0 }; let mut s = s0 + 48.0; let mut was = 9;
                for _ in 0..n {
                    let mut e = g.pick(6); if e == was { e = (e + 1) % 6; } was = e;
                    match e {
                        0 => { let h = g.range(2.8, 3.7); let t = g.range(14.0, 18.0); self.kick(s, 0.0, 5.4, 14.0, h, t, false); self.arc(s, 0.0, h, 26.0, 2.0 * h / 14.0 - 0.3, 4); }
                        1 => { for d in [-7.0, 0.0, 7.0] { let h = if d == 0.0 { 2.4 } else { 1.7 }; self.kick(s, d, 3.0, if d == 0.0 { 11.0 } else { 9.0 }, h, 0.0, false); } let d = [-7.0, 7.0, 0.0][g.pick(3)]; self.arc(s, d, 1.8, 24.0, 0.1, 3); }
                        2 => { self.rail(s, -5.5, g.range(16.0, 22.0), [Kind::Flat, Kind::Rainbow][g.pick(2)]); self.rail(s, 5.5, g.range(16.0, 22.0), [Kind::Kink, Kind::Flat][g.pick(2)]); self.kick(s, 0.0, 2.9, 9.5, 1.9, 0.0, false); self.bolts.push_back(bolt(s + 34.0, -5.5, 1.1)); self.bolts.push_back(bolt(s + 34.0, 5.5, 1.1)); }
                        3 => { let d = g.side() * g.range(0.0, 4.0); self.rail(s - 8.0, d, 20.0, Kind::Flat); self.rail(s + 30.0, d, 18.0, Kind::Kink); self.bolts.push_back(bolt(s + 21.0, d, 1.6)); self.bolts.push_back(bolt(s + 56.0, d, 1.6)); }
                        4 => { let d = g.side() * 4.0; self.kick(s, d, 3.4, 10.0, 2.0, 0.0, false); self.arc(s, d, 2.0, 24.0, 0.1, 3); self.rail(s, -d, 15.0, Kind::Log); }
                        _ => { for i in 0..3 { self.kick(s - 22.0 + i as f64 * 30.0, 0.0, 4.2, 7.5, 1.1, 0.0, false); self.bolts.push_back(bolt(s - 6.0 + i as f64 * 30.0, 0.0, 3.4)); } }
                    }
                    for sd in [-1.0, 1.0] { self.put(LAMP, s - 4.0, sd * 14.6, if sd < 0.0 { 0.0 } else { PI }, 1.25, 0.25); self.put(if g.f() < 0.5 { FLAG_R } else { FLAG_B }, s - 15.0, sd * 9.6, 0.4, 1.0, 0.0); }
                    s += gap;
                }
                self.pads.push_back(Pad { s: s0 + 6.0, d: g.range(-4.0, 4.0) }); (n as f64 * gap + 10.0, 17.0, 0.0, 1.0)
            }
            2 => {                                                                         // through the trees: a clear line winds between them, marked with bolts
                let l = g.range(220.0, 300.0); let p = g.range(0.0, 6.0); let mut s = s0 + 26.0; while s < s0 + l - 20.0 { self.bolts.push_back(bolt(s, line(s, p), 1.1)); s += 21.0; } self.slalom.push_back((s0 + 22.0, s0 + l - 26.0, p)); (l, 15.5, 0.0, 0.85)
            }
            3 => {                                                                         // half-pipe
                let l = g.range(210.0, 280.0); let mut s = s0 + 40.0; let mut i = 0; while s < s0 + l - 50.0 { let d = if i % 2 == 0 { 9.6 } else { -9.6 }; self.bolts.push_back(bolt(s, d, 1.2)); if i % 3 == 2 { self.bolts.push_back(bolt(s + 7.0, d * 1.05, 2.6)); } s += 24.0; i += 1; }
                self.pads.push_back(Pad { s: s0 + 14.0, d: 0.0 }); let k = s0 + l - 34.0; self.kick(k, 0.0, 3.6, 10.0, 2.1, 0.0, false); self.arc(k, 0.0, 2.1, 25.0, 0.12, 3); (l, 11.5, 1.0, 1.15)
            }
            4 => {                                                                         // cliff
                let c = (s0 + 84.0).round(); let h = g.range(4.5, 6.0 + 2.0 * hard); self.cliffs.push_back((c, h)); let d = g.range(-6.0, 6.0); self.pads.push_back(Pad { s: c - 56.0, d }); self.arc(c, d * 0.6, 0.0, 26.0, -0.1, 4); for sd in [-1.0, 1.0] { self.put(ROCK[1], c - 1.0, sd * 16.0, g.range(0.0, 6.0), 2.3, 2.0); self.put(ROCK[0], c + 5.0, sd * 18.5, g.range(0.0, 6.0), 3.0, 2.6); self.put(FLAG_R, c - 3.0, sd * 12.0, 0.3, 1.0, 0.0); }
                (230.0, 18.0, 0.0, 1.0)
            }
            6 => {                                                                         // big air: one huge ramp, then a long steep landing
                let (l, h) = (g.range(34.0, 40.0), g.range(9.5, 12.5)); let k = s0 + 150.0; self.kick(k, 0.0, 7.0, l, h, 24.0, false); self.cliffs.push_back(((k + 46.0).round(), g.range(4.0, 7.0))); self.arc(k, 0.0, h, 33.0, 2.0 * h / l - 0.3, 6); for d in [30.0, 62.0, 92.0] { self.pads.push_back(Pad { s: s0 + d, d: 0.0 }); }
                for i in 0..7 { for sd in [-1.0, 1.0] { self.put(LAMP, k - 60.0 + i as f64 * 26.0, sd * 15.5, if sd < 0.0 { 0.0 } else { PI }, 1.5, 0.25); self.put(if i % 2 == 0 { FLAG_R } else { FLAG_B }, k - l + i as f64 * 6.0, sd * 9.4, 0.4, 1.4, 0.0); } } (390.0, 18.0, 0.0, 1.05)
            }
            _ => {                                                                         // a little village: cabins, lamps and a long rail down the street
                let l = 230.0; for i in 0..3 { for sd in [-1.0, 1.0] { let s = s0 + 48.0 + i as f64 * 58.0 + g.range(-8.0, 8.0) + sd * 9.0; self.put(CABIN, s, sd * g.range(25.0, 29.0), -sd * (PI / 2.0 - g.range(-0.3, 0.45)), g.range(0.95, 1.15), 4.3); } }
                for i in 0..9 { for sd in [-1.0, 1.0] { self.put(LAMP, s0 + 24.0 + i as f64 * 22.0, sd * 13.8, if sd < 0.0 { 0.0 } else { PI }, 1.15, 0.25); } } for i in 0..12 { let s = s0 + 60.0 + i as f64 * 4.0; self.put(FENCE, s, 19.0, 0.0, 1.0, 0.0); self.put(FENCE, s + 60.0, -19.0, PI, 1.0, 0.0); }
                self.rail(s0 + 66.0, 0.0, 34.0, Kind::Flat); self.bolts.push_back(bolt(s0 + 84.0, 0.0, 1.9)); let d = g.side() * 6.0; self.kick(s0 + 150.0, d, 3.4, 10.0, 2.0, 0.0, false); self.arc(s0 + 150.0, d, 2.0, 24.0, 0.1, 3); self.put(SNOWMAN, s0 + 130.0, -d, 0.0, 1.1, 0.75); if g.f() < 0.6 { let sd = g.side(); self.put(GROOMER, s0 + 24.0, sd * 21.0, -0.3 * sd, 1.1, 2.6); } (l, 16.0, 0.0, 0.7)
            }
        };
        self.plan.push_back((s0, w, gully, walls)); self.planned = s0 + len; self.rng = g; self.width = w;
    }
    fn lift(&mut self) { let mut g = self.rng.clone(); let n = 7 + g.pick(3); self.lifts.push_back(Lift { s0: self.next_lift, side: g.side(), tops: vec![V3::default(); n] }); self.next_lift += n as f64 * 42.0 + g.range(260.0, 620.0); self.rng = g; }

    // ---------------------------------------------------------- one slab's worth of trees, rocks and other things
    pub fn fill(&mut self, i: i64) {
        let slot = i.rem_euclid(SLABS as i64) as usize; if self.slab_of[slot] == i { return; } self.slab_of[slot] = i; let (a, b) = (START + i as f64 * LONG, START + (i + 1) as f64 * LONG);
        let mut out = std::mem::take(&mut self.slab_props[slot]); out.clear(); let mut g = Rng(self.seed.wrapping_mul(31).wrapping_add(i as u32).wrapping_mul(0x9E37_79B1)); for _ in 0..3 { g.f(); }
        for p in self.decor.iter() { let s = -p.p.z; if s >= a && s < b { out.push(*p); } }
        let hand = out.len(); let run = !self.endless(); let clear = |x: f64, z: f64, out: &[Prop], more: f64| out[..hand].iter().all(|q| q.scale * q.r.max(if q.kind == shape::GROOMER { 3.0 } else { 0.0 }) + more < ((q.p.x - x).powi(2) + (q.p.z - z).powi(2)).sqrt());
        let mut s = a; while s < b {                                                       // thick forest up the sides, a few strays near the edge
            s += 0.40; let side = g.side(); let u = g.f(); let r = self.row(s); let off = r.w + 2.5 + r.gully * 3.0 + if u < 0.12 { u * 20.0 } else { 4.0 + (u - 0.12) * 78.0 }; let x = r.x + side * off; let z = -s; let near = off < r.w + 6.0; let h = mix(5.5, 12.0, g.f()) * if near { 0.72 } else { 1.0 }; let (k, yaw, tint) = (g.f(), g.range(0.0, TAU), g.f());
            if run && s > END - 40.0 && off < 34.0 || self.stickers.iter().any(|t| (t.1.x - x).hypot(-t.0 - z) < 7.0) || !clear(x, z, &out, 2.6) || self.lifts.iter().any(|l| (off * side - l.side * (r.w + 13.0)).abs() < 4.2 && s > l.s0 - 6.0 && s < l.s0 + l.tops.len() as f64 * 42.0 - 30.0) { continue; }
            let kind = if k < 0.42 { shape::PINE[0] } else if k < 0.66 { shape::PINE[1] } else if k < 0.96 { shape::PINE[2] } else { shape::LARCH }; out.push(Prop { r: 0.2 + h * 0.028, h: h * 0.75, tint, ..prop(kind, v(x, self.height(x, z) - 0.25, z), yaw, h) });
        }
        for &(from, to, p) in self.slalom.iter() { if to < a || from > b { continue; } let mut s = a.max(from); while s < b.min(to) { let r = self.row(s); let d = g.range(-r.w, r.w); let h = g.range(5.0, 9.0); let (yaw, tint) = (g.range(0.0, TAU), g.f()); if (d - line(s, p)).abs() > 4.6 && !self.kickers_near(s).any(|k| (k.s - s).abs() < 40.0) { let x = r.x + d; out.push(Prop { r: 0.2 + h * 0.028, h: h * 0.75, tint, ..prop(shape::PINE[g.pick(3)], v(x, self.height(x, -s) - 0.25, -s), yaw, h) }); } s += mix(7.5, 4.6, (s / 5000.0).min(1.0)); } }
        for _ in 0..6 { let s = g.range(a, b); let r = self.row(s); let d = g.side() * (r.w + g.range(3.0, 40.0)); let x = r.x + d; let k = g.range(0.5, 2.3); let (yaw, tint) = (g.range(0.0, TAU), g.f()); if clear(x, -s, &out, k + 1.0) && !(run && s > END - 60.0) { out.push(Prop { r: k * 0.9, h: k * 0.9, tint, ..prop(shape::ROCK[g.pick(3)], v(x, self.height(x, -s) - 0.2 * k, -s), yaw, k) }); } }
        for l in 0..self.lifts.len() { let (s0, sd, n) = (self.lifts[l].s0, self.lifts[l].side, self.lifts[l].tops.len()); for j in 0..n { let s = s0 + j as f64 * 42.0; if s >= a && s < b { let r = self.row(s); let x = r.x + sd * (r.w + 13.0); let y = self.height(x, -s); let ahead = self.course(s + 21.0) - self.course(s - 21.0); let yaw = -(ahead / 42.0).atan(); self.lifts[l].tops[j] = v(x, y + 10.55, -s); out.push(Prop { r: 0.5, h: 9.0, ..prop(shape::PYLON, v(x, y, -s), yaw, 1.0) }); } } }
        self.slab_props[slot] = out;
    }
    pub fn forget(&mut self, s: f64) {
        let old = s - 110.0; while self.kickers.front().is_some_and(|k| k.s + k.t + 20.0 < old) { self.kickers.pop_front(); } while self.rails.front().is_some_and(|k| k.s + k.l < old) { self.rails.pop_front(); } while self.bolts.front().is_some_and(|k| k.s < old - 60.0) { self.bolts.pop_front(); } while self.pads.front().is_some_and(|k| k.s < old) { self.pads.pop_front(); } while self.decor.front().is_some_and(|k| -k.p.z < old - 80.0) { self.decor.pop_front(); }
        while self.cliffs.front().is_some_and(|k| k.0 < old - 40.0) { self.cliffs.pop_front(); } while self.slalom.front().is_some_and(|k| k.1 < old) { self.slalom.pop_front(); } while self.lifts.front().is_some_and(|l| l.s0 + l.tops.len() as f64 * 42.0 < old) { self.lifts.pop_front(); } while self.plan.len() > 2 && self.plan[1].0 < old - 60.0 { self.plan.pop_front(); }
    }
}
fn line(s: f64, p: f64) -> f64 { 6.8 * (s / 27.0 + p).sin() + 2.2 * (s / 11.0 + p * 2.0).sin() }
pub fn prop(kind: u8, p: V3, yaw: f64, scale: f64) -> Prop { Prop { kind, p, yaw, pitch: 0.0, scale, long: 1.0, tint: 0.5, r: 0.0, h: 3.0, near: false } }
