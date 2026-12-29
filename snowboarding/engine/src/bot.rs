//! A rider that steers itself: it is what you see behind the menu, and it tests every new mountain.
use crate::math::*;
use crate::rider::*;
use crate::world::*;

pub fn drive(w: &World, r: &Rider) -> Keys {
    if w.mode == Mode::Peak { return backcountry(w, r); }
    let s = -r.p.z; let sp = r.v.len(); let mut keys = Keys::default();
    match r.state {
        State::Ride => {
            let a = 9.0 + sp * 0.5; let next = w.kickers.iter().find(|k| !k.lead && k.s > s - 1.0 && k.s < s + 70.0); let rail = w.rails.iter().find(|k| k.s > s - 1.0 && k.s < s + 60.0);
            let mut d = if let Some(l) = w.slalom_line(s + a) { l } else if let (Some(k), true) = (rail, r.tricks % 3 == 1) { k.d } else if let Some(k) = next { k.d } else if let Some(k) = rail { k.d } else { 6.0 * ((s + a) / 26.0).sin() };
            let i = ((s - START) / LONG).floor() as i64; for q in i..=i + 1 { let k = q.rem_euclid(SLABS as i64) as usize; if w.slab_of[k] == q { for t in w.slab_props[k].iter() { let ts = -t.p.z; let td = t.p.x - w.course(ts); if t.r > 0.0 && t.kind != shape::SNOWMAN && ts > s && ts < s + a * 1.6 && (td - d).abs() < t.r + 1.7 { d = td + if d > td { 1.0 } else { -1.0 } * (t.r + 2.1); } } } }
            keys.x = ((w.course(s + a) + d - r.p.x).atan2(a) - r.h).clamp(-1.0, 1.0) * 2.4; keys.x = keys.x.clamp(-1.0, 1.0); if keys.x.abs() < 0.04 { keys.x = 0.0; } keys.jump = w.kickers.iter().any(|k| !k.lead && k.s > s - 0.2 && k.s < s + 11.0 && (k.d - (r.p.x - w.course(s))).abs() < k.w);
            keys.grab = r.flow > 0.75;
        }
        State::Air if w.mode == Mode::Big => {                                             // big jumps: pick a trick that fits and stop turning in time
            let i = r.tricks as usize % 6; let (spin, flip) = ([4.0, 0.0, 6.0, 2.0, 8.0, 0.0][i] * PI, [0.0, 1.0, 0.0, 1.0, 0.0, 2.0][i] * TAU); let up = r.p.y - w.height(r.p.x, r.p.z); if r.v.y > 6.0 || r.spin != 0.0 || r.flip != 0.0 { if r.spin.abs() + r.w[0].abs() / 3.6 < spin && up > 1.0 { keys.x = 1.0; } if r.flip.abs() + r.w[1].abs() / 4.4 < flip && up > 1.0 { keys.y = -1.0; } } keys.grab = i % 2 == 1 && up > 4.0 && r.air > 0.3;
        }
        State::Air => { let go = r.air < 0.62; let i = r.tricks % 5; keys.x = if go && i != 3 { if i % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 }; keys.y = if go && i >= 3 && r.big() { -1.0 } else { 0.0 }; keys.grab = r.air > 0.2 && r.air < 0.9 && i != 4; }
        _ => {}
    }
    keys
}

/// Down the open mountain: look along a fan of ways, avoid trees and big drops, swing from side to side, and end up at the helicopter
fn backcountry(w: &World, r: &Rider) -> Keys {
    let mut keys = Keys::default(); let pk = &w.peak; let s = -r.p.z; match r.state {
        State::Perch => keys.jump = true,
        State::Ride => {
            let sp = r.v.len(); let home = (pk.home.x - r.p.x).atan2(-(pk.home.z - r.p.z)); let m = pk.normal(r.p.x, r.p.z, 26.0); let fall = m.x.atan2(-m.z); let late = ease(900.0, 2100.0, s).max(1.0 - ease(5.0, 9.0, sp)); let sway = if r.flee { 0.0 } else { 0.55 * (r.time * 1.25).sin() * (1.0 - late * 0.6) * ease(9.0, 17.0, sp) }; let want = wrap(fall + wrap(home - fall) * mix(0.25, 0.95, late)) + sway; let look = 14.0 + sp * 1.7; let mut best = (f64::MAX, 0.0); let trees: Vec<(V3, f64)> = { let (ci, cj) = crate::peak::Peak::cell_of(r.p.x, r.p.z); let mut t = vec![]; for a in -2..=2 { for b in -2..=2 { if let Some(c) = pk.cells.get(&(ci + a, cj + b)) { t.extend(c.props.iter().filter(|t| t.r > 0.0 && t.kind != shape::SNOWMAN && (t.p - r.p).flat().len() < look + 4.0).map(|t| ((t.p - r.p).flat(), t.r))); } } } t };
            for i in -11i32..=11 { let a = want + i as f64 * 0.12; let d = heading(a); let mut cost = (i as f64 * 0.12).abs() * 0.8 + wrap(a - r.h).abs() * 0.5; let mut y = r.p.y; let mut t = 4.0; while t < look { let q = r.p + d * t; let h = w.height(q.x, q.z); if y - h > 6.0 { cost += 1.6 * (1.0 - t / look) + 0.4; } y = h; t += 4.0; }
                for &(q, wide) in trees.iter() { let along = q.dot(d); if along < 0.5 || along > look { continue; } let off = (q - d * along).len() - wide; if off < 2.4 { cost += (2.4 - off.max(0.0)) * 2.6 * (1.15 - along / look); } } if cost < best.0 { best = (cost, a); } }
            keys.x = (wrap(best.1 - r.h) * 3.2).clamp(-1.0, 1.0); if keys.x.abs() < 0.05 { keys.x = 0.0; } let wood = pk.forest(r.p.x, r.p.z); keys.y = if sp < 6.0 || r.flee { 1.0 } else if sp > 27.0 - 8.0 * wood { -0.6 } else { 0.0 };
        }
        State::Air => { let up = r.p.y - w.height(r.p.x, r.p.z); if r.air < 0.7 && up > 4.5 && !r.first { keys.x = if r.tricks % 2 == 0 { 1.0 } else { -1.0 }; } keys.grab = up > 3.0 && r.air > 0.2; }
        _ => {}
    }
    keys
}
