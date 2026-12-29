// Shared 3D core for the site and the snowboarding game. Plain WebGL2, no libraries.
export const rad = Math.PI / 180, clamp = (v, a, b) => Math.max(a, Math.min(b, v)), mix = (a, b, t) => a + (b - a) * t, smooth = t => t * t * (3 - 2 * t);

// ---------------------------------------------------------------- maths: vectors, turns (quaternions x,y,z,w), 4x4 matrices
export const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], sub = (a, b) => add(a, b, -1), mul = (a, k) => a.map(v => v * k), dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], len = a => Math.hypot(...a), unit = a => { const l = len(a) || 1; return a.map(v => v / l); };
export const lerp3 = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
export const qa = (x, y, z, a) => { const s = Math.sin(a / 2); return [x * s, y * s, z * s, Math.cos(a / 2)]; };
export const qm = ([a, b, c, d], [e, f, g, h]) => [d * e + a * h + b * g - c * f, d * f - a * g + b * h + c * e, d * g + a * f - b * e + c * h, d * h - a * e - b * f - c * g];
export const qi = q => [-q[0], -q[1], -q[2], q[3]];
export const qv = (q, v) => { const t = cross(q, v).map(x => 2 * x), u = cross(q, t); return [v[0] + q[3] * t[0] + u[0], v[1] + q[3] * t[1] + u[1], v[2] + q[3] * t[2] + u[2]]; };
export const nl = (p, q, t) => { const k = p[0] * q[0] + p[1] * q[1] + p[2] * q[2] + p[3] * q[3] < 0 ? -1 : 1; return unit(p.map((v, i) => v + (q[i] * k - v) * t)); };
export const qbasis = (x, y, z) => {                    // turn that carries the axes onto three perpendicular directions
  const t = x[0] + y[1] + z[2]; if (t > 0) { const s = Math.sqrt(t + 1) * 2; return [(y[2] - z[1]) / s, (z[0] - x[2]) / s, (x[1] - y[0]) / s, s / 4]; }
  if (x[0] > y[1] && x[0] > z[2]) { const s = Math.sqrt(1 + x[0] - y[1] - z[2]) * 2; return [s / 4, (y[0] + x[1]) / s, (z[0] + x[2]) / s, (y[2] - z[1]) / s]; }
  if (y[1] > z[2]) { const s = Math.sqrt(1 + y[1] - x[0] - z[2]) * 2; return [(y[0] + x[1]) / s, s / 4, (z[1] + y[2]) / s, (z[0] - x[2]) / s]; }
  const s = Math.sqrt(1 + z[2] - x[0] - y[1]) * 2; return [(z[0] + x[2]) / s, (z[1] + y[2]) / s, s / 4, (x[1] - y[0]) / s];
};
// A camera: where it is, what it looks at, field of view, and an optional sideways shift of the picture (-1..1)
export function camera(eye, target, fov, aspect, near, far, sx = 0, sy = 0, roll = 0) {
  const f = unit(sub(target, eye)); let r = unit(cross(f, [0, 1, 0])), u = cross(r, f);
  if (roll) { const c = Math.cos(roll), s = Math.sin(roll);[r, u] = [add(mul(r, c), u, s), add(mul(u, c), r, -s)]; }
  const t = Math.tan(fov * rad / 2), a = 1 / (t * aspect), b = 1 / t, A = (far + near) / (near - far), B = 2 * far * near / (near - far), V = [r, u, mul(f, -1)].map(v => [...v, -dot(v, eye)]);
  const row = [V[0].map((v, i) => v * a - sx * V[2][i]), V[1].map((v, i) => v * b - sy * V[2][i]), V[2].map((v, i) => v * A + (i === 3 ? B : 0)), V[2].map(v => -v)];
  return { eye, f, r, u, t, aspect, sx, sy, VP: new Float32Array([0, 1, 2, 3].flatMap(c => row.map(q => q[c]))) };
}

