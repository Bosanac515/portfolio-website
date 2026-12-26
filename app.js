// The ride: scroll flies a camera through a real 3D house while a snowboard collects a sticker in every project room.
import { rad, clamp, mix, smooth, camera, open, picture, texture, sky, cards, snowfall, loadBoard, loadHouse, qa, qm, nl, unit } from './gl.js';
const $ = s => document.querySelector(s), root = document.documentElement;
const ride = $('#ride'), stage = $('#stage'), canvas = $('#gl'), grab = $('#grab'), label = $('#trick'), still = $('#still');
const panels = [...document.querySelectorAll('[data-stop]')], dots = [...document.querySelectorAll('#dots a')];
const narrow = matchMedia('(max-aspect-ratio:1/1),(max-width:859.98px) and (min-height:480.02px)'), calm = matchMedia('(prefers-reduced-motion: reduce)');
root.classList.add('js');

// ---------------------------------------------------------------- stops
// at: centre of the view in metres. size: how much must fit. room: which part of the house is lit. stickers: what gets slapped on the board
const STOPS = [
  { at: [.6, 13.1, 0], size: [24, 11.5] },
  { at: [-1.3, 3.1, 0], size: [20, 13.6] },
  { at: [-8.4, 6.2, -1], size: [3.9, 2.9], room: 'tower', stickers: [0] },
  { at: [-2.14, 1.38, 0], size: [4.15, 2.8], room: 'front' },
  { at: [2.14, 1.38, 0], size: [4.15, 2.8], room: 'office' },
  { at: [-2.14, 4.36, 0], size: [4.15, 2.8], room: 'study', stickers: [1] },
  { at: [2.14, 4.36, 0], size: [4.15, 2.8], room: 'workshop', stickers: [4] },
  { at: [0, 7.15, 0], size: [5, 2.7], room: 'attic', stickers: [2] },
  { at: [.2, -2.1, 0], size: [5.2, 2.8], room: 'vault', stickers: [3] },
  { at: [4.6, 3.1, 0], size: [8, 8.4] },
];
const LAST = STOPS.length - 1;
let W = 0, H = 0, wide = true, stop = -1, visible = true, scene = null, lastY = scrollY, speed = 0, part = 0;

function go(i) {
  if (i === stop) return; const first = stop < 0; stop = i; root.dataset.stop = i;
  panels.forEach(p => p.classList.toggle('on', +p.dataset.stop === i));
  dots.forEach((d, k) => k === i ? d.setAttribute('aria-current', 'step') : d.removeAttribute('aria-current'));
  scene ? scene.arrive(i, first) : first || picture_(i);
}
function picture_(i) {                                 // until the 3D is up, and on devices without it, every stop has a photo
  const im = new Image(); im.src = `still/${i}-${wide ? 'wide' : 'tall'}.webp`; im.decode().then(() => { if (stop === i && !root.classList.contains('live')) { still.parentNode.querySelectorAll('source').forEach(s => s.remove()); still.src = im.src; } }, () => {});
}
function size() {
  const w = innerWidth, h = stage.clientHeight; if (w === W && h === H) return;      // phones fire resize whenever the address bar moves
  const flip = W && wide === narrow.matches; W = w; H = h; wide = !narrow.matches; scene?.size(); if (flip && !scene) picture_(stop);
}
function onScroll() {
  const r = ride.getBoundingClientRect(), at = clamp(-r.top / (r.height - H), 0, 1) * LAST; speed += (scrollY - lastY) / H; lastY = scrollY; go(Math.round(at)); part = at - stop;
}
addEventListener('scroll', onScroll, { passive: true }); addEventListener('resize', () => { size(); onScroll(); });
dots.forEach((d, i) => d.addEventListener('click', e => { e.preventDefault(); const r = ride.getBoundingClientRect(); scrollTo({ top: scrollY + r.top + (r.height - H) * i / LAST, behavior: calm.matches || Math.abs(i - stop) > 1 ? 'auto' : 'smooth' }); }));
$('#start').addEventListener('click', e => { e.preventDefault(); dots[1].click(); });
size(); onScroll();
// "See how it works" opens a project's popup. Its video only starts to download then
document.addEventListener('click', e => { const id = e.target.closest('[data-more]')?.dataset.more, open = e.target.closest('dialog'); if (id) { const d = $('#more-' + id), v = d.querySelector('video'); d.showModal(); d.scrollTop = d.querySelector('.reel').scrollLeft = 0; if (v && !calm.matches) v.play().catch(() => { }); } else if (open && (e.target === open || e.target.closest('.shut'))) open.close(); });
document.querySelectorAll('dialog').forEach(d => d.addEventListener('close', () => d.querySelector('video')?.pause()));

