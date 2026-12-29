//! The open mountain as square tiles in six sizes. Near ones are fine, far ones are coarse, and each blends into the next so nobody sees it change.
//! Tiles are made only when they are needed: what the camera sees comes first, and what a ridge hides waits.
use crate::math::*;
use crate::peak::*;
use std::collections::HashMap;

pub const Q: usize = 32; pub const V: usize = Q + 1; pub const LEVELS: usize = 6; pub const SMALL: f64 = 32.0; pub const SLOTS: usize = 420; pub const REACH: f64 = 4.7;
pub fn size(l: u8) -> f64 { SMALL * (1u32 << l) as f64 }
type Key = (u8, i32, i32);
#[derive(Clone, Copy, Default)]
pub struct Tile { pub key: Key, pub low: f64, pub high: f64, pub y: f64, pub used: u32, pub ready: bool }
pub struct Tiles { pub tiles: Vec<Tile>, map: HashMap<Key, usize>, free: Vec<usize>, pub draw: Vec<usize>, wish: Vec<(f64, Key)>, now: u32, job: Option<(Key, usize)>, h: Vec<f64>, sun: Vec<f64>, pub verts: Vec<f32>, pub done: Option<usize>, pub missing: usize }
pub struct Eye<'a> { pub p: V3, pub see: &'a dyn Fn(V3, V3) -> bool, pub hid: &'a dyn Fn(V3, V3) -> bool }
const W: usize = V + 4;                                          // two extra rows all round, for the slopes at the edges