// ---------------------------------------------------------------- WebGL plumbing
export function open(canvas, options = {}) {            // null when the device would have to draw in software: keep the still pictures instead
  if (!self.DecompressionStream) return null;
  const gl = canvas.getContext('webgl2', { alpha: false, antialias: true, powerPreference: 'high-performance', failIfMajorPerformanceCaveat: true, ...options });
  if (!gl) return null;
  const chip = gl.getParameter(gl.getExtension('WEBGL_debug_renderer_info')?.UNMASKED_RENDERER_WEBGL ?? gl.RENDERER);
  return /swiftshader|llvmpipe|software|basic render/i.test(chip) ? null : gl;
}
export function program(gl, vs, fs) {
  const p = gl.createProgram();
  for (const [t, s] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) { const o = gl.createShader(t); gl.shaderSource(o, '#version 300 es\nprecision highp float;\n' + s); gl.compileShader(o); gl.attachShader(p, o); }
  gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(p) + gl.getAttachedShaders(p).map(s => gl.getShaderInfoLog(s)));
  return new Proxy({ p }, { get: (o, k) => o[k] ??= gl.getUniformLocation(p, k) });
}
const ok = r => { if (!r.ok) throw Error(r.status + ' ' + r.url); return r; };
export const unzip = url => fetch(url).then(ok).then(r => new Response(r.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
export const picture = url => fetch(url).then(ok).then(r => r.blob()).then(b => createImageBitmap(b, { premultiplyAlpha: 'none', colorSpaceConversion: 'none' }));
export function texture(gl, bmp, { srgb = false, repeat = false, depth = 1000, tex = gl.createTexture() } = {}) {
  gl.bindTexture(gl.TEXTURE_2D, tex); gl.texImage2D(gl.TEXTURE_2D, 0, srgb ? gl.SRGB8_ALPHA8 : gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, bmp); bmp.close?.(); gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameterf(gl.TEXTURE_2D, gl.TEXTURE_MAX_LOD, depth); const w = repeat ? gl.REPEAT : gl.CLAMP_TO_EDGE; gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, w); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, w);
  const an = gl.getExtension('EXT_texture_filter_anisotropic'); if (an) gl.texParameterf(gl.TEXTURE_2D, an.TEXTURE_MAX_ANISOTROPY_EXT, 8); return tex;
}
// Packed columns: each is stored as differences, high and low bytes apart, because that gzips far better
export function columns(bytes, at = 0) {
  const u8 = new Uint8Array(bytes);
  return {
    words(n) { const a = new Uint32Array(bytes.slice(at, at + n * 4)); at += n * 4; return a; }, floats(n) { const a = new Float32Array(bytes.slice(at, at + n * 4)); at += n * 4; return a; },
    wide(n) { const a = new Int16Array(n); for (let i = 0, s = 0; i < n; i++) a[i] = s += u8[at + i] | u8[at + n + i] << 8; at += 2 * n; return a; },
    align() { at += (4 - at % 4) % 4; },
    byte(n) { const a = new Int8Array(n); for (let i = 0, s = 0; i < n; i++) a[i] = s += u8[at + i]; at += n; return a; },
  };
}
// Every model here shares one 16-byte vertex: 3 shorts place, 2 shorts picture place, 3 bytes direction, 2 bytes extra
export function mesh(gl, wide, small, index) {
  const n = wide[0].length, vb = new ArrayBuffer(n * 16), s16 = new Int16Array(vb), s8 = new Int8Array(vb), vao = gl.createVertexArray();
  for (let i = 0; i < n; i++) for (let k = 0; k < 5; k++) { s16[i * 8 + k] = wide[k][i]; s8[i * 16 + 10 + k] = small[k][i]; }
  gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, vb, gl.STATIC_DRAW); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(index), gl.STATIC_DRAW);
  [[3, gl.SHORT, 0], [2, gl.SHORT, 6], [3, gl.BYTE, 10], [1, gl.BYTE, 13], [1, gl.BYTE, 14]].forEach(([c, t, o], i) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, c, t, false, 16, o); }); gl.bindVertexArray(null);
  return { vao, count: index.length };
}

