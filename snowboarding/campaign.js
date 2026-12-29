// Fifteen missions in three chapters. Each has one goal you must reach and two extras; every goal is worth a star, and stars unlock gear.
import { O } from './engine.js';
export const RUN = 0, ENDLESS = 1, JAM = 2, FREE = 3, PEAK = 4, BIG = 5;
const GRABS = ['', 'Indy', 'Melon', 'Nose grab', 'Tail grab'], GRINDS = ['', '50-50', 'Boardslide', 'Nose press', 'Tail press'], num = n => Math.round(n).toLocaleString('en-US');
// The engine sends each trick as one number
export const trick = c => (c |= 0, { half: c & 15, flips: c >> 4 & 7, front: c >> 7 & 1, back: c >> 8 & 1, sw: c >> 9 & 1, grab: c >> 10 & 7, grind: c >> 13 & 7, plain: c >> 16 & 1, clean: c >> 17 & 1 });
export function trickName(code, held) {
  const { half, flips, front, back, sw, grab, grind, plain } = trick(code); if (plain) return 'Straight air';
  const many = ['', '', 'Double ', 'Triple ', 'Quad '][Math.min(flips, 4)], way = front ? 'Frontside' : 'Backside'; let n = half && flips ? `${way} ${many}Cork ${half * 180}` : half ? `${way} ${half * 180}` : flips ? many + (back ? 'Wildcat' : 'Tamedog') : '';
  if (grab) n = n ? `${n} ${GRABS[grab]}` : GRABS[grab]; if (n && sw) n = 'Switch ' + n; if (grind) { n = n ? `${GRINDS[grind]} to ${n}` : GRINDS[grind]; if (held) n = `${trickName(held)} to ${n}`; } return n;
}

