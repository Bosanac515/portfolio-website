// What the player sees: the rider between two physics steps, and a camera on springs. No drawing in here either.
import { clamp, mix, add, mul, dot, len, unit, lerp3, nl } from '../gl.js';
import { height } from './mountain.js';
// A critically damped spring: glides to the target, never jumps, never overshoots. It keeps its speed in o[k + 'V']
export function glide(o, k, to, time, dt) { const w = 2 / time, x = w * dt, e = 1 / (1 + x + .48 * x * x + .235 * x * x * x), d = o[k] - to, t = ((o[k + 'V'] ?? 0) + w * d) * dt; o[k + 'V'] = ((o[k + 'V'] ?? 0) - w * t) * e; return o[k] = to + (d + t) * e; }
const wrap = a => Math.atan2(Math.sin(a), Math.cos(a)), toward = (a, b, rate, dt) => a + (b - a) * (1 - Math.exp(-dt * rate));

export const snap = r => ({ p: [...r.p], q: r.q, n: r.n, v: [...r.v], edge: r.edge, crouch: r.crouch, grab: r.grab });
export const seen = r => ({ ...snap(r), air: 0, rail: 0, down: 0, look: 1, twist: 0, legs: 0, gap: 0, sink: r.v[1], reach: '' });
// a: how far we are between the step before (old) and the newest one (r)
export function see(V, old, r, a, dt) {
  V.p = lerp3(old.p, r.p, a); V.q = nl(old.q, r.q, a); V.n = unit(lerp3(old.n, r.n, a)); V.v = lerp3(old.v, r.v, a); for (const k of ['edge', 'crouch', 'grab']) V[k] = mix(old[k], r[k], a);
  const gap = V.p[1] - height(V.p[0], V.p[2]), flying = r.mode === 'air' && (gap > .4 || r.air > .25); V.gap = gap; if (r.grabName) V.reach = r.grabName;
  V.air = toward(V.air, +flying, 8, dt); V.rail = toward(V.rail, +(r.mode === 'grind'), 9, dt); V.down = toward(V.down, +(r.mode === 'down'), 9, dt); V.look = toward(V.look, r.sw, 6, dt); V.twist = toward(V.twist, r.mode === 'air' ? clamp(r.w[0] / 7, -1, 1) : r.mode === 'grind' ? r.turn * .5 : r.edge * .5, 7, dt);
  const jolt = V.v[1] - V.sink; V.sink = toward(V.sink, V.v[1], 5, dt); V.legs = clamp((V.legs - jolt * dt * 1.3) * Math.exp(-dt * 6), -.30, .16); return V;               // knees soak up bumps and landings
}

export const rig = () => ({ yaw: 0, tilt: -.28, y: null, back: 5.4, up: 1.9, fov: 58, roll: 0, lift: 0, shake: 0 });
export function chase(C, V, r, { dt, tall, calm }) {
  const sp = len(V.v), side = Math.hypot(V.v[0], V.v[2]), air = V.air, h = [V.v[0] / (side || 1), 0, V.v[2] / (side || 1)];
  if (side > 2) { const to = Math.atan2(V.v[0], -V.v[2]); glide(C, 'yaw', C.yaw + wrap(to - C.yaw), mix(.34, .6, air), dt); }
  const ahead = [V.p[0] + h[0] * 16, V.p[2] + h[2] * 16], behind = [V.p[0] - h[0] * 7, V.p[2] - h[2] * 7], slope = Math.atan2(height(ahead[0], ahead[1]) - height(behind[0], behind[1]), 23);                  // the lie of the land, not every bump
  glide(C, 'tilt', clamp(slope, -.62, .1), .7, dt); C.y ??= V.p[1]; glide(C, 'y', V.p[1], mix(.10, .16, air), dt); if (Math.abs(C.y - V.p[1]) > 4) C.y = V.p[1] + Math.sign(C.y - V.p[1]) * 4;
  glide(C, 'back', (tall ? 6.6 : 5.3) + air * 1.5 + sp * .022 + (r.boost ? .7 : 0), .55, dt); glide(C, 'up', 1.85 + air * .55, .6, dt); glide(C, 'fov', (tall ? 68 : 57) + (calm ? 0 : clamp(sp - 8, 0, 34) * .42 + (r.boost ? 9 : 0)), .5, dt); glide(C, 'roll', calm ? 0 : -V.edge * .055, .28, dt); C.shake *= Math.exp(-dt * 5);
  const f = [Math.sin(C.yaw) * Math.cos(C.tilt), Math.sin(C.tilt), -Math.cos(C.yaw) * Math.cos(C.tilt)], base = [V.p[0], C.y + .1, V.p[2]], eye = add(add(base, f, -C.back), [0, 1, 0], C.up);
  const floor = height(eye[0], eye[2]); glide(C, 'lift', Math.max(0, floor + 1.1 - eye[1]), .22, dt); eye[1] = Math.max(eye[1] + C.lift, floor + .45);
  return { eye, aim: add(add(base, [0, 1, 0], 1.12), f, 2.4), fov: C.fov, roll: C.roll };
}