// ---------------------------------------------------------------- sky: aurora is drawn small and soft, stars and moon at full size
const FULL = `out vec2 c; void main(){ c = vec2(gl_VertexID & 1, gl_VertexID >> 1)*4. - 1.; gl_Position = vec4(c, .99999, 1); }`;
const RAY = `uniform vec4 X, Y, Z; vec3 ray(vec2 c){ return normalize(X.xyz*(c.x + X.w) + Y.xyz*(c.y + Y.w) + Z.xyz); }`;
const NOISE = `float h1(vec2 p){ p = fract(p*vec2(123.34, 345.45)); p += dot(p, p + 34.345); return fract(p.x*p.y); }
float n2(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3. - 2.*f); return mix(mix(h1(i), h1(i + vec2(1,0)), f.x), mix(h1(i + vec2(0,1)), h1(i + vec2(1,1)), f.x), f.y); }`;
export const NIGHT = `const vec3 MOON = vec3(.4695, .4950, .7311);                 // where the moonlight comes from
vec3 night(float y){ vec3 c = mix(vec3(.125,.235,.36), vec3(.040,.095,.215), smoothstep(-.02, .22, y)); c = mix(c, vec3(.014,.028,.085), smoothstep(.16, .85, y)); return mix(c, vec3(.24,.35,.48), smoothstep(.02, -.10, y)); }`;
export function sky(gl) {
  const W = 320, H = 200, glow = program(gl, FULL, RAY + NOISE + `in vec2 c; out vec4 o; uniform float t;
  void main(){ vec3 d = ray(c); vec3 a = vec3(0); if (d.y > .01) for (int i = 0; i < 26; i++) {                      // walk up through the curtains
      float k = float(i)/25., hgt = .75 + 1.25*k*k; vec2 p = d.xz*hgt/(d.y + .16); float w = n2(p*.55 + vec2(t*.015, 7.))*2.4;
      float r = abs(n2(vec2(p.x*.62 + w, p.y*.42 - t*.02)) - .5)*2.; r = pow(1. - r, 9.); r *= .55 + .75*n2(vec2(p.x*5.2 + w*2., t*.35));   // ridges, then fine rays along them
      vec3 col = mix(vec3(.12, 1., .55), vec3(.42, .28, 1.), smoothstep(.18, .85, k)); a += col*r*exp(-k*2.3)*smoothstep(0., .06, k + .03); }
    a *= .165*smoothstep(.015, .20, d.y); o = vec4(a/(1. + a*.45), 1); }`);
  const full = program(gl, FULL, RAY + NOISE + NIGHT + `in vec2 c; out vec4 o; uniform float t, stars; uniform sampler2D S; uniform vec3 M;
  void main(){ vec3 d = ray(c), col = night(d.y) + texture(S, c*.5 + .5).rgb;
    if (d.y > 0.) { vec3 q = d*190.; vec2 g = vec2(atan(d.x, -d.z)*95., d.y*110.), i = floor(g), f = fract(g) - .5; float r = h1(i); if (r > .90) { vec2 off = vec2(h1(i + 3.1), h1(i + 7.7))*.6 - .3; float b = (r - .90)*10.; col += vec3(.85,.93,1.)*smoothstep(.10 + .10*b, .0, length(f - off))*(.25 + .75*b)*smoothstep(.0, .12, d.y)*(.72 + .28*sin(t*(1. + r*3.) + r*90.))*stars; } }
    float m = dot(d, M); vec3 e = normalize(cross(M, vec3(0,1,0))), n = cross(e, M); vec2 s = vec2(dot(d, e), dot(d, n))/.052; float in_ = smoothstep(1.02, .97, length(s))*step(0., m);
    float crater = in_ > 0. ? n2(s*1.7 + 4.)*.6 + n2(s*4.1 + 9.)*.4 : 0.; vec3 mo = vec3(1.,.985,.93)*(.80 + .24*smoothstep(.35, .62, crater))*(1. - .16*dot(s, s)); col += vec3(.55,.68,.85)*(pow(max(m, 0.), 900.)*.45 + pow(max(m, 0.), 90.)*.10); col = mix(col, mo, in_);
    o = vec4(col + (h1(gl_FragCoord.xy) - .5)/255., 1); }`);
  const tex = gl.createTexture(), fb = gl.createFramebuffer(), vao = gl.createVertexArray(); gl.bindTexture(gl.TEXTURE_2D, tex); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, W, H, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
  for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
  gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  const aim = (p, c) => { gl.uniform4f(p.X, ...mul(c.r, c.t * c.aspect), -c.sx); gl.uniform4f(p.Y, ...mul(c.u, c.t), -c.sy); gl.uniform4f(p.Z, ...c.f, 0); };
  return (cam, t, w, h, moon = [.33, .42, -.845], stars = 1, last = false) => {              // last: draw it after the ground, only where nothing covers it
    gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND); gl.bindVertexArray(vao);
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.viewport(0, 0, W, H); gl.useProgram(glow.p); aim(glow, cam); gl.uniform1f(glow.t, t); gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, w, h); if (last) { gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LEQUAL); gl.depthMask(false); } gl.useProgram(full.p); aim(full, cam); gl.uniform1f(full.t, t); gl.uniform1f(full.stars, stars); gl.uniform3f(full.M, ...unit(moon)); gl.bindTexture(gl.TEXTURE_2D, tex); gl.drawArrays(gl.TRIANGLES, 0, 3); gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LESS); gl.depthMask(true);
  };
}

