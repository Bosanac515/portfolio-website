// What the rider can wear. The number is how many stars it takes.
const lin = h => [1, 3, 5].map(i => (parseInt(h.slice(i, i + 2), 16) / 255) ** 2.2);
export const GEAR = {
  jacket: { name: 'Jacket', items: [['Patrol red', '#bb1c2a', 0], ['Glacier', '#2f7fd6', 0], ['Pine', '#1d6b4a', 0], ['Chalk', '#dcd8cc', 0], ['Tangerine', '#ea6a16', 3], ['Violet', '#6a3bc0', 6], ['Blackout', '#1b1d22', 10], ['Bubblegum', '#f0569b', 15]] },
  trim: { name: 'Trim', items: [['Sun', '#f1b944', 0], ['Bone', '#efe9da', 0], ['Mint', '#4fe0b8', 0], ['Ink', '#17191f', 0], ['Signal', '#ff4d2e', 5], ['Ice', '#8fd3ff', 9]] },
  style: { name: 'Pattern', items: [['Bands', 0, 0], ['Plain', 1, 0], ['Chevron', 2, 2], ['Split', 3, 7], ['Fade', 4, 12], ['Stripes', 5, 18], ['Spots', 6, 24]] },
  pants: { name: 'Pants', items: [['Night', '#26282e', 0], ['Sand', '#a98f66', 0], ['Snow camo', '#c9ced6', 4], ['Moss', '#4c5a2c', 8], ['Cobalt', '#2347a8', 14], ['Berry', '#8f1f4e', 20]] },
  helmet: { name: 'Helmet', items: [['Night', '#23252b', 0], ['Bone', '#e4dfd2', 0], ['Red', '#c22433', 4], ['Teal', '#15887f', 8], ['Gold', '#d99a1c', 26]] },
  lens: { name: 'Goggles', items: [['Amber', '#d29626', 0], ['Rose', '#e0487a', 0], ['Lagoon', '#1fa7c4', 6], ['Acid', '#9ad81e', 11], ['Mirror', '#d9e2ee', 17]] },
  board: { name: 'Board', items: [['Bone and red', 0, 0], ['Midnight', 1, 5], ['Mint', 2, 10], ['Sunset', 3, 16], ['Violet', 4, 22], ['Gold leaf', 5, 38]] },
  hat: { name: 'On your head', items: [['Just the helmet', 0, 0], ['Beanie', 1, 1], ['Party hat', 2, 7], ['Horns', 3, 13], ['Antlers', 4, 21], ['Halo', 6, 30], ['Crown', 5, 42]] },
  back: { name: 'On your back', items: [['Nothing', 0, 0], ['Scarf', 1, 3], ['Cape', 2, 19]] },
};
// board colours: paper, ink, logo
export const BOARDS = [null, ['#101a33', '#bcd9ee', '#1597c9'], ['#c9f0de', '#0e3b38', '#0c8f77'], ['#ffd9a8', '#5a1846', '#f0573a'], ['#2a1b4d', '#e6d6ff', '#a24be8'], ['#efe2b8', '#2a2010', '#d59a1e']];
export const key = Object.keys(GEAR), plain = Object.fromEntries(key.map(k => [k, 0]));
export function look(on) {                             // numbers for the shaders
  const c = k => lin(GEAR[k].items[on[k]]?.[1] ?? GEAR[k].items[0][1]), v = k => GEAR[k].items[on[k]]?.[1] ?? 0, ink = BOARDS[v('board')];
  return { C: new Float32Array([c('jacket'), c('pants'), [.013, .013, .016], [.026, .027, .033], c('helmet'), [.06, .07, .082], [.013, .013, .013], c('lens'), c('trim')].flat()), trim: c('trim'), style: v('style'), ink: ink && new Float32Array(ink.flatMap(lin)), hat: v('hat'), back: v('back') };
}
