// The mountain, the physics and the scoring. No drawing in here, so it can be tested on its own. Metres and seconds, downhill is -z.
import { rad, clamp, mix, add, sub, mul, dot, cross, len, unit, lerp3, qa, qm, qv, qbasis, nl } from '../gl.js';
export const END = 2840, ROW = .75, G = 9.8;
const AIR = 12.6;                                                          // a bit heavier in the air: jumps feel snappy instead of floaty
const ease = (a, b, v) => { v = clamp((v - a) / (b - a), 0, 1); return v * v * (3 - 2 * v); };
const LAT = new Float32Array(4096); let seed = 7; const rnd = () => (seed = Math.imul(seed ^ seed >>> 15, 1 | seed) + 0x6D2B79F5 | 0, ((seed ^ seed >>> 14) >>> 0) / 4294967296); for (let i = 0; i < 4096; i++) LAT[i] = rnd() * 2 - 1;
const at = (i, j) => LAT[(i * 71 + j * 193) & 4095];
function noise(x, y) { const i = Math.floor(x), j = Math.floor(y), u = x - i, v = y - j, a = u * u * (3 - 2 * u), b = v * v * (3 - 2 * v); return mix(mix(at(i, j), at(i + 1, j), a), mix(at(i, j + 1), at(i + 1, j + 1), a), b); }

// ---------------------------------------------------------------- what is on the course. s: metres down. d: metres right of the middle
export const CLIFFS = [[500, 4.5], [1060, 5.5], [1930, 6]];                       // where, how high
const rails = [[250, -3.5, 18], [600, -6, 16, 'rainbow'], [600, 6, 20, 'kink'], [880, 4, 14, 'log'], [1180, 0, 40], [1480, -5, 18], [1512, -5, 18, 'kink'], [2050, 0, 24, 'rainbow'], [2050, -7, 16, 'log'], [2050, 7, 16, 'log'], [2470, 0, 30]].map(([s, d, l, kind = 'rail']) => ({ s, d, l, kind, h: kind === 'log' ? .66 : .74 }));
// Jumps: where, how far off the middle, half width, ramp length, lip height, flat top behind the lip. Every rail gets a small ramp of its own
export const KICKERS = [[130, 0, 3.4, 8, 1.2], [330, 0, 4.4, 11, 2, 9], [600, 0, 3, 10, 1.9], [760, 0, 5, 13, 2.8, 14], [880, -4, 3.2, 9, 1.7], [1290, -5, 3, 9, 1.6], [1290, 5, 3, 9, 1.6], [1380, -7, 3, 9, 1.7], [1380, 0, 3.2, 11, 2.4], [1380, 7, 3, 9, 1.7], [1640, 0, 5.4, 14, 3, 16], [1760, 0, 4, 7, 1], [1802, 0, 4, 7, 1], [1844, 0, 4, 7, 1.1], [2160, -4, 3.4, 10, 2], [2160, 5, 3.4, 10, 2], [2350, 0, 6, 14, 3.1, 18], [2470, -7, 3, 10, 1.8], [2470, 7, 3, 10, 1.8], [2590, 0, 7.5, 17, 4.2]]
  .map(([s, d, w, l, h, t = 0]) => ({ s, d, w, l, h, t })).concat(rails.map(r => ({ s: r.s - .75, d: r.d, w: 1.05, l: 16, h: r.h * .95, t: 0, lead: true }))).map(k => ({ ...k, s: Math.round(k.s / ROW) * ROW })).sort((a, b) => a.s - b.s);
export const PADS = [[45, 0], [420, -5], [420, 5], [715, 0], [1010, -4], [1010, 4], [1130, 0], [1590, 0], [1880, 0], [1990, -7], [1990, 7], [2300, -3], [2300, 3], [2540, 0], [2556, 0]].map(([s, d]) => ({ s, d }));

