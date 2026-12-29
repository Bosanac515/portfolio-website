// The Rust engine (engine/, built to ride.wasm) and the numbers it shares with the page.
const PLACES = ['out', 'bones', 'inst', 'dust', 'trail', 'halos', 'events', 'corners', 'paint', 'rail', 'pads', 'tiles', 'tile', 'ground', 'map', 'line', 'cloth'];
export async function loadEngine(url = 'ride.wasm') {
  const r = fetch(url); let made; try { made = await WebAssembly.instantiateStreaming(r, {}); } catch { made = await WebAssembly.instantiate(await (await fetch(url)).arrayBuffer(), {}); }      // some servers send the wrong file type
  const x = made.instance.exports; let buffer = null, views = {};
  // A view of some of the engine's memory. Made again only when the engine moved it
  const view = (name, count, Type = Float32Array) => { if (buffer !== x.memory.buffer) { buffer = x.memory.buffer; views = {}; } const at = x.at(PLACES.indexOf(name)), v = views[name]; return v && v.byteOffset === at && v.length === count ? v : views[name] = new Type(buffer, at, count); };
  return { ...x, view, frame: (dt, k, aspect, ui, calm, detail) => { x.frame(dt, k.x, k.y, +k.jump, +k.grab, aspect, ui, +calm, detail); return view('out', 640); } };
}
// Where things are in `out`. Written by write() in engine/src/lib.rs
export const O = { f: 16, t: 19, r: 20, aspect: 23, u: 24, sx: 27, sy: 28, clock: 29, shake: 30, speed: 31, sky: 32, shadow: 64, at: 80, fade: 83, turn: 84, flow: 88, combo: 89, chain: 90, times: 91, score: 92, time: 93, down: 94, gap: 95, boost: 96, burning: 97, state: 98, best: 99, bestTrick: 100, tricks: 101, falls: 102, top: 103, air: 104, left: 105, stickers: 106, storm: 107, charge: 108, near: 109, slide: 110, high: 111, got: 112, home: 120, atHome: 123, eye: 124, hour: 127, dark: 128, tokens: 129, slabs: 135, token: 200, shapes: 240, lamps: 300, rails: 344, padsAt: 410, padsCount: 413, padsNew: 414, counts: 416, peak: 130, lit: 131, tiles: 421, lineN: 422, cloth: 424, rectN: 425, hidden: 427, missing: 429, drift: 460, eyeAt: 471, away: 474, bearing: 475, drop: 476, above: 477, bigDrop: 478, fresh: 479, sink: 480, airbag: 481, slab: 482, grind: 483, clean: 484, grabs: 485, hourAt: 486, rects: 512 };