// ---------------------------------------------------------------- framing
const turn = (rx, ry, rz) => qm(qm(qa(1, 0, 0, rx * rad), qa(0, 1, 0, ry * rad)), qa(0, 0, 1, rz * rad));
function shot(i) {                                     // camera for a stop: [x, y, z, distance, lift, shift x, shift y]
  const { at, size: [w, h] } = STOPS[i], f = Math.tan(FOV * rad / 2);
  const box = i === 0 ? [.5, .5, 1, 1] : i === 1 ? (wide ? [.5, .54, .96, .84] : [.5, .47, 1.0, .5]) : i === LAST ? (wide ? [.45, .46, .9, .8] : [.5, .30, 1, .46]) : wide ? [.335, .42, .60, .60] : [.5, .27, 1.04, .34];
  const fit = i === 0 ? (wide ? h / 2 / f : 22) : i === 1 && !wide ? Math.max(11.5 / (2 * f * W / H), h / (2 * f * box[3])) : Math.max(w / (2 * f * W / H * box[2]), h / (2 * f * box[3]));
  return [...at, fit, i === 0 ? 0 : i === 1 ? .05 : i === LAST ? .07 : .055, box[0] * 2 - 1, 1 - box[1] * 2];
}
function pose(i) {                                     // the board: centre on screen, length in pixels, turn
  if (!i) return wide ? [.70, .51, Math.min(H * 1.0, W * .64), -30, -24, -34] : [.5, .70, Math.min(H * .60, W * 1.18), -34, -20, -52];
  if (i === LAST) return wide ? [.27, .49, Math.min(H * .94, W * .6), -14, 16, 12] : [.5, .27, Math.min(H * .47, W * 1.1), -20, 14, 28];
  if (i === 1) return wide ? [.235, .87, W * .29, -58, 14, -84] : [.5, .80, W * .80, -54, 14, -84];
  return wide ? [.345, .86, Math.min(W * .38, H * .70), -56, i % 2 ? 12 : -12, i % 2 ? -86 : -95] : [.5, .475, W * .78, -56, i % 2 ? 12 : -12, i % 2 ? -86 : -95];
}
const FOV = 27;