impl Tiles {
    pub fn new() -> Tiles { Tiles { tiles: vec![Tile::default(); SLOTS], map: HashMap::new(), free: (0..SLOTS).rev().collect(), draw: vec![], wish: vec![], now: 0, job: None, h: vec![0.0; W * W], sun: vec![0.0; 81], verts: vec![0.0; V * V * 4], done: None, missing: 0 } }
    pub fn reset(&mut self) { self.map.clear(); self.free = (0..SLOTS).rev().collect(); self.draw.clear(); self.wish.clear(); self.job = None; self.done = None; self.tiles.iter_mut().for_each(|t| *t = Tile::default()); }
    fn box_of(&self, k: Key, pk: &Peak) -> (V3, V3) { let s = size(k.0); let (x, z) = (k.1 as f64 * s, k.2 as f64 * s); let (lo, hi) = match self.map.get(&k) { Some(&i) if self.tiles[i].ready => (self.tiles[i].low, self.tiles[i].high), _ => { let y = pk.rough(x + s / 2.0, z + s / 2.0); (y - s * 0.7 - 20.0, y + s * 0.7 + 20.0) } }; (v(x, lo, z), v(x + s, hi, z + s)) }
    /// Decide what to draw and what to make next
    pub fn choose(&mut self, pk: &Peak, e: &Eye) {
        self.now += 1; self.draw.clear(); self.wish.clear(); self.missing = 0; let top = LEVELS as u8 - 1; let s = size(top); let (cx, cz) = ((e.p.x / s).floor() as i32, (e.p.z / s).floor() as i32); for j in cz - 4..=cz + 4 { for i in cx - 4..=cx + 4 { self.visit((top, i, j), pk, e); } }
        self.wish.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    fn ready(&self, k: Key) -> bool { self.map.get(&k).is_some_and(|&i| self.tiles[i].ready) }
    fn visit(&mut self, k: Key, pk: &Peak, e: &Eye) {
        let (lo, hi) = self.box_of(k, pk); let near = v((lo.x - e.p.x).max(0.0).max(e.p.x - hi.x), (lo.y - e.p.y).max(0.0).max(e.p.y - hi.y), (lo.z - e.p.z).max(0.0).max(e.p.z - hi.z)); let d = near.len(); if d > 5200.0 { return; }
        let seen = (e.see)(lo, hi); let hid = seen && k.0 < LEVELS as u8 - 1 && (e.hid)(lo, hi); let rank = d / size(k.0) + if !seen { 60.0 } else if hid { 30.0 } else { 0.0 };                                                  // in view first; behind a ridge or behind us, later
        if let Some(&i) = self.map.get(&k) { self.tiles[i].used = self.now; } if !self.ready(k) { if d < 700.0 || seen { self.wish.push((rank - 40.0 * (k.0 == LEVELS as u8 - 1) as u8 as f64, k)); } if seen { self.missing += 1; } if k.0 == LEVELS as u8 - 1 { return; } }
        if k.0 > 0 && d < REACH * size(k.0 - 1) && (seen || d < 200.0) && !hid {
            let kids = [(k.0 - 1, k.1 * 2, k.2 * 2), (k.0 - 1, k.1 * 2 + 1, k.2 * 2), (k.0 - 1, k.1 * 2, k.2 * 2 + 1), (k.0 - 1, k.1 * 2 + 1, k.2 * 2 + 1)]; let mut all = true;
            for c in kids { if let Some(&i) = self.map.get(&c) { self.tiles[i].used = self.now; } if !self.ready(c) { let (l, h) = self.box_of(c, pk); if (e.see)(l, h) { all = false; let q = v((l.x - e.p.x).max(0.0).max(e.p.x - h.x), 0.0, (l.z - e.p.z).max(0.0).max(e.p.z - h.z)).len(); self.wish.push((q / size(c.0), c)); } } }
            if all { for c in kids { self.visit(c, pk, e); } return; }                      // the corner you can't see never holds up the ones you can
        }
        if self.ready(k) && seen && !hid { self.draw.push(self.map[&k]); }
    }
    /// Make the most wanted tile. Returns how much work it was
    pub fn work(&mut self, pk: &Peak) -> i32 {
        if self.done.is_some() { return 0; } let (key, slot) = match self.job { Some(j) => j, None => {
            let Some(&(_, key)) = self.wish.iter().find(|w| !self.map.contains_key(&w.1)) else { return 0 }; let slot = match self.free.pop() { Some(s) => s, None => { let now = self.now; let Some((i, _)) = self.tiles.iter().enumerate().filter(|(_, t)| t.ready && t.used + 20 < now).min_by_key(|(_, t)| t.used) else { return 0 }; let old = self.tiles[i].key; self.map.remove(&old); i } };
            self.map.insert(key, slot); self.tiles[slot] = Tile { key, used: self.now, ..Default::default() }; self.fill(key, pk); self.job = Some((key, slot)); return 30; } };
        // second half: shade and pack
        let s = size(key.0); let c = s / Q as f64; let (x0, z0) = (key.1 as f64 * s, key.2 as f64 * s); let l = crate::sky::light(pk.hour); let flat = l.flat().len().max(1e-3); let (ux, uz, up) = (l.x / flat, l.z / flat, l.y / flat); let h = &self.h; let at = |i: usize, j: usize| h[(j + 2) * W + i + 2];
        for b in 0..9 { for a in 0..9 { let (x, z) = (x0 + a as f64 * s / 8.0, z0 + b as f64 * s / 8.0); let y = at(a * 4, b * 4) + 1.5; let mut lit: f64 = 1.0; let mut r = 14.0 + c; for _ in 0..9 { let over = pk.rough(x + ux * r, z + uz * r) - (y + up * r); lit = lit.min(1.0 - ease(-0.045 * r, 0.03 * r + 0.5, over)); if lit <= 0.0 { break; } r *= 1.55; } self.sun[b * 9 + a] = lit; } }                       // is the sun behind a ridge from here
        let y0 = at(Q / 2, Q / 2); let (mut lo, mut hi) = (f64::MAX, f64::MIN); let slope = |i: usize, j: usize, k: usize| -> V3 { let i0 = i as isize + 2; let j0 = j as isize + 2; let g = |a: isize, b: isize| h[(b.clamp(0, W as isize - 1) as usize) * W + a.clamp(0, W as isize - 1) as usize]; let k = k as isize; v(g(i0 - k, j0) - g(i0 + k, j0), 2.0 * c * k as f64, g(i0, j0 - k) - g(i0, j0 + k)).unit() };
        for j in 0..V { for i in 0..V {
            let y = at(i, j); lo = lo.min(y); hi = hi.max(y); let (oi, oj) = (i & 1, j & 1); let yc = match (oi, oj) { (0, 0) => y, (1, 0) => (at(i - 1, j) + at(i + 1, j)) / 2.0, (0, 1) => (at(i, j - 1) + at(i, j + 1)) / 2.0, _ => (at(i + 1, j - 1) + at(i - 1, j + 1)) / 2.0 };                       // where the next coarser tile has the ground
            let n = slope(i, j, 1); let m = slope(i & !1, j & !1, 2); let m2 = if oi + oj > 0 { (m + slope((i + 1) & !1, (j + 1) & !1, 2)).unit() } else { m }; let (x, z) = (x0 + i as f64 * c, z0 + j as f64 * c); let wood = pk.forest(x, z); let q = (j * V + i) * 4;
            let (fa, fb) = (i as f64 / 4.0, j as f64 / 4.0); let (ia, ib) = ((fa as usize).min(7), (fb as usize).min(7)); let (ta, tb) = (fa - ia as f64, fb - ib as f64); let sn = &self.sun; let lit = mix(mix(sn[ib * 9 + ia], sn[ib * 9 + ia + 1], ta), mix(sn[(ib + 1) * 9 + ia], sn[(ib + 1) * 9 + ia + 1], ta), tb);
            let pack = |a: f64, b: f64, c: f64, d: f64| f32::from_bits(u32::from_le_bytes([(a * 126.0) as i8 as u8, (b * 126.0) as i8 as u8, (c * 126.0) as i8 as u8, (d * 126.0) as i8 as u8])); self.verts[q] = (y - y0) as f32; self.verts[q + 1] = (yc - y0) as f32; self.verts[q + 2] = pack(n.x, n.y, n.z, lit); self.verts[q + 3] = pack(m2.x, m2.y, m2.z, wood.min(1.0));
        } }
        let t = &mut self.tiles[slot]; t.low = lo; t.high = hi; t.y = y0; self.job = None; self.done = Some(slot); 45
    }
    fn fill(&mut self, k: Key, pk: &Peak) { let s = size(k.0); let c = s / Q as f64; let (x0, z0) = (k.1 as f64 * s, k.2 as f64 * s); for j in 0..W { for i in 0..W { self.h[j * W + i] = pk.height(x0 + (i as f64 - 2.0) * c, z0 + (j as f64 - 2.0) * c); } } }
    pub fn taken(&mut self) { if let Some(i) = self.done.take() { self.tiles[i].ready = true; } }
}