// ---------------------------------------------------------------- upright pictures (trees, mountains, flames, stickers)
export function cards(gl) {
  const p = program(gl, `uniform mat4 VP; uniform vec3 at, side, up; uniform vec4 uv; out vec2 u; out float d; void main(){ vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1); vec3 w = at + side*(c.x - .5) + up*c.y; u = mix(uv.xy, uv.zw, vec2(c.x, 1. - c.y)); gl_Position = VP*vec4(w, 1); d = gl_Position.w; }`,
    `uniform sampler2D S; uniform vec4 tint, haze; uniform float cut, foot; in vec2 u; in float d; out vec4 o; void main(){ vec4 t = texture(S, u); float a = t.a*tint.a*(foot > 0. ? smoothstep(1., 1. - foot, u.y) : 1.); if (a < cut) discard; vec3 c = mix(t.rgb*tint.rgb, haze.rgb, haze.a*(1. - exp(-d*d*1.1e-5)) ); o = vec4(c*a, a); }`), vao = gl.createVertexArray();
  return { begin(cam) { gl.useProgram(p.p); gl.bindVertexArray(vao); gl.uniformMatrix4fv(p.VP, false, cam.VP); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); },
    draw(tex, at, side, up, { uv = [0, 0, 1, 1], tint = [1, 1, 1, 1], haze = [0, 0, 0, 0], cut = .004, foot = 0 } = {}) { gl.bindTexture(gl.TEXTURE_2D, tex); gl.uniform3f(p.at, ...at); gl.uniform3f(p.side, ...side); gl.uniform3f(p.up, ...up); gl.uniform4f(p.uv, ...uv); gl.uniform4f(p.tint, ...tint); gl.uniform4f(p.haze, ...haze); gl.uniform1f(p.cut, cut); gl.uniform1f(p.foot, foot); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); } };
}

// ---------------------------------------------------------------- the snowboard
export const ENV = `vec3 env(vec3 d, float r){                 // what shiny things reflect: snow glow below, aurora above, the moon as a soft key light
  vec3 c = mix(vec3(.30,.40,.50), vec3(.035,.06,.13), smoothstep(-.45, .25 + r*.3, d.y)); float w = .16 + r*.5, y = d.y - .42 - .16*sin(d.x*3.1 + 1.); c += vec3(.10,.85,.62)*exp(-y*y/(w*w))*(.62 - r*.36);
  y = d.y - .10 - .12*sin(d.x*2.3 - .6); c += vec3(.36,.28,.95)*exp(-y*y/(w*w))*(.40 - r*.2); c += vec3(1.,.97,.9)*smoothstep(.93 - r*.55, .99 + r*.02, dot(d, normalize(vec3(-.45,.62,.64))))*(2.6 - r*2.2);
  return c + vec3(.5,.75,1.)*smoothstep(.80 - r*.4, .98, dot(d, normalize(vec3(.92,.12,.30))))*(1.1 - r*.6); }`;