// ---------------------------------------------------------------- the 3D scene
async function load() {
  const gl = open(canvas); if (!gl) return;
  const drawSky = sky(gl), card = cards(gl), snow = snowfall(gl);

  // everything a first look needs, in one go. The sharper room textures follow for big screens
  const TREES = /*TREES*/[[-12.6,-0.029,-5.2,5.6,0],[-14.8,0.172,-8.5,7.4,1],[-11.2,0.074,-10.5,6.6,2],[-5.6,0.009,-7.6,6.2,1],[6.0,0.055,-6.6,5.4,2],[8.8,0.255,-9.5,7.6,0],[11.4,-0.02,-5.4,6.0,1],[13.6,0.064,-8.8,7.8,2],[16.2,-0.025,-5.6,5.2,0],[-17.4,0.053,-5.8,6.0,2],[5.2,0.355,-12.5,7.4,1],[-7.6,0.267,-13.5,7.8,0]]/*END*/, tex = u => picture(u).then(b => texture(gl, b));
  const boardReady = loadBoard(gl), [house, mountains, ...treeTex] = await Promise.all([loadHouse(gl), tex('house/mountains.webp'), ...[0, 1, 2].map(k => tex(`house/tree${k}.webp`))]), { parts } = house;
  const soil = texture(gl, new ImageData(new Uint8ClampedArray([40, 32, 26, 255]), 1, 1));            // tall screens see below the garden
  const board = await boardReady, trees = [...TREES].sort((a, b) => a[2] - b[2]);

  const on = Array.from({ length: board.stickers }, (_, i) => i > 4 ? 1 : 0), due = on.map(() => 0);        // the last three were on the board already
  let cur = null, q = null, hand = [0, 0, 0, 1], spin = [0, 0], held = null, trick = null, clock = 0, prev = 0, idle = 0, snowY = 0, lean = 0, tick = 0, frames = 0, slow = 0, detail = 1;
  let from = null, now_ = null, fly = 1, look = [0, 0], eyeing = [0, 0];
  let turned = [0, 0], showing = 0;
  const flip = (y = Math.random() < .5, way = 1, call) => { if (calm.matches || held) return; trick = { t: 0, y, way }; if (call) name(y ? 0 : 2, y ? 2 : 0); };
  function name(halves, flips) {                        // call the trick: half turns, half flips
    const f = flips >> 1, what = ['', '', 'Double ', 'Triple ', 'Quad '][Math.min(f, 4)], t = halves && f ? `${what}cork ${halves * 180}` : f ? what + (what ? 'flip' : 'Flip') : halves ? `${halves * 180} spin` : ''; if (!t) return;
    label.textContent = t[0].toUpperCase() + t.slice(1); label.classList.add('on'); showing = clock + 1.6;
  }
  scene = {
    size() { const d = Math.min(devicePixelRatio || 1, wide ? 1.75 : 1.5) * detail; canvas.width = Math.round(W * d); canvas.height = Math.round(H * d); fly = 1; now_ = null; if (cur) place(1); idle = 0; },
    arrive(i, first) {
      idle = 0; from = now_; fly = first || !now_ || calm.matches ? 1 : 0; if (!first && i > 1) flip();
      for (let k = 2; k <= i; k++) for (const s of STOPS[k].stickers || []) if (!on[s] && !due[s]) due[s] = clock + (k === i ? .75 : 0);
      if (wide && (navigator.deviceMemory ?? 8) >= 4 && W * devicePixelRatio > 1100) for (const k of [i, i + 1]) house.sharpen(STOPS[k]?.room ?? (k < 2 || k === LAST ? 'yard' : null)).then(() => { idle = 0; });
    },
  };
  function place(k) { const p = pose(stop), t = turn(p[3], p[4], p[5]); cur = cur ? cur.map((v, i) => mix(v, p[i], k)) : p.slice(0, 3); q = q ? nl(q, t, k) : t; }
  function view(dt) {                                   // fly between stops: pull back a little on the way, then settle
    const to = shot(stop); if (fly < 1 && from) { fly = Math.min(1, fly + dt / 1.25); const e = smooth(smooth(fly)); now_ = to.map((v, i) => i === 3 ? Math.exp(mix(Math.log(from[3]), Math.log(v), e)) * (1 + .22 * Math.sin(Math.PI * e)) : mix(from[i], v, e)); } else now_ = to;
    const still_ = calm.matches, near = stop > 1 && stop < LAST; look = look.map((v, i) => mix(v, eyeing[i], 1 - Math.exp(-dt * 4)));
    const yaw = still_ ? 0 : (part * (near ? 13 : 5) + look[0] * (near ? 7 : 3)) * rad, pitch = now_[4] + (still_ ? 0 : -look[1] * 2.5 * rad), d = now_[3];
    const at = [now_[0], now_[1], now_[2] - (near ? .8 : 0)], eye = [at[0] + Math.sin(yaw) * d, at[1] + Math.sin(pitch) * d, at[2] + Math.cos(yaw) * Math.cos(pitch) * d]; return camera(eye, at, FOV, W / H, .3, 160, now_[5], now_[6]);
  }
  function draw(now) {
    if (!visible) return; requestAnimationFrame(draw);
    const dt = Math.min((now - prev) / 1000, .05); if (idle > 2 && calm.matches || idle > 6 && ++tick % 2) return;      // half rate once nothing is happening, and no redraws at all with reduced motion
    if (detail > .5 && now - prev < 250 && idle < 6 && (slow += now - prev, ++frames === 50)) { if (slow / 50 > 27) { detail *= .72; scene.size(); } slow = frames = 0; }   // struggling: fewer pixels
    prev = now; clock += dt; idle += dt; const quiet = calm.matches, t = quiet ? 20 : clock;
    place(quiet ? 1 : 1 - Math.exp(-dt * 5.5)); lean += (clamp(speed * 9, -1, 1) - lean) * (1 - Math.exp(-dt * 8)); snowY += speed * .5; if (Math.abs(speed) > .002) idle = 0; speed *= Math.exp(-dt * 9);
    if (!held) {                                        // let go: keep spinning, then settle back
      const v = Math.hypot(...spin); if (v > .01) { hand = unit(qm(qm(qa(0, 1, 0, spin[0] * dt), qa(1, 0, 0, spin[1] * dt)), hand)); turned = turned.map((v, i) => v + spin[i] * dt); spin = spin.map(s => s * Math.exp(-dt * 1.6)); idle = 0; }
      if (v < 2.2 && (turned[0] || turned[1])) { name(Math.round(Math.abs(turned[0]) / Math.PI), Math.round(Math.abs(turned[1]) / Math.PI)); turned = [0, 0]; }
      if (v < 2.2) hand = nl(hand, [0, 0, 0, 1], 1 - Math.exp(-dt * (2.4 - v)));
    }
    let local = [0, 0, 0, 1]; if (trick) { trick.t += dt / .95; idle = 0; const e = 1 - (1 - Math.min(trick.t, 1)) ** 3, a = e * 2 * Math.PI * trick.way; local = trick.y ? qa(1, 0, 0, a) : qa(0, 0, 1, a); if (trick.t >= 1) trick = null; }
    due.forEach((d, i) => { if (d && clock >= d) { on[i] = quiet ? 1 : Math.min(1, on[i] + dt / .32); idle = 0; if (on[i] >= 1) due[i] = 0; } });

    const cam = view(dt), focus = STOPS[stop].room, HZ = [.24, .35, .48, 1];
    drawSky(cam, t, canvas.width, canvas.height); gl.clear(gl.DEPTH_BUFFER_BIT);
    card.begin(cam); gl.depthMask(false); for (const k of [-1, 0, 1]) card.draw(mountains, [k * 134, -3.4, -80], [134, 0, 0], [0, 25, 0], { uv: k ? [1, 0, 0, 1] : [0, 0, 1, 1], foot: .14 }); gl.depthMask(true);
    for (const [name, p] of Object.entries(parts)) { const want = !focus || focus === name ? 1 : name === 'yard' ? .62 : .30; p.lit = quiet ? want : mix(p.lit, want, 1 - Math.exp(-dt * 3.2)); }
    const indoors = focus && focus !== 'tower', flakes = () => { if (!quiet) snow(clock, snowY, look[0] * .02, canvas.width / W, wide ? 170 : 90); }; if (indoors) flakes();       // it only snows outside
    house.draw(cam, [0, 0, 0], 1, t); card.begin(cam); const earth = parts.yard.lit; card.draw(soil, [0, -34, -.05], [160, 0, 0], [0, 30, 0], { tint: [earth, earth, earth, 1] });
    const side = unit([cam.r[0], 0, cam.r[2]]), dim = .55 + .45 * parts.yard.lit; gl.depthMask(false); for (const [x, y, z, h, k] of trees) card.draw(treeTex[k], [x, y, z], side.map(v => v * h * .5688), [0, h * 1.05, 0], { tint: [dim, dim, dim, 1], haze: [...HZ.slice(0, 3), .9] });
    house.glow(cam, [0, 0, 0], 1, t, indoors ? .25 : .9); gl.depthMask(true);
    if (!indoors) flakes();

    // the board floats in front of everything, with its own camera
    gl.clear(gl.DEPTH_BUFFER_BIT); const bob = quiet ? 0 : Math.sin(clock * 1.3), amb = quiet ? [0, 0, 0, 1] : qm(qa(1, 0, 0, bob * .035 - lean * .22), qa(0, 1, 0, Math.sin(clock * .8) * .06)), hop = trick ? Math.sin(Math.min(trick.t, 1) * Math.PI) * (stop > 0 && stop < LAST ? .10 : .04) : 0;
    const own = camera([0, 0, 5.2], [0, 0, 0], 2 * Math.atan(1 / 5.2) / rad, W / H, 1.5, 12); board.draw(own, qm(qm(hand, qm(amb, q)), local), [(cur[0] * 2 - 1) * W / H, 1 - (cur[1] + bob * .006 - hop) * 2, 0], cur[2] / H * 2 / 161, on);
    const near = stop > 0 && stop < LAST, g = Math.min(cur[2] * .82, W * .92), gh = g * (near ? .34 : .8); grab.style.transform = `translate(${cur[0] * W - g / 2}px,${cur[1] * H - gh / 2}px)`; grab.style.width = g + 'px'; grab.style.height = gh + 'px';
    if (showing) { label.style.transform = `translate(calc(${cur[0] * W}px - 50%),${Math.max(76, cur[1] * H - (near ? cur[2] * .30 : cur[2] * .54))}px)`; if (clock > showing) { label.classList.remove('on'); showing = 0; } }
  }

  grab.hidden = false;
  grab.addEventListener('pointerdown', e => { if (e.button) return; held = [e.clientX, e.clientY, performance.now()]; spin = [0, 0]; turned = [0, 0]; trick = null; idle = 0; grab.setPointerCapture(e.pointerId); root.classList.add('held'); });
  grab.addEventListener('pointermove', e => {
    if (!held) return; const dx = (e.clientX - held[0]) * .011, dy = (e.clientY - held[1]) * .011, t = performance.now(), s = Math.max((t - held[2]) / 1000, .008);
    hand = unit(qm(qm(qa(0, 1, 0, dx), qa(1, 0, 0, dy)), hand)); spin = [spin[0] * .6 + dx / s * .4, spin[1] * .6 + dy / s * .4].map(v => clamp(v, -16, 16)); held = [e.clientX, e.clientY, t]; idle = 0;
  });
  const drop = () => { if (held && performance.now() - held[2] > 90) spin = [0, 0]; held = null; root.classList.remove('held'); };
  grab.addEventListener('pointerup', drop); grab.addEventListener('pointercancel', drop); grab.addEventListener('dblclick', () => flip(undefined, 1, true));
  const KEYS = { ArrowLeft: [false, 1], ArrowRight: [false, -1], ArrowUp: [true, -1], ArrowDown: [true, 1], Enter: [true, 1], ' ': [false, 1] };
  grab.addEventListener('keydown', e => { if (KEYS[e.key]) { e.preventDefault(); flip(...KEYS[e.key], true); } });
  stage.addEventListener('pointermove', e => { if (e.pointerType === 'mouse') { eyeing = [e.clientX / W * 2 - 1, e.clientY / H * 2 - 1]; idle = 0; } }, { passive: true });

  new IntersectionObserver(([e]) => { const was = visible; visible = e.isIntersecting; if (visible && !was) { prev = performance.now(); requestAnimationFrame(draw); } }).observe(stage);
  canvas.addEventListener('webglcontextlost', () => { visible = false; canvas.hidden = grab.hidden = true; root.classList.remove('live'); scene = null; picture_(stop); });
  scene.size(); place(1); scene.arrive(stop, true); on.forEach((_, i) => { if (due[i]) { on[i] = 1; due[i] = 0; } }); prev = performance.now(); requestAnimationFrame(t => { draw(t); root.classList.add('live'); });
}
// Text and the first photo come first; the 3D waits until the page is up
const later = () => { if (!navigator.connection?.saveData) load().catch(e => console.warn('3D unavailable, keeping the photos.', e)); };
document.readyState === 'complete' ? later() : addEventListener('load', later);