export const course = s => ease(0, 160, s) * (20 * Math.sin(s / 190) + 9 * Math.sin(s / 88 + 1.3)) * (1 - ease(END - 330, END - 130, s));
const QUIET = new Float32Array(END + 400).fill(1); for (const [s, l] of [...rails.map(r => [r.s, r.l]), ...KICKERS.filter(k => !k.lead).map(k => [k.s - k.l, k.l + k.t]), ...CLIFFS.map(([s]) => [s - 14, 34])]) for (let i = Math.max(0, s - 16 | 0); i < s + l + 16; i++) QUIET[i] = Math.min(QUIET[i], 1 - ease(-16, -4, i - s) * (1 - ease(4, 16, i - s - l)));
const DROP = new Float32Array(END + 400); for (let s = 1; s < DROP.length; s++) {
  let k = .30 + .055 * Math.sin(s / 83); for (const [c, h] of CLIFFS) k += -.13 * ease(c - 46, c - 18, s) * (1 - ease(c - 2, c, s)) + (s > c && s <= c + 2 ? h / 2 : 0) + .20 * ease(c + 2, c + 5, s) * (1 - ease(c + 34, c + 70, s));
  DROP[s] = DROP[s - 1] - ease(-4, 30, s) * k * (1 - ease(END - 130, END - 20, s));
}
const table = (T, s) => { s = clamp(s, 0, T.length - 1.01); const i = s | 0; return mix(T[i], T[i + 1], s - i); }, HALF = s => 17 + 3 * Math.sin(s / 47);
export function height(x, z) {
  const s = -z, d = x - course(s), a = Math.abs(d), w = HALF(s), off = Math.max(0, a - w), open = 1 - ease(END - 70, END - 20, s), quiet = mix(table(QUIET, s), 1, ease(0, 9, off));
  let y = table(DROP, s) + off * off / (off + 14) * .62 * mix(.35, 1, open);
  y += (noise(x * .045, s * .045) * .8 + noise(x * .11 + 9, s * .11) * mix(.06, .34, ease(0, 9, off)) + .42 * Math.sin(s / 7.5) * ease(.55, .9, Math.sin(s / 71 + 2))) * open * quiet;       // drifts, and stretches of rollers
  for (const k of KICKERS) {
    if (s <= k.s - k.l) break; const past = s - k.s; if (past > k.t + 13) continue; const e = 1 - ease(k.w, k.w + (k.lead ? .5 : 1.1), Math.abs(d - k.d)); if (!e) continue;
    y += k.h * e * (past < 0 ? k.lead ? ease(-k.l, -1, past) : (past / k.l + 1) ** 2 : k.t ? (1 - .3 * ease(.02, .8, past)) * (1 - ease(k.t, k.t + 13, past)) : 1 - ease(.02, .55, past));
  }
  return y;
}
export const lip = (d, s) => { for (const k of KICKERS) if (Math.abs(d - k.d) < k.w + .3 && s > k.s - k.l && s < k.s + .1) return s > k.s - .8 ? 1 : Math.abs(Math.abs(d - k.d) - k.w) < .5 ? .75 : 0; return 0; };       // blue dye on the takeoffs
export const normal = (x, z, e = .45) => unit([height(x - e, z) - height(x + e, z), 2 * e, height(x, z - e) - height(x, z + e)]), groomed = (d, s) => clamp((HALF(s) + 1 - Math.abs(d)) / 3, 0, 1);
const spot = (s, d, up) => { const x = course(s) + d; return [x, height(x, -s) + up, -s]; };