export async function loadBoard(gl, base = '') {
  const [bytes, bmp] = await Promise.all([unzip(base + 'board.mesh'), picture(base + 'board.webp')]), c = columns(bytes), [n, nDeck, nStick, nAll] = c.words(4);
  const wide = [0, 1, 2, 3, 4].map(() => c.wide(n)), index = c.wide(nAll), { vao } = mesh(gl, wide, [0, 1, 2, 3, 4].map(() => c.byte(n)), index), tex = texture(gl, bmp, { srgb: true });
  const CENT = /*CENT*/[[-1,62.5,1.11],[-6.4,47.2,1.09],[6.4,46.4,1.11],[-5.5,6.6,1.66],[5.6,5.4,1.67],[-5.4,-5.6,1.68],[5.6,-6.4,1.67],[0.8,-63.6,0.97]]/*END*/, PLACE = /*PLACE*/[[[0.7,27.5,1.45],15],[[0.7,-27.5,1.47],-12]]/*END*/;          // sticker centres and binding places, written by mesh.py
  const main = program(gl, `layout(location=0) in vec3 p; layout(location=1) in vec2 u; layout(location=2) in vec3 n; layout(location=3) in float ao; layout(location=4) in float mat;
  uniform mat4 VP; uniform vec4 Q, T, B, K[8]; out vec3 N, P; out vec2 U; out float A, F; flat out int M;      // turn, place+scale, binding place+angle, stickers
  vec3 q(vec3 v){ return v + 2.*cross(Q.xyz, cross(Q.xyz, v) + Q.w*v); }
  void main(){ vec3 x = p/200., m = n/120.; M = int(mat + .5); F = 1.;
    if (B.w > -9.) { float c = cos(B.w), s = sin(B.w); mat2 r = mat2(c, s, -s, c); x.xy = r*x.xy; m.xy = r*m.xy; x += B.xyz; }
    if (M >= 10) { vec4 k = K[M-10]; float t = k.w; if (t <= 0.) { gl_Position = vec4(2, 2, 2, 1); return; } x = k.xyz + (x - k.xyz)*mix(2.1, 1., t); x.z += (1.-t)*(1.-t)*26.; F = smoothstep(0., .35, t); }
    N = q(m); P = q(x)*T.w + T.xyz; U = u/32767.; A = ao/127.; gl_Position = VP*vec4(P, 1); }`, `uniform sampler2D S; uniform vec3 eye, amb; uniform vec4 flat_; in vec3 N, P; in vec2 U; in float A, F; flat in int M; out vec4 o;` + ENV + `
  void main(){ if (flat_.a > 0.) { if (M >= 10) discard; o = vec4(flat_.rgb*flat_.a, flat_.a); return; }
    vec3 n = normalize(N), v = normalize(eye - P); vec4 t = vec4(1); vec3 a; float r = .5, f0 = .04, met = 0.;
    if (M == 0 || M == 3 || M >= 10) { t = texture(S, U); a = M == 0 ? pow(t.rgb, vec3(1.32))*1.12 : t.rgb; r = M == 0 ? .30 : M == 3 ? .22 : .38; }
    else if (M == 1) { a = vec3(.012); r = .35; } else if (M == 2) { a = vec3(.62); r = .28; met = 1.; } else if (M == 4) { a = vec3(.020,.021,.024); r = .46; } else if (M == 5) { a = vec3(.034,.035,.038); r = .85; } else { a = vec3(.42,.43,.45); r = .3; met = 1.; }
    float nv = max(dot(n, v), 0.), fr = pow(1. - nv, 5.); vec3 k = normalize(vec3(-.45,.62,.64)), e = normalize(vec3(.92,.12,.30));
    vec3 dif = mix(vec3(.13,.17,.23), vec3(.17,.24,.36), n.y*.5+.5)*A + amb*A + vec3(1.,.97,.9)*.78*max(dot(n,k),0.)*mix(A,1.,.35) + vec3(.35,.55,.8)*.38*max(dot(n,e),0.)*A;
    vec3 ks = mix(vec3(f0), a, met), spec = env(reflect(-v, n), r)*(ks + (max(vec3(1.-r), ks) - ks)*fr)*mix(A, 1., .2), c = a*(1.-met)*dif + spec*(met > .5 ? 1.4 : .72);
    c = c*(2.51*c + .03)/(c*(2.43*c + .59) + .14); float al = t.a*F; if (al < .02) discard; o = vec4(pow(clamp(c, 0., 1.), vec3(1./2.2))*al, al); }`);
  return { stickers: CENT.length, atlas: tex, center: CENT, parts: { vao, nDeck, nStick, nAll, place: PLACE },      // parts: for the game, which lights the board its own way
    // on: how far each sticker has landed (0..1). flat: draw one see-through colour instead, for shadows
    draw(cam, Q, at, scale, on, { amb = [0, 0, 0], flat = [0, 0, 0, 0], VP = cam.VP } = {}) {
      gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.bindVertexArray(vao); gl.useProgram(main.p); gl.bindTexture(gl.TEXTURE_2D, tex); gl.uniformMatrix4fv(main.VP, false, VP); gl.uniform3f(main.eye, ...cam.eye); gl.uniform3f(main.amb, ...amb); gl.uniform4f(main.flat_, ...flat); gl.uniform4f(main.Q, ...Q); gl.uniform4f(main.T, ...at, scale);
      gl.uniform4fv(main['K[0]'], CENT.flatMap((c, i) => [...c, on[i] < 1 ? 1 - (1 - on[i]) ** 3 : 1]));
      gl.uniform4f(main.B, 0, 0, 0, -99); gl.drawElements(gl.TRIANGLES, nDeck, gl.UNSIGNED_SHORT, 0);
      for (const [c, a] of PLACE) { gl.uniform4f(main.B, ...c, a * rad); gl.drawElements(gl.TRIANGLES, nAll - nStick, gl.UNSIGNED_SHORT, nStick * 2); }
      if (!flat[3]) { gl.uniform4f(main.B, 0, 0, 0, -99); gl.drawElements(gl.TRIANGLES, nStick - nDeck, gl.UNSIGNED_SHORT, nDeck * 2); }
    } };
}

