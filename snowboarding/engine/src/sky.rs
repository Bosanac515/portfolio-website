//! Time of day: five skies that blend into each other. 0 dawn, 1 day, 2 golden hour, 3 dusk, 4 night with northern lights, and round again.
use crate::math::*;

pub const N: usize = 32;
/// light direction, -, light colour, aurora, sky above, stars, sky at the horizon, clouds, glow round the sun, snowfall, light from the sky, fog, light from the ground, moon, fog colour, exposure
const KEYS: [[f64; N]; 5] = [
    [0.60, 0.19, -0.78, 0.0,  1.95, 0.92, 0.56, 0.0,   0.10, 0.20, 0.50, 0.0,   0.86, 0.44, 0.40, 0.75,  1.50, 0.58, 0.30, 0.25,  0.24, 0.32, 0.60, 1.00,  0.24, 0.21, 0.30, 0.0,  0.62, 0.42, 0.47, 0.88],
    [0.44, 0.60, -0.67, 0.0,  1.70, 1.56, 1.36, 0.0,   0.018, 0.115, 0.46, 0.0, 0.20, 0.48, 0.92, 0.55,  0.75, 0.70, 0.58, 0.10,  0.15, 0.31, 0.68, 0.70,  0.22, 0.28, 0.40, 0.0,  0.30, 0.54, 0.88, 0.76],
    [-0.57, 0.22, -0.79, 0.0, 2.35, 1.12, 0.42, 0.0,   0.075, 0.16, 0.42, 0.0,  0.92, 0.44, 0.19, 0.85,  2.20, 0.90, 0.24, 0.18,  0.19, 0.26, 0.52, 0.95,  0.24, 0.18, 0.21, 0.0,  0.70, 0.40, 0.27, 0.88],
    [-0.55, 0.10, -0.83, 0.0, 0.62, 0.24, 0.28, 0.12,  0.030, 0.042, 0.18, 0.45, 0.62, 0.20, 0.32, 0.80,  0.95, 0.28, 0.22, 0.28, 0.155, 0.165, 0.40, 1.05, 0.13, 0.11, 0.22, 0.0,  0.26, 0.155, 0.33, 1.10],
    [-0.62, 0.52, 0.40, 0.0,  0.58, 0.70, 0.94, 1.0,   0.008, 0.018, 0.066, 1.0, 0.044, 0.120, 0.225, 0.25, 0.05, 0.09, 0.14, 0.35, 0.062, 0.122, 0.245, 0.90, 0.040, 0.080, 0.145, 1.0, 0.050, 0.115, 0.205, 1.10],
];
const DARK: [f64; 2] = [3.45, 4.72];             // when the sun hands over to the moon, and back. The light fades out so nobody sees it jump

pub fn at(t: f64) -> [f64; N] {
    let t = t.rem_euclid(5.0); let (i, f) = (t as usize % 5, t.fract()); let f = f * f * (3.0 - 2.0 * f);
    let (a, b) = (&KEYS[i], &KEYS[(i + 1) % 5]); let mut o = [0.0; N]; for k in 0..N { o[k] = mix(a[k], b[k], f); }
    let l = light(t); o[0] = l.x; o[1] = l.y; o[2] = l.z;
    let fade = DARK.iter().map(|d| ((t - d).abs() / 0.24).min(1.0)).fold(1.0, f64::min); for k in 4..7 { o[k] *= fade; }
    o[27] = if t > DARK[0] && t < DARK[1] { 1.0 } else { 0.0 }; o
}
pub fn light(t: f64) -> V3 {
    let t = t.rem_euclid(5.0); let key = |i: usize| v(KEYS[i][0], KEYS[i][1], KEYS[i][2]);
    if t > DARK[0] && t < DARK[1] { return key(4).unit(); } if t >= DARK[1] { return key(0).unit(); }
    let i = (t as usize).min(3); if i == 3 { return key(3).unit(); } key(i).lerp(key(i + 1), ease(0.0, 1.0, t.fract())).unit()
}
