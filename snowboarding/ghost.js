// Your best run rides along with you: where the rider was, eight times a second, kept in the browser.
import { O } from './engine.js';
const BEAT = .125, MOST = 8 * 420, SIZE = 16;
const pack = a => { let s = ''; const b = new Uint8Array(a); for (let i = 0; i < b.length; i += 4096) s += String.fromCharCode(...b.subarray(i, i + 4096)); return btoa(s); }, open = s => { const t = atob(s), b = new Uint8Array(t.length); for (let i = 0; i < b.length; i++) b[i] = t.charCodeAt(i); return new DataView(b.buffer); };
export function ghosts() {
  let v = new DataView(new ArrayBuffer(MOST * SIZE)), n = 0, old = null, oldN = 0; const out = new Float32Array(90), read = (d, i) => [0, 4, 8].map(k => d.getFloat32(i * SIZE + k, true)).concat([12, 13, 14, 15].map(k => d.getInt8(i * SIZE + k) / 127));
  return {
    start(key) { n = 0; old = null; try { const s = key && localStorage.getItem('ride-ghost-' + key); if (s) { old = open(s); oldN = old.byteLength / SIZE; } } catch { old = null; } },
    note(o) { while (n < MOST && o[O.time] >= n * BEAT) { for (let k = 0; k < 3; k++) v.setFloat32(n * SIZE + k * 4, o[O.at + k] + o[O.eyeAt + k], true); for (let k = 0; k < 4; k++) v.setInt8(n * SIZE + 12 + k, Math.round(o[O.turn + k] * 127)); n++; } },
    keep(key) { if (key && n > 40) try { localStorage.setItem('ride-ghost-' + key, pack(v.buffer.slice(0, n * SIZE))); } catch { } },
    // Where the old run was at this moment, measured from the eye, or null
    at(o) { if (!old) return null; const t = o[O.time] / BEAT, i = t | 0; if (i + 1 >= oldN || t <= 0) return null; const a = read(old, i), b = read(old, i + 1), f = t - i, s = a[3] * b[3] + a[4] * b[4] + a[5] * b[5] + a[6] * b[6] < 0 ? -1 : 1; let l = 0; for (let k = 0; k < 3; k++) out[O.at + k] = a[k] + (b[k] - a[k]) * f - o[O.eyeAt + k]; for (let k = 0; k < 4; k++) { const q = out[O.turn + k] = a[k + 3] * (1 - f) + b[k + 3] * f * s; l += q * q; } l = Math.sqrt(l) || 1; for (let k = 0; k < 4; k++) out[O.turn + k] /= l; const d = Math.hypot(out[O.at], out[O.at + 1], out[O.at + 2]); return d > 3 && d < 340 ? out : null; },
  };
}