// What a goal looks at: `now` says how far along you are, and `n` is how far you need to get. `end` goals only count once the ride is over
const land = (text, n, f) => ({ text, n, now: (o, t) => t.tricks.filter(f).length, show: n > 1 });
const points = n => ({ text: `Score ${num(n)}`, n, now: o => o[O.score] }), chain = n => ({ text: `Link ${n} tricks in a combo`, n, now: o => o[O.combo] }), air = s => ({ text: `Stay in the air for ${s} seconds`, n: s, now: o => o[O.air] }), falls = (k, text) => ({ text, n: 1, end: true, now: o => o[O.falls] <= k ? 1 : 0 }), count = (text, n, what) => ({ text, n, now: (o, t) => t[what], show: n > 1 }), quick = s => ({ text: `Get there in under ${s / 60 | 0}:${String(s % 60).padStart(2, '0')}`, n: 1, end: true, now: (o, t) => t.home && o[O.time] <= s ? 1 : 0 }), fast = mph => ({ text: `Hit ${mph} mph`, n: mph, now: o => o[O.top] * 2.237 }), home = text => ({ text, n: 1, now: (o, t) => t.home }), powder = m => ({ text: `Ride ${num(m)} m of untouched snow`, n: m, now: o => o[O.fresh], show: true }), drop = m => ({ text: `Drop a ${m} m cliff`, n: m, now: o => o[O.bigDrop] });
export const CHAPTERS = [
  { name: 'First chair', missions: [
    { name: 'Warm-up', mode: FREE, seed: 21, time: 60, brief: 'A minute on an easy trail. Find a jump, hold Space, let go at the top.', goals: [land('Land 3 tricks', 3, () => 1), land('Land a 360', 1, t => t.half >= 2), falls(0, 'Don’t fall')] },
    { name: 'Hold on', mode: JAM, seed: 34, time: 75, brief: 'The park at night. Hold Shift in the air to grab your board.', goals: [land('Land 4 grabs', 4, t => t.grab), { text: 'Land all four kinds of grab', n: 4, now: o => [1, 2, 3, 4].filter(k => o[O.grabs] >> k & 1).length, show: true }, points(12000)] },
    { name: 'Steel', mode: JAM, seed: 5, time: 80, brief: 'Red rails, all night. Line up early and let the board slide.', goals: [count('Grind 3 rails', 3, 'rails'), { text: 'Grind for a whole second', n: 1, now: o => o[O.grind] }, chain(4)] },
    { name: 'The way home', mode: RUN, seed: 1, brief: 'From the top of the mountain to my front door.', goals: [home('Reach the house'), { text: 'Pick up 5 stickers', n: 5, now: o => o[O.stickers], show: true }, quick(125)] },
    { name: 'Don’t look back', mode: ENDLESS, seed: 77, brief: 'It starts with a rumble. Go straight, go fast.', goals: [{ text: 'Get 1,200 m ahead of the avalanche', n: 1200, now: o => o[O.down] }, count('Pass 2 trees up close', 2, 'close'), { text: 'Get 2,500 m', n: 2500, now: o => o[O.down] }] },
  ] },
  { name: 'Send it', missions: [
    { name: 'Big air', mode: BIG, seed: 77, time: 60, brief: 'These jumps are ten times the size. Hit the boost pads and hold on.', goals: [air(3), land('Land a 720', 1, t => t.half >= 4), land('Land 2 tricks cleanly', 2, t => t.clean)] },
    { name: 'Upside down', mode: BIG, seed: 90, time: 75, brief: 'Up or down in the air flips you. Let go early and the board finds the snow.', goals: [land('Land a flip', 1, t => t.flips), land('Land a double flip', 1, t => t.flips >= 2), falls(1, 'Fall once at most')] },
    { name: 'Corked', mode: BIG, seed: 112, time: 75, brief: 'Spin and flip in the same jump. That’s a cork.', goals: [land('Land a cork', 1, t => t.flips && t.half), points(9000), land('Land a cork with a grab', 1, t => t.flips && t.half && t.grab)] },
    { name: 'Night shift', mode: JAM, seed: 8, time: 90, brief: 'Keep the combo alive: rail to jump to rail, before the bar runs out.', goals: [points(10000), chain(6), points(25000)] },
    { name: 'Fourteen forty', mode: BIG, seed: 301, time: 90, brief: 'Four full spins in one jump. Start turning the moment you leave the lip.', goals: [land('Land a 1080', 1, t => t.half >= 6), land('Land a 1440', 1, t => t.half >= 8), points(18000)] },
  ] },
  { name: 'Backcountry', missions: [
    { name: 'First tracks', mode: PEAK, seed: 5045, hour: 1.05, slab: -1, brief: 'Nobody has been here yet. Jump out, and find the helicopter in the valley.', goals: [home('Ride down to the helicopter'), powder(2000), falls(1, 'Fall once at most')] },
    { name: 'Cliff notes', mode: PEAK, seed: 4036, hour: 1.8, slab: -1, brief: 'Look for the dark edges. Go off them straight, and land in deep snow.', goals: [drop(12), count('Land 4 drops', 4, 'drops'), drop(30)] },
    { name: 'Tree line', mode: PEAK, seed: 8072, hour: .35, slab: -1, brief: 'Halfway down, the woods begin. Thread the needle.', goals: [home('Ride down to the helicopter'), count('Pass 6 trees up close', 6, 'close'), falls(0, 'Don’t fall')] },
    { name: 'It’s moving', mode: PEAK, seed: 7063, hour: 1.2, slab: 520, brief: 'The slope is loaded. When it lets go, point it straight down or cut out to the side.', goals: [count('Get away from the avalanche', 1, 'safe'), fast(75), { text: 'Don’t use your airbag', n: 1, end: true, now: (o, t) => t.home && o[O.airbag] ? 1 : 0 }] },
    { name: 'The whole mountain', mode: PEAK, seed: 11099, hour: 2.55, brief: 'Everything you know, top to bottom, before the light goes.', goals: [points(6000), quick(160), count('Land a trick off a cliff', 1, 'sent')] },
  ] },
];
export const MISSIONS = CHAPTERS.flatMap((c, i) => c.missions.map((m, j) => ({ ...m, chapter: i, id: i * 5 + j })));
export const watch = () => ({ tricks: [], rails: 0, close: 0, drops: 0, safe: 0, sent: 0, home: 0 });
// Two missions are always open: the next one, and one more in case you get stuck
export const isOpen = (stars, id) => id <= MISSIONS.filter(m => stars[m.id] & 1).length + 1;
export const total = stars => stars.reduce((a, s) => a + (s & 1) + (s >> 1 & 1) + (s >> 2 & 1), 0);

const ADJ = ['Widow’s', 'Raven', 'Iron', 'Silver', 'Lost', 'Quiet', 'Broken', 'Grey', 'Wolf', 'Thunder', 'Glass', 'Lantern', 'Copper', 'Ghost', 'Bear', 'Winter’s', 'Hollow', 'Falcon', 'North', 'Ember', 'Sleeping', 'Frost', 'Little', 'Hunter’s'], NOUN = ['Tooth', 'Spine', 'Crown', 'Horn', 'Shoulder', 'Needle', 'Throne', 'Fang', 'Dome', 'Ridge', 'Anvil', 'Gate', 'Peak', 'Saddle', 'Steeple', 'Tower'];
export const mountainName = seed => { const h = Math.imul(seed ^ 0x5bd1e995, 0x9E3779B1) >>> 0; return `${ADJ[h % ADJ.length]} ${NOUN[(h >>> 9) % NOUN.length]}`; };
export const today = (d = new Date()) => { const n = d.getFullYear() * 372 + d.getMonth() * 31 + d.getDate(); return (Math.imul(n, 0x9E3779B1) >>> 3) + 1; };
