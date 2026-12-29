//! Turns the mountain into slabs the graphics chip can draw: a grid of snow, plus a painted layer with tree shadows, groomed lines and blue dye.
//! It works in tiny steps, a few per frame, so there is never a hitch.
use crate::math::*;
use crate::world::*;

pub const PW: usize = 512; pub const PH: usize = 192; pub const TEXEL: f64 = 0.25; pub const MIPS: usize = 6;
pub const XY: f64 = 240.0;                                       // corner places are stored as whole numbers, 240 to a metre
pub const VIEW: f64 = 430.0;

#[derive(Clone, Copy, Default)]
pub struct Slab { pub i: i64, pub ready: bool, pub o: V3 }
#[derive(PartialEq, Clone, Copy, Debug)]
enum Stage { Idle, Plan, Fill, Rows, Paint, Shade, Mips, Done }

pub struct Builder {
    pub slabs: Vec<Slab>, stage: Stage, i: i64, n: usize, heights: Vec<f64>, across: [f64; COLS], mids: [Row; ROWS + 3], pub verts: Vec<i16>, pub paint: Vec<u8>, centre: [f64; PH + 1], casts: Vec<Prop>,
}
pub fn mip_at(l: usize) -> usize { let mut at = 0; for k in 0..l { at += (PW >> k) * (PH >> k) * 4; } at }