// ---------------------------------------------------------------- falling snow: places come from the vertex number alone
export function snowfall(gl) {
  const p = program(gl, `uniform vec4 w; out float a; float h(float n){ return fract(sin(n*91.7)*4375.5); }
  void main(){ float i = float(gl_VertexID), d = .35 + .65*h(i+.3), y = fract(h(i) - w.x*(.03 + .05*d) + w.y*.55*d); gl_Position = vec4(fract(h(i+.7) + sin(w.x*.35 + i)*.018 + w.x*.006*d + w.z*d)*2.1 - 1.05, y*2.1 - 1.05, 0, 1); gl_PointSize = (1.4 + 3.6*d*d)*w.w; a = .25 + .6*d; }`,
    `in float a; out vec4 o; void main(){ float d = length(gl_PointCoord - .5); o = vec4(a*smoothstep(.5, .22, d)); }`), vao = gl.createVertexArray();
  return (time, scrolled, drift, ratio, count) => { gl.disable(gl.DEPTH_TEST); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.bindVertexArray(vao); gl.useProgram(p.p); gl.uniform4f(p.w, time, scrolled, drift, ratio); gl.drawArrays(gl.POINTS, 0, count); gl.enable(gl.DEPTH_TEST); };
}

// ---------------------------------------------------------------- the house: light and colour were baked in Blender, shine is added here
export async function loadHouse(gl, base = '') {
  const solid = program(gl, `layout(location=0) in vec3 p; layout(location=1) in vec2 u; layout(location=2) in vec3 n; layout(location=3) in float g; uniform mat4 VP; uniform vec4 T; out vec2 U; out vec3 N, P; out float G, Z; void main(){ P = p*T.w + T.xyz; Z = p.z*T.w; U = u/32764.; N = n; G = g/63.; gl_Position = VP*vec4(P, 1); }`,
    `uniform sampler2D S; uniform vec3 eye; uniform float lit; in vec2 U; in vec3 N, P; in float G, Z; out vec4 o;` + NIGHT + `
    void main(){ vec3 c = texture(S, U).rgb*lit, d = P - eye;
      if (G > .02) { vec3 n = normalize(N), v = normalize(d), r = reflect(v, n); float f = .04 + .96*pow(1. - max(dot(-v, n), 0.), 5.); vec3 e = mix(vec3(.30,.24,.18), vec3(.55,.50,.44), smoothstep(-.2, .9, r.y)) + vec3(1.,.86,.66)*pow(max(dot(r, normalize(vec3(-.25,.8,.55))), 0.), 24.)*1.6; c += e*lit*G*(f*.55 + .10*G)*(.35 + dot(c, vec3(.6))); }
      float m = length(d); c = mix(c, night(-.03), 1. - exp(-m*m*1.5e-4*smoothstep(1., 14., -Z))); o = vec4(c, 1); }`);
  const glow = program(gl, `uniform mat4 VP; uniform vec3 at, side, up; out vec2 u; void main(){ u = vec2(gl_VertexID & 1, gl_VertexID >> 1); gl_Position = VP*vec4(at + side*(u.x - .5) + up*u.y, 1); }`,
    `uniform float t, kind, lit; in vec2 u; out vec4 o; float h(vec2 p){ p = fract(p*vec2(123.34, 345.45)); p += dot(p, p + 34.345); return fract(p.x*p.y); } float n(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3. - 2.*f); return mix(mix(h(i), h(i + vec2(1,0)), f.x), mix(h(i + vec2(0,1)), h(i + vec2(1,1)), f.x), f.y); }
    void main(){ vec3 c; if (kind < .5) { vec2 p = u*2. - vec2(1., 0.); float w = n(vec2(p.x*3., p.y*2.2 - t*2.1))*.6 + n(vec2(p.x*7., p.y*4.6 - t*3.6))*.4, b = w*1.35 - p.y*.72 - abs(p.x)*(.55 + p.y*.55) + .12; b = smoothstep(.10, .62, b)*smoothstep(0., .10, u.y); c = mix(vec3(.95,.16,.02), vec3(1.,.78,.32), smoothstep(.2, .95, b))*b; }
      else { float s = abs(u.y - .5)*2./max(u.x, .02); c = vec3(.62,1.,.90)*smoothstep(1., .0, s)*(1. - u.x)*(1. - u.x)*.34*(.85 + .15*n(vec2(u.x*6. - t*.4, u.y*3.))); }
      o = vec4(c*lit, 0); }`);
  const quad = gl.createVertexArray();

  const NAMES = ['front', 'office', 'study', 'workshop', 'attic', 'vault', 'tower', 'yard'], SCREENS = /*SCREENS*/[{"img":"headshot","room":"front","at":[-3.07,1.31,-3.415],"side":[0.6,0.0,-0.0],"up":[0.0,0.8,-0.0],"uv":[0.0002,0.0,0.9998,1.0]},{"img":"freedom","room":"office","at":[1.1659,1.02,-2.9562],"side":[0.815,0.0,-0.2032],"up":[0.0,0.504,-0.0],"uv":[0.0,0.0,1.0,0.9997]},{"img":"bosatek","room":"office","at":[2.1,1.06,-3.0355],"side":[0.96,0.0,-0.0],"up":[0.0,0.576,-0.0],"uv":[0.0,0.0,1.0,0.9997]},{"img":"ezan","room":"office","at":[3.0341,1.02,-2.9562],"side":[0.815,0.0,0.2032],"up":[0.0,0.504,-0.0],"uv":[0.0,0.0,1.0,0.9997]},{"img":"redactor","room":"study","at":[-1.5,4.02,-2.9555],"side":[1.24,0.0,-0.0],"up":[0.0,0.744,-0.0],"uv":[0.0958,0.0,0.9042,1.0]},{"img":"loft","room":"workshop","at":[2.87,4.235,-3.415],"side":[1.72,0.0,-0.0],"up":[0.0,0.97,-0.0],"uv":[0.0307,0.0,0.9693,1.0]},{"img":"augur","room":"attic","at":[1.0183,6.9,-2.6356],"side":[0.838,0.0,0.0586],"up":[0.0,0.504,-0.0],"uv":[0.0306,0.0,0.9694,1.0]},{"img":"ironkeep","room":"vault","at":[1.9174,-2.47,-2.0956],"side":[0.9746,0.0,0.1024],"up":[0.0,0.588,-0.0],"uv":[0.0,0.0,1.0,0.8949]},{"img":"outpost","room":"tower","at":[-8.4,5.92,-2.8355],"side":[1.42,0.0,-0.0],"up":[0.0,0.852,-0.0],"uv":[0.031,0.0,0.969,1.0]}]/*END*/, tex = (u, depth) => picture(base + u).then(b => texture(gl, b, { depth })), card = cards(gl);
  const [bytes, shots, ...rooms] = await Promise.all([unzip(base + 'house/house.mesh'), Promise.all(SCREENS.map(s => tex(`img/${s.img}.webp`))), ...NAMES.map(n => tex(`house/${n}-1.webp`, 1.6))]), c = columns(bytes), parts = {}; c.words(1);
  for (const [k, name] of NAMES.entries()) { const [n, m] = c.words(2), place = c.floats(4), w = [0, 1, 2, 3, 4].map(() => c.wide(n)), index = c.wide(m), s = [0, 1, 2, 3].map(() => c.byte(n)); c.align(); parts[name] = { ...mesh(gl, w, [...s, new Int8Array(n)], index), place, tex: rooms[k], lit: 1, sharp: false }; }
  const put = (at, k, v) => add(at, v, k);
  return { parts,
    async sharpen(name) { const p = parts[name]; if (!p || p.sharp) return; p.sharp = true; try { texture(gl, await picture(`${base}house/${name}-2.webp`), { tex: p.tex, depth: 2.6 }); } catch { p.sharp = false; } },
    draw(cam, at, k, t, skip = []) {
      gl.disable(gl.BLEND); gl.useProgram(solid.p); gl.uniformMatrix4fv(solid.VP, false, cam.VP); gl.uniform3f(solid.eye, ...cam.eye);
      for (const [name, p] of Object.entries(parts)) { if (skip.includes(name)) continue; gl.uniform1f(solid.lit, p.lit); gl.uniform4f(solid.T, ...put(at, k, p.place), p.place[3] * k); gl.bindTexture(gl.TEXTURE_2D, p.tex); gl.bindVertexArray(p.vao); gl.drawElements(gl.TRIANGLES, p.count, gl.UNSIGNED_SHORT, 0); }
      card.begin(cam); SCREENS.forEach((s, i) => { if (skip.includes(s.room)) return; const l = parts[s.room].lit, w = s.img === 'headshot' ? [.80 * l, .74 * l, .68 * l, 1] : [.4 + .6 * l, .4 + .6 * l, .4 + .6 * l, 1]; card.draw(shots[i], put(at, k, s.at), mul(s.side, k), mul(s.up, k), { uv: s.uv, tint: w }); });
    },
    glow(cam, at, k, t, beam) {                          // the fire and the lookout's light: added on top, so they never darken anything
      gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); gl.useProgram(glow.p); gl.bindVertexArray(quad); gl.uniformMatrix4fv(glow.VP, false, cam.VP); gl.uniform1f(glow.t, t);
      const one = (kind, lit, a, s, u) => { gl.uniform1f(glow.kind, kind); gl.uniform1f(glow.lit, lit); gl.uniform3f(glow.at, ...put(at, k, a)); gl.uniform3f(glow.side, ...mul(s, k)); gl.uniform3f(glow.up, ...mul(u, k)); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); };
      one(0, parts.front.lit, [-.62, .16, -2.95], [.50, 0, 0], [0, .52, 0]); const b = Math.sin(t * .35) * .34 - .12, r = [Math.cos(b) * 15, Math.sin(b) * 4 - 1.2, 2.5]; one(1, beam, [-6.72 + r[0] / 2, 6.97 + r[1] / 2 - 2.6, -.88 + r[2] / 2], r, [0, 5.2, 0]);
    } };
}