export const RAILS = rails.map(r => {                                       // a rail is a line from a to b, with a hump or a kink in it
  const a = spot(r.s, r.d, r.h), b = spot(r.s + r.l, r.d, r.h), top = u => { const p = lerp3(a, b, clamp(u, 0, 1)); p[1] += r.kind === 'rainbow' ? r.l * .085 * Math.sin(Math.PI * clamp(u, 0, 1)) : r.kind === 'kink' ? .55 * ease(.22, .5, u) * (1 - ease(.72, 1, u)) : 0; return p; };
  return { ...r, top, way: u => unit(sub(top(Math.min(1, u + .02)), top(Math.max(0, u - .02)))) };
});
export const BOLTS = [[196, -3, 1.1], [204, 0, 1.1], [212, 3, 1.1], [262, 5, 1.1], [516, 0, 6.8], [640, -6, 1.1], [640, 6, 1.1], [900, -4, 7.2], [1074, 0, 7.8], [1200, -7, 1.1], [1215, 7, 1.1], [1305, -5, 7], [1305, 5, 7], [1450, -5, 1.1], [1560, 6, 1.1], [1780, 0, 6], [1822, 0, 2.4], [1946, 0, 9.6], [2090, -7, 1.1], [2090, 7, 1.1], [2178, -4, 6.9], [2178, 5, 6.9], [2440, 0, 1.1], [2490, -7, 5.8], [2490, 7, 5.8]].map(([s, d, h]) => ({ s, p: spot(s, d, h) }));
export const STICKERS = [[352, 0, 6.8], [607, -6, 3.2], [785, 0, 11], [965, -17, 1.2], [1214, 0, 2.2], [1665, 0, 11.2], [2262, 17, 1.2], [2622, 0, 15.4]].map(([s, d, h], i) => ({ s, i, p: spot(s, d, h) }));      // one for each sticker on the board

export const TREES = []; for (let s = -30; s < END + 150; s += .64) {      // thick forest up the sides, a few strays near the edge
  const side = rnd() < .5 ? -1 : 1, u = rnd(), off = HALF(s) + 2.5 + (u < .12 ? u * 20 : 4 + (u - .12) * 78), x = course(s) + side * off, y = height(x, -s), h = mix(5.5, 11.5, rnd()) * (off < HALF(s) + 6 ? .72 : 1);
  if (s > END - 40 && off < 34 || STICKERS.some(t => Math.hypot(t.p[0] - x, t.p[2] + s) < 7)) continue; const e = 1.5; TREES.push({ x, y: y - .25, z: -s, h, k: rnd() * 3 | 0, gx: (height(x + e, -s) - height(x - e, -s)) / 2 / e, gz: (height(x, -s + e) - height(x, -s - e)) / 2 / e, r: .2 + h * .028 });
}
TREES.sort((a, b) => b.z - a.z);