impl Builder {
    pub fn new() -> Builder {
        let mut across = [0.0; COLS]; for (j, u) in across.iter_mut().enumerate() { let k = j as f64 - (COLS as f64 - 1.0) / 2.0; let a = k.abs(); *u = sign(k) * if a <= 22.0 { a * 0.5 } else if a <= 32.0 { 11.0 + (a - 22.0) * 0.9 } else { 20.0 + (a - 32.0) * 1.5 + (a - 32.0) * (a - 32.0) * 0.30 }; }
        Builder { slabs: vec![Slab { i: i64::MIN, ..Default::default() }; SLABS], stage: Stage::Idle, i: 0, n: 0, heights: vec![0.0; (ROWS + 3) * COLS], across, mids: [Row::default(); ROWS + 3], verts: vec![0; (ROWS + 1) * COLS * 6], paint: vec![0; mip_at(MIPS)], centre: [0.0; PH + 1], casts: Vec::with_capacity(700) }
    }
    pub fn reset(&mut self) { self.slabs.iter_mut().for_each(|s| { s.i = i64::MIN; s.ready = false; }); self.stage = Stage::Idle; }
    pub fn slot(i: i64) -> usize { i.rem_euclid(SLABS as i64) as usize }
    pub fn stage_name(&self) -> String { format!("{:?}", self.stage) }
    pub fn waiting(&self) -> bool { self.stage == Stage::Done }
    pub fn made(&self) -> usize { Builder::slot(self.i) }
    pub fn taken(&mut self) { let k = Builder::slot(self.i); self.slabs[k].ready = true; self.stage = Stage::Idle; }
    /// Does up to `units` small steps. True while there is still something to do before the view is full
    pub fn work(&mut self, w: &mut World, s: f64, mut units: i32) -> bool {
        while units > 0 {
            match self.stage {
                Stage::Done => return true,
                Stage::Idle => {
                    let a = (((s - 26.0 - START) / LONG).floor() as i64).max(0); let mut b = ((s + VIEW - START) / LONG).floor() as i64; if !w.endless() { b = b.min(((END + 330.0 - START) / LONG) as i64); }
                    let Some(i) = (a..=b.min(a + SLABS as i64 - 1)).find(|&i| self.slabs[Builder::slot(i)].i != i) else { return false };
                    self.i = i; self.stage = Stage::Plan; units -= 1;
                }
                // each of these is a few tenths of a millisecond, so they get a frame to themselves
                Stage::Plan => { let to = START + (self.i + 2) as f64 * LONG + 60.0; let near = (w.made_to() + 14.0).min(to); w.extend(near); units -= 24; if near >= to { self.stage = Stage::Fill; self.n = 0; } }
                Stage::Fill => { w.fill(self.i - 1 + self.n as i64); self.n += 1; units -= 40; if self.n == 3 {
                    let i = self.i; self.casts.clear(); for q in i - 1..=i + 1 { if q >= 0 { self.casts.extend(w.slab_props[Builder::slot(q)].iter()); } }
                    let mid = START + (i as f64 + 0.5) * LONG; let r = w.row(mid); let k = Builder::slot(i); self.slabs[k] = Slab { i, ready: false, o: v((r.x / 16.0).round() * 16.0, r.y, -(START + i as f64 * LONG)) }; self.n = 0; self.stage = Stage::Rows; }
                }
                Stage::Rows => { self.row(w); units -= 1; self.n += 1; if self.n == ROWS + 3 { self.corners(); self.n = 0; self.stage = Stage::Paint; for r in 0..=PH { self.centre[r] = w.course(self.s0() + (r as f64 + 0.5) * TEXEL); } units -= 8; } }
                Stage::Paint => { self.base(w); units -= 1; self.n += 1; if self.n == PH { self.n = 0; self.stage = Stage::Shade; } }
                Stage::Shade => { if self.n < self.casts.len() { let p = self.casts[self.n]; let n = self.cast(w, &p); self.n += 1; units -= 1 + n as i32 / 350; } else { self.n = 1; self.stage = Stage::Mips; } }
                Stage::Mips => { self.mip(self.n); self.n += 1; units -= 8; if self.n == MIPS { self.stage = Stage::Done; } }
            }
        }
        true
    }
    fn s0(&self) -> f64 { START + self.i as f64 * LONG }
    fn row(&mut self, w: &World) { let n = self.n; let s = self.s0() + (n as f64 - 1.0) * ROW; let r = w.row(s); self.mids[n] = r; for j in 0..COLS { self.heights[n * COLS + j] = w.height_in(&r, r.x + self.across[j], s); } }
    fn corners(&mut self) {
        let o = self.slabs[Builder::slot(self.i)].o; let (h, u) = (&self.heights, &self.across);
        for n in 1..=ROWS + 1 { for j in 0..COLS {
            let (a, b) = (j.saturating_sub(1), (j + 1).min(COLS - 1)); let m = &self.mids[n]; let hx = (h[n * COLS + b] - h[n * COLS + a]) / (u[b] - u[a]); let hs = (h[(n + 1) * COLS + j] - h[(n - 1) * COLS + j] - hx * (self.mids[n + 1].x - self.mids[n - 1].x)) / (2.0 * ROW);
            let l = 126.0 / (hx * hx + 1.0 + hs * hs).sqrt(); let q = ((n - 1) * COLS + j) * 6; let under = ease(m.w + 6.0, m.w + 26.0, u[j].abs()); let c = &mut self.verts[q..q + 6];
            c[0] = ((m.x + u[j] - o.x) * XY) as i16; c[1] = ((h[n * COLS + j] - o.y) * XY) as i16; c[2] = (-((n - 1) as f64) * ROW * XY) as i16; c[3] = (u[j] * XY) as i16;
            c[4] = i16::from_le_bytes([(-hx * l) as i8 as u8, l as i8 as u8]); c[5] = i16::from_le_bytes([(hs * l) as i8 as u8, (under * 127.0) as i8 as u8]);
        } }
    }
    /// One line of the painted layer. Red: shadow. Green: dye. Blue: groomed. Alpha: how open the snow is to the sky
    fn base(&mut self, w: &World) {
        let s = self.s0() + (self.n as f64 + 0.5) * TEXEL; let r = w.row(s); let line = &mut self.paint[self.n * PW * 4..(self.n + 1) * PW * 4];
        let cliff = w.cliff_near(s).map_or(0.0, |c| if (s - c.0 + 1.6).abs() < 0.2 { 1.0 } else { 0.0 });
        for (c, t) in line.chunks_exact_mut(4).enumerate() { let d = (c as f64 + 0.5) * TEXEL - 64.0; let a = d.abs(); let groom = ((r.w + 0.6 - a) / 2.6).clamp(0.0, 1.0) * (1.0 - r.gully * 0.75); t[0] = 0; t[1] = if cliff > 0.0 && a < r.w && (d * 0.5).rem_euclid(1.0) < 0.62 { 200 } else { 0 }; t[2] = (groom * 255.0) as u8; t[3] = 255; }
        // lines other riders left, so the slope never looks empty
        let mut rut = |d: f64, wide: f64, deep: f64| { let at = (d + 64.0) / TEXEL; let (a, b) = ((at - wide).floor().max(1.0) as usize, (at + wide).ceil().min(PW as f64 - 2.0) as usize); for c in a..=b { let k = (1.0 - ((c as f64 + 0.5 - at).abs() / wide)).clamp(0.0, 1.0) * deep; let t = &mut line[c * 4..c * 4 + 4]; t[2] = (t[2] as f64 * (1.0 - k * 0.9)) as u8; t[3] = (t[3] as f64 * (1.0 - k * 0.42)) as u8; } };
        for i in 0..6 { let q = i as f64; let here = ease(0.15, 0.5, (s / (170.0 + 31.0 * q) + q * 2.1).sin()); if here > 0.0 { let d = r.w * 0.62 * (s / (23.0 + 5.5 * q) + q * 1.7).sin() + 3.0 * (s / 61.0 + q).sin(); let turn = (s / (23.0 + 5.5 * q) + q * 1.7).cos().abs(); rut(d, 1.3 + 1.2 * (1.0 - turn), here * 0.9); } }
        for k in w.kickers_near(s) {
            let past = s - k.s; if past < -k.l || past > k.t + 13.0 { continue; } let lip = past > -0.55 && past < 0.14; let knuckle = k.t > 0.0 && (past - k.t).abs() < 0.18; if past > 0.14 && !knuckle { continue; }
            let (a, b) = ((((k.d - k.w - 0.4 + 64.0) / TEXEL) as usize).max(1), (((k.d + k.w + 0.4 + 64.0) / TEXEL) as usize + 1).min(PW - 1));
            for c in a..b { let e = ((c as f64 + 0.5) * TEXEL - 64.0 - k.d).abs(); let mut q = if lip && e < k.w + 0.1 { 1.0 } else if past < 0.0 && !k.lead { 0.9 * (1.0 - ((e - k.w + 0.1).abs() / 0.24)).clamp(0.0, 1.0) } else { 0.0 }; if knuckle && e < k.w && (e * 0.7).fract() < 0.6 { q = 0.75; }
                if !k.lead && past < -1.2 && past > -k.l * 0.8 { let m = (past + e * 0.9).rem_euclid(3.2); if m < 0.34 && e < k.w * 0.42 { q = f64::max(q, 0.55); } }                       // little arrows up the ramp
                line[c * 4 + 1] = line[c * 4 + 1].max((q * 255.0) as u8); line[c * 4 + 2] = (line[c * 4 + 2] as f64 * 0.75) as u8; }
        }
    }
    /// The shadow of one thing, laid along the slope away from the sun
    fn cast(&mut self, w: &World, p: &Prop) -> usize {
        use shape::*; let s = -p.p.z; let l = w.sun(s); let flat = l.flat().len(); let u = v(-l.x / flat, 0.0, -l.z / flat); let tall = p.kind <= LARCH;
        let (h, base, tip, dark) = match p.kind { 0..=8 => (p.scale, 0.235 * p.scale, 0.0, 0.93), LARCH => (p.scale, 0.05 * p.scale, 0.0, 0.6), 10..=13 => (p.scale * 0.95, p.scale * 0.85, p.scale * 0.35, 0.9), CABIN => (4.6 * p.scale, 4.0 * p.scale, 2.6 * p.scale, 0.9), PYLON => (9.8, 0.32, 0.24, 0.75), LAMP => (3.7 * p.scale, 0.07, 0.07, 0.6), SNOWMAN => (2.2 * p.scale, 0.55 * p.scale, 0.28 * p.scale, 0.85), GROOMER => (2.9 * p.scale, 2.3, 1.6, 0.9), _ => return 0 };
        let rise = (w.height(p.p.x + u.x * 2.0, p.p.z + u.z * 2.0) - w.height(p.p.x, p.p.z)) / 2.0; let long = (h / (l.y / flat + rise).max(0.10)).min(if tall { 17.0 } else { 14.0 }); let soft = |t: f64| 0.16 + t * if tall { 0.85 } else { 0.4 };
        let foot = if tall { 0.055 * p.scale + 0.35 } else { base * 1.12 };                 // a soft dark patch where it meets the snow
        let e = p.p + u * long; if s.max(-e.z) < self.s0() - 9.0 || s.min(-e.z) > self.s0() + LONG + 9.0 { return 0; } let pad = base.max(foot * 1.9) + 0.8; let (z0, z1) = (s.min(-e.z) - pad, s.max(-e.z) + pad); let s0 = self.s0(); let a = (((z0 - s0) / TEXEL).floor().max(0.0)) as usize; let b = (((z1 - s0) / TEXEL).ceil().min(PH as f64)).max(0.0) as usize; let (x0, x1) = (p.p.x.min(e.x) - pad, p.p.x.max(e.x) + pad);
        let mut spent = 0; let wide = base.max(tip) + 0.62 + if tall { 0.45 } else { 0.0 }; let reach = foot * 1.9;
        for r in a..b {
            let c = self.centre[r] - 64.0; let z = -(s0 + (r as f64 + 0.5) * TEXEL) - p.p.z;
            // only the stretch of this line that the shadow can touch
            let (mut x0, mut x1) = (x0, x1); if u.z.abs() > 0.15 { let (m, q) = (p.p.x + z * u.x / u.z, wide / u.z.abs()); let near = if z.abs() < reach { reach } else { 0.0 }; x0 = x0.max((m - q).min(if near > 0.0 { p.p.x - near } else { m })); x1 = x1.min((m + q).max(if near > 0.0 { p.p.x + near } else { m })); }
            let (ca, cb) = ((((x0 - c) / TEXEL).floor().max(1.0)) as usize, (((x1 - c) / TEXEL).ceil().min(PW as f64 - 1.0)).max(0.0) as usize); if ca >= cb { continue; } spent += cb - ca; let line = &mut self.paint[r * PW * 4..(r + 1) * PW * 4];
            for q in ca..cb {
                let x = c + (q as f64 + 0.5) * TEXEL - p.p.x; let t = (x * u.x + z * u.z) / long; let side = (x * u.z - z * u.x).abs(); let at = q * 4;
                if t > -0.35 && t < 1.12 && side < wide - (base - tip) * 0.9 * t.max(0.0) {
                    let tt = t.clamp(0.0, 1.0); let mut half = mix(base, tip, tt); if tall { half *= 0.80 + 0.30 * (1.0 - (tt * 7.0).fract()); } let sf = soft(tt); let across = 1.0 - ((side - half + sf * 0.5) / sf).clamp(0.0, 1.0); let along = if t < 0.0 { 1.0 - ((-t * long) / (base * 0.8 + 0.2)).min(1.0) } else { 1.0 - ((t - 0.9) / 0.22).clamp(0.0, 1.0) };
                    let k = across * across * (3.0 - 2.0 * across) * along * dark * (1.0 - 0.25 * tt); if k > 0.004 { let o = line[at] as f64 / 255.0; line[at] = ((1.0 - (1.0 - o) * (1.0 - k)) * 255.0) as u8; }
                }
                let m = x * x + z * z; if m < reach * reach { let n = 1.0 - m.sqrt() / reach; line[at + 3] = (line[at + 3] as f64 * (1.0 - n * n * 0.75)) as u8; }
            }
        }
        spent
    }
    fn mip(&mut self, l: usize) {
        let (w, h) = (PW >> l, PH >> l); let (a, b) = self.paint.split_at_mut(mip_at(l)); let src = &a[mip_at(l - 1)..]; let sw = w * 2;
        for y in 0..h { for x in 0..w { for c in 0..4 { let i = (y * 2 * sw + x * 2) * 4 + c; b[(y * w + x) * 4 + c] = ((src[i] as u32 + src[i + 4] as u32 + src[i + sw * 4] as u32 + src[i + sw * 4 + 4] as u32 + 2) / 4) as u8; } } }
    }
}