// ---------------------------------------------------------------- the rider
export const flat = h => [Math.sin(h), 0, -Math.cos(h)];                                       // 0 is straight downhill
const wrap = a => Math.atan2(Math.sin(a), Math.cos(a));
export function rider() { const y = height(0, -2), n = normal(0, -2), f = unit(sub([0, 0, -1], mul(n, -n[2]))); return { p: [0, y, -2], v: mul(f, 6), h: 0, sw: 1, mode: 'ride', q: qbasis(cross(f, n), f, n), n, edge: 0, lean: 0, crouch: .25, charge: 0, slide: 0, w: [0, 0], spin: 0, flip: 0, air: 0, grab: 0, grabName: '', grabTime: 0, down: 0, ghost: 0, boost: 0, rail: null, last_rail: null, u: 0, off: [0, 0, 0], turn: 0, grind: 0, across: 0, press: 0, grindName: '', got: Array(8).fill(false), bolts: new Set(), score: 0, combo: 0, last: '', tricks: 0, best: 0, time: 0, tree: 0, events: [], tip: [0, 0, 0] }; }
const fresh = r => Object.assign(r, { mode: 'air', charge: 0, spin: 0, flip: 0, air: 0, w: [0, 0], grab: 0, grabName: '', grabTime: 0, from: r.sw });
// keys: x left/right (-1..1), y up/down (1 is up), jump and grab are held buttons
export function step(r, keys, dt) {
  const say = (type, more) => r.events.push({ type, ...more }); if (r.mode === 'done') return; r.time += dt; r.boost = Math.max(0, r.boost - dt); r.ghost = Math.max(0, r.ghost - dt); const was = r.p;
  if (r.mode === 'ride') {
    const sp = len(r.v), n = normal(r.p[0], r.p[2]), s = -r.p[2], d = r.p[0] - course(s); r.charge = keys.jump ? Math.min(1, r.charge + dt / .4) : r.charge;
    r.lean += ((keys.x * clamp(sp / 9, .4, 1) - r.edge) * 150 - r.lean * 24) * dt; r.edge += r.lean * dt;      // the lean eases in and out like a real one
    r.h += r.edge * mix(2.5, 1.35, clamp(sp / 34, 0, 1)) * dt; if (!keys.x) r.h += wrap(-r.h) * .5 * dt * clamp(8 / (sp + 1), 0, 1);
    const f = unit(sub(flat(r.h), mul(n, dot(flat(r.h), n)))), side = cross(f, n), tuck = Math.max(0, keys.y), brake = Math.max(0, -keys.y), off = Math.max(0, Math.abs(d) - HALF(s)), end = ease(END - 25, END + 15, s);
    const vf = dot(r.v, f), vs = dot(r.v, side), push = end ? 0 : Math.max(0, 1 - vf / 24) * 7.5 * (1 - brake) + (r.boost ? 15 * clamp((38 - vf) / 9, 0, 1) : 0);
    r.v = add(r.v, add([0, -G, 0], f, push - Math.sign(vf) * (.15 + mix(.0050, .0034, tuck) * vf * vf + brake * 8 + off * .05 + end * 11)), dt);
    const grip = 1 - Math.exp(-dt * mix(8, 3, brake)), before = len(r.v); r.v = add(r.v, side, -vs * grip); if (!brake) r.v = mul(r.v, mix(1, before / (len(r.v) || 1), .85));       // carving turns speed, it doesn't eat it
    r.slide = mix(r.slide, clamp(Math.abs(vs) / 7 + brake * .7 + Math.abs(r.edge) * sp / 60, 0, 1), 1 - Math.exp(-dt * 8));
    for (const k of RAILS) if (s > k.s - 24 && s < k.s) { const x = k.top(0)[0] - r.p[0]; if (Math.abs(x) < 2.2) r.v[0] += (x * 9 - (r.v[0] - r.v[2] * -Math.tan(Math.atan2(k.way(0)[0], -k.way(0)[2]))) * 3) * dt * (1 - Math.abs(keys.x)); }                                // lining up with a rail gets a little help
    r.p = add(r.p, r.v, dt); const y = height(r.p[0], r.p[2]), m = normal(r.p[0], r.p[2]), out = dot(r.v, m); let up = false;
    if (!keys.jump && r.charge) { r.v = add(r.v, unit(add(m, [0, 1, 0])), 3 + 2.4 * r.charge); r.p[1] = Math.max(r.p[1], y) + .02; up = true; }
    else if (r.p[1] <= y) { r.p[1] = y; if (out < 0) r.v = add(r.v, m, -out); }
    else if (out > 1.2) { up = true; if (r.charge) r.v = add(r.v, m, 1.4 + 2 * r.charge); }               // held jump all the way off the lip: that counts as a pop
    else r.p[1] = y;
    r.n = unit(add(r.n, sub(m, r.n), 1 - Math.exp(-dt * 13))); const F = unit(sub(flat(r.h), mul(r.n, dot(flat(r.h), r.n)))), R = cross(F, r.n), roll = r.edge * .66 * clamp(sp / 12, .3, 1), U = add(mul(r.n, Math.cos(roll)), R, Math.sin(roll)), nose = mul(F, r.sw);
    r.q = nl(r.q, qbasis(cross(nose, U), nose, U), 1 - Math.exp(-dt * 18)); r.crouch += (clamp(.2 + r.charge * .55 + tuck * .45 + Math.abs(r.edge) * .28 + brake * .2, 0, 1) - r.crouch) * (1 - Math.exp(-dt * 8));
    for (const p of PADS) if (s > p.s && s < p.s + 6 && Math.abs(d - p.d) < 2) { if (r.boost < 1.3) say('boost'); r.boost = 1.6; }
    if (up) { fresh(r); r.last_rail = null; say('air'); } if (s > END - 30) r.finish = true; if (r.finish && len(r.v) < .8) { r.mode = 'done'; say('done'); }
  } else if (r.mode === 'grind') {
    const k = r.rail, way = k.way(r.u); let sp = dot(r.v, way) + (-G * way[1] - .5 + (r.boost ? 8 : 0)) * dt; sp = clamp(sp, 5, 40); r.u += sp * dt * Math.hypot(way[0], way[2]) / k.l; r.off = mul(r.off, Math.exp(-dt * 14)); r.p = add(k.top(r.u), r.off); r.v = mul(way, sp);
    r.turn += (keys.x * 1.5 - r.turn) * (1 - Math.exp(-dt * 8)); r.press += (keys.y * .2 - r.press) * (1 - Math.exp(-dt * 8)); r.grind += dt; if (Math.abs(r.turn) > .8) r.across += dt; r.charge = keys.jump ? Math.min(1, r.charge + dt / .3) : r.charge; r.edge *= Math.exp(-dt * 6); r.lean = 0; r.slide = 0;
    const level = unit([way[0], 0, way[2]]), right = [-level[2], 0, level[0]], U = unit(cross(right, way)), nose0 = add(mul(way, Math.cos(r.turn)), right, Math.sin(r.turn)), nose = qv(qa(...right, -r.press * Math.cos(r.turn)), mul(nose0, r.sw)); const V = unit(sub(U, mul(nose, dot(U, nose))));
    r.q = nl(r.q, qbasis(cross(nose, V), nose, V), 1 - Math.exp(-dt * 16)); r.n = U; r.crouch += (.45 + r.charge * .4 - r.crouch) * (1 - Math.exp(-dt * 8)); const pop = !keys.jump && r.charge;
    if (r.u >= 1 || pop) { r.grindName = r.across > r.grind * .4 ? 'Boardslide' : Math.abs(r.press) > .1 ? r.press > 0 ? 'Nose press' : 'Tail press' : '50-50'; const c = r.charge; fresh(r); r.v[1] += pop ? 3.4 + 2 * c : 1.2; r.last_rail = k; r.rail = null; }
  } else if (r.mode === 'air') {
    r.air += dt; const live = ease(.10, .30, r.air), kx = keys.x * live, ky = keys.y * live; r.v[1] -= AIR * dt; { const s = -r.p[2], a = 34, d = r.p[0] - course(s), go = Math.atan2(course(s + a) + clamp(d, -9, 9) - r.p[0], a), now = Math.atan2(r.v[0], -r.v[2]), turn = clamp(wrap(go - now), -.4 * dt, .4 * dt), c = Math.cos(turn), q = Math.sin(turn); r.v = [r.v[0] * c - r.v[2] * q, r.v[1], r.v[2] * c + r.v[0] * q]; }      // big jumps bend with the trail
    r.p = add(r.p, r.v, dt); const y = height(r.p[0], r.p[2]), t = unit([r.v[0], 0, r.v[2]]), right = [-t[2], 0, t[0]], gap = r.p[1] - y;      // little hops while carving never turn into a spin
    r.w[0] += (kx * 8.4 - r.w[0]) * (1 - Math.exp(-dt * (kx ? 7 : 3.6))); r.w[1] += (ky * 6.9 - r.w[1]) * (1 - Math.exp(-dt * (ky ? 7 : 4.4)));
    r.q = unit(qm(qm(qa(...right, -r.w[1] * dt), r.q), qa(0, 0, 1, -r.w[0] * dt))); r.spin += r.w[0] * dt; r.flip += r.w[1] * dt;
    if (keys.grab) { if (!r.grabName) r.grabName = keys.y < -.4 ? 'Melon' : keys.x < -.4 ? 'Nose grab' : keys.x > .4 ? 'Tail grab' : 'Indy'; r.grab = Math.min(1, r.grab + dt / .2); if (r.grab === 1) r.grabTime += dt; } else r.grab = Math.max(0, r.grab - dt / .22);
    r.crouch += ((keys.grab ? 1 : .5) - r.crouch) * (1 - Math.exp(-dt * 7)); r.edge *= Math.exp(-dt * 4); r.lean = 0; r.slide = 0;
    const n = normal(r.p[0], r.p[2]), fall = r.v[1] < 0 ? gap / Math.max(1, -dot(r.v, n)) : 9;               // hands off near the ground: help line the board up
    const nose = qv(r.q, [0, 1, 0]), sg = dot(nose, t) < 0 ? -1 : 1, F = unit(sub(t, mul(n, dot(t, n)))), help = (kx || ky ? .3 : 1) * (1 - ease(.10, .75, fall)); if (help) { const q = mul(F, sg); r.q = nl(r.q, qbasis(cross(q, n), q, n), 1 - Math.exp(-dt * 9 * help)); }
    if (gap <= 0) {
      const up = dot(qv(r.q, [0, 0, 1]), n), line = Math.abs(dot(qv(r.q, [0, 1, 0]), F)); r.p[1] = y; const hit = -dot(r.v, n);
      if (r.air > .35 && (up < .4 || line < .42 && len(r.v) > 9)) return fall_(r, say);
      r.v = add(r.v, n, hit); const fast = len(r.v); if (fast > 36) r.v = mul(r.v, (36 + (fast - 36) * .4) / fast); r.sw = sg; if (r.air > .35) r.h = Math.atan2(t[0], -t[2]); r.mode = 'ride'; r.n = unit(add(mul(n, .5), qv(r.q, [0, 0, 1]), .5)); r.charge = 0; r.w = [0, 0]; say('land', { hit }); score(r, say); r.last_rail = null;
    }
  } else {                                                // down: tumble, slide, get back up
    r.down -= dt; r.v = mul(r.v, Math.exp(-dt * 1.1)); r.v[1] -= G * dt; r.p = add(r.p, r.v, dt); const y = height(r.p[0], r.p[2]), n = normal(r.p[0], r.p[2]); if (r.p[1] < y) { r.p[1] = y; const o = dot(r.v, n); if (o < 0) r.v = add(r.v, n, -o * 1.2); }
    r.n = n; r.tip = mul(r.tip, Math.exp(-dt * 1.3)); r.q = unit(qm(qa(...unit(r.tip), len(r.tip) * dt), r.q)); r.crouch += (.8 - r.crouch) * dt * 8;
    if (r.down <= 0) { r.mode = 'ride'; const s = -r.p[2]; r.h = clamp(Math.atan2(course(s + 26) - r.p[0], 26), -1, 1); r.sw = 1; r.ghost = 1.6; r.v = mul(flat(r.h), 9); r.charge = 0; r.edge = r.lean = 0; }
  }
  if (r.mode === 'ride' || r.mode === 'air') for (const k of RAILS) {        // close enough to a rail, from above or off its ramp: hop on
    const u = (-r.p[2] - k.s) / k.l; if (u < -.01 || u > .93 || k === r.last_rail) continue; const top = k.top(u), o = sub(r.p, top), way = k.way(u), sink = r.v[1] - way[1] * len(r.v);
    if (Math.abs(o[0]) < 1.1 && o[1] > -.42 && o[1] < .5 && sink < 3.5) { Object.assign(r, { mode: 'grind', rail: k, u, off: o, turn: 0, press: 0, grind: 0, across: 0, charge: 0, grab: 0 }); if (r.air > .35) carry(r); r.air = 0; say('rail'); break; }
  }
  for (const b of BOLTS) if (!r.bolts.has(b) && near(was, r.p, b.p, 2.6)) { r.bolts.add(b); r.boost = Math.max(r.boost, 1.2); r.score += 50; say('bolt', { p: b.p }); }
  for (const t of STICKERS) if (!r.got[t.i] && near(was, r.p, t.p, 3.4)) { r.got[t.i] = true; r.score += 500; say('sticker', { i: t.i, p: t.p, n: r.got.filter(Boolean).length }); }
  if (r.mode === 'ride' || r.mode === 'air') for (let i = 0; i < 40; i++) {     // trees are sorted downhill, so look only at the next few
    while (r.tree < TREES.length && TREES[r.tree].z > r.p[2] + 3) r.tree++; const t = TREES[r.tree + i]; if (!t || t.z < r.p[2] - 3) break;
    if (!r.ghost && Math.hypot(t.x - r.p[0], t.z - r.p[2]) < t.r + .3 && r.p[1] < t.y + t.h * .75) { r.v = add(mul(r.v, -.25), [Math.sign(r.p[0] - t.x) * 3, 2, 0]); return fall_(r, say); }
  }
}
const near = (a, b, t, R) => { if (Math.abs(b[2] - t[2]) > R + 1) return false; const c = [b[0], b[1] + .9, b[2]]; return len(sub(c, t)) < R; };
function fall_(r, say) { r.mode = 'down'; r.down = 1.15; r.tip = [-r.v[2] * -.30, (r.w[0] || .5) * .6, r.v[0] * -.30].map(v => clamp(v, -7, 7)); r.combo = 0; r.grab = 0; r.w = [0, 0]; r.boost = 0; r.grindName = ''; r.held = null; say('crash'); }
const carry = r => { const t = trick({ ...r, grindName: '' }); if (t.pts > 20 && t.name !== 'Straight air') r.held = t; };                    // a spin onto a rail still counts
export function trick(r) {                                 // what was that called, and what is it worth
  const half = Math.round(Math.abs(r.spin) / Math.PI), turns = Math.round(Math.abs(r.flip) / (2 * Math.PI)), left = r.spin < 0, sw = r.from < 0, held = r.grabTime > .18, many = ['', '', 'Double ', 'Triple ', 'Quad '][Math.min(turns, 4)];
  const flip = turns ? many + (r.flip < 0 ? 'Wildcat' : 'Tamedog') : '', way = left !== sw ? 'Frontside' : 'Backside';
  let name = half && turns ? `${way} ${many}Cork ${half * 180}` : half ? `${way} ${half * 180}` : flip; if (held) name = name ? name + ' ' + r.grabName : r.grabName; if (name && sw) name = 'Switch ' + name;
  let pts = half * 100 * (1 + .12 * (half - 1)) + turns * 420 * (1 + .25 * (turns - 1)) + (half && turns ? 150 : 0) + (held ? 90 + Math.min(r.grabTime, 2) * 160 : 0) + Math.max(0, r.air - .9) * 110;
  if (r.grindName) { pts += 140 + r.grind * 320 + (r.grindName === '50-50' ? 0 : 120); name = name ? `${r.grindName} to ${name}` : r.grindName; if (r.held) { pts += r.held.pts; name = `${r.held.name} to ${r.held.name.includes(name) ? 'rail' : name}`; } }
  if (!name && r.air > 1.3) name = 'Straight air'; return { name, pts };
}
function score(r, say) {
  const { name, pts } = trick(r); r.grindName = ''; r.held = null; if (!name || pts < 20) return; const again = name === r.last; r.combo++; const times = Math.min(3, 1 + (r.combo - 1) * .25), won = Math.round(pts * times * (again ? .5 : 1) / 10) * 10; r.last = name; r.score += won; r.tricks++; if (won > r.best) { r.best = won; r.bestName = name; }
  if (pts > 250) r.boost = Math.max(r.boost, Math.min(1.3, .4 + pts / 2200)); say('trick', { name, won, times });             // landing something good gives speed
}
