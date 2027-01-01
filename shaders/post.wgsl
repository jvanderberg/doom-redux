// Temporal upsampling, bloom, tone mapping, HUD and screen transitions.
@group(2) @binding(0) var t_a: texture_2d<f32>;
@group(2) @binding(1) var t_b: texture_2d<f32>;
@group(2) @binding(2) var t_c: texture_2d<f32>;
@group(2) @binding(3) var t_depth: texture_depth_2d;
@group(2) @binding(4) var t_overlay: texture_2d<f32>;

fn squash(c: vec3f) -> vec3f { return c / (1.0 + luma(c)); }
fn unsquash(c: vec3f) -> vec3f { return c / max(1.0 - luma(c), 1e-3); }

fn history(uv: vec2f) -> vec3f { // Catmull-Rom in five taps
  let size = F.out_size;
  let p = uv * size; let c = floor(p - 0.5) + 0.5; let f = p - c;
  let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
  let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
  let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
  let w3 = f * f * (-0.5 + 0.5 * f);
  let w12 = w1 + w2;
  let u0 = (c - 1.0) / size; let u3 = (c + 2.0) / size; let u12 = (c + w2 / w12) / size;
  var s = textureSampleLevel(t_b, clamp_sampler, vec2f(u12.x, u0.y), 0.0).rgb * w12.x * w0.y;
  s += textureSampleLevel(t_b, clamp_sampler, vec2f(u0.x, u12.y), 0.0).rgb * w0.x * w12.y;
  s += textureSampleLevel(t_b, clamp_sampler, u12, 0.0).rgb * w12.x * w12.y;
  s += textureSampleLevel(t_b, clamp_sampler, vec2f(u3.x, u12.y), 0.0).rgb * w3.x * w12.y;
  s += textureSampleLevel(t_b, clamp_sampler, vec2f(u12.x, u3.y), 0.0).rgb * w12.x * w3.y;
  let total = w12.x * w0.y + w0.x * w12.y + w12.x * w12.y + w3.x * w12.y + w12.x * w3.y;
  return max(s / total, vec3f(0.0));
}

@fragment fn resolve(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let uv = pos.xy / F.out_size;
  let at = (uv + F.jitter * vec2f(0.5, -0.5)) * F.size; // where this pixel sits in the jittered render
  let centre = vec2i(floor(at));
  var sum = vec3f(0.0); var weight = 0.0; var m = vec3f(0.0); var m2 = vec3f(0.0);
  var near = 0.0; var near_px = centre; var closest = 0.0;
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
    let q = clamp(centre + vec2i(x, y), vec2i(0), vec2i(F.size) - 1);
    let s = squash(textureLoad(t_a, q, 0).rgb);
    let off = vec2f(q) + 0.5 - at;
    let w = exp(-dot(off, off) * 2.6);
    sum += s * w; weight += w; m += s; m2 += s * s; closest = max(closest, w);
    let z = textureLoad(t_depth, q, 0);
    if (z > near) { near = z; near_px = q; }
  } }
  let now = sum / weight;
  let prev = uv + textureLoad(t_c, near_px, 0).rg;
  if (F.first_frame != 0u || any(prev < vec2f(0.0)) || any(prev > vec2f(1.0))) { return vec4f(unsquash(now), 1.0); }
  m /= 9.0;
  let dev = sqrt(max(m2 / 9.0 - m * m, vec3f(0.0))) * 1.25;
  let h = clamp(squash(history(prev)), m - dev, m + dev);
  return vec4f(unsquash(mix(h, now, mix(0.03, 0.11, closest))), 1.0);
}

@fragment fn bloom_down(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let size = vec2f(textureDimensions(t_a)); let uv = pos.xy * 2.0 / size; let p = 1.0 / size;
  var c = textureSampleLevel(t_a, clamp_sampler, uv, 0.0).rgb * 4.0;
  c += textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(1.0, 1.0), 0.0).rgb;
  c += textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(-1.0, 1.0), 0.0).rgb;
  c += textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(1.0, -1.0), 0.0).rgb;
  c += textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(-1.0, -1.0), 0.0).rgb;
  return vec4f(min(c / 8.0, vec3f(40.0)), 1.0);
}
@fragment fn bloom_up(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let size = vec2f(textureDimensions(t_a)); let uv = pos.xy * 0.5 / size; let p = 0.5 / size;
  var c = vec3f(0.0);
  c += textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(-2.0, 0.0), 0.0).rgb;
  c += textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(2.0, 0.0), 0.0).rgb;
  c += textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(0.0, -2.0), 0.0).rgb;
  c += textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(0.0, 2.0), 0.0).rgb;
  c += 2.0 * textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(1.0, 1.0), 0.0).rgb;
  c += 2.0 * textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(-1.0, 1.0), 0.0).rgb;
  c += 2.0 * textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(1.0, -1.0), 0.0).rgb;
  c += 2.0 * textureSampleLevel(t_a, clamp_sampler, uv + p * vec2f(-1.0, -1.0), 0.0).rgb;
  return vec4f(c / 12.0 * 0.85, 1.0);
}

fn aces(x: vec3f) -> vec3f { return clamp(x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14), vec3f(0.0), vec3f(1.0)); }

fn canvas(pixel: vec2f) -> vec4f { // the 320x200 layer with crisp but anti-aliased texel edges
  let q = (pixel - F.overlay.xy) / F.overlay.zw * vec2f(320.0, 200.0);
  if (any(q < vec2f(0.0)) || any(q >= vec2f(320.0, 200.0))) { return vec4f(0.0); }
  let scale = F.overlay.zw / vec2f(320.0, 200.0);
  let f = fract(q);
  let s = floor(q) + clamp(f * scale, vec2f(0.0), vec2f(0.5)) + clamp((f - 1.0) * scale + 0.5, vec2f(0.0), vec2f(0.5));
  return textureSampleLevel(t_overlay, clamp_sampler, s / vec2f(320.0, 200.0), 0.0);
}

// ---- heads-up display, drawn from distance fields so it is sharp at any size
fn seg(p: vec2f, a: vec2f, b: vec2f) -> f32 {
  let d = b - a;
  return length(p - a - d * clamp(dot(p - a, d) / max(dot(d, d), 1e-6), 0.0, 1.0));
}
fn rect(p: vec2f, half: vec2f, r: f32) -> f32 {
  let q = abs(p) - half + r;
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}
// One numeral in a 0.56 x 1 box centred on the origin, y down.
fn numeral(p0: vec2f, n: u32) -> f32 {
  const SHAPES = array<u32, 10>(0x3fu, 0x06u, 0x5bu, 0x4fu, 0x66u, 0x6du, 0x7du, 0x07u, 0x7fu, 0x6fu);
  let m = SHAPES[n];
  let p = vec2f(p0.x + p0.y * 0.12, p0.y); // slight slant
  let w = 0.25; let h = 0.44;
  if (n == 1u) { return seg(p, vec2f(0.05, -h), vec2f(0.05, h)) - 0.062; }
  var d = 9.0;
  if ((m & 1u) != 0u) { d = min(d, seg(p, vec2f(-w, -h), vec2f(w, -h))); }
  if ((m & 2u) != 0u) { d = min(d, seg(p, vec2f(w, -h), vec2f(w, 0.0))); }
  if ((m & 4u) != 0u) { d = min(d, seg(p, vec2f(w, 0.0), vec2f(w, h))); }
  if ((m & 8u) != 0u) { d = min(d, seg(p, vec2f(-w, h), vec2f(w, h))); }
  if ((m & 16u) != 0u) { d = min(d, seg(p, vec2f(-w, 0.0), vec2f(-w, h))); }
  if ((m & 32u) != 0u) { d = min(d, seg(p, vec2f(-w, -h), vec2f(-w, 0.0))); }
  if ((m & 64u) != 0u) { d = min(d, seg(p, vec2f(-w, 0.0), vec2f(w, 0.0))); }
  return d - 0.062;
}
// A number of height `size`, growing right from `at` (or left when `align` is 1). Distance in pixels.
fn number(p: vec2f, at: vec2f, size: f32, value: f32, align: f32) -> f32 {
  let v = u32(clamp(value, 0.0, 999.0));
  let digits = select(select(1u, 2u, v > 9u), 3u, v > 99u);
  let pitch = 0.80;
  let q = (p - at) / size;
  let x = q.x + align * f32(digits) * pitch;
  let slot = i32(floor(x / pitch));
  var d = 9.0;
  for (var s = max(slot - 1, 0); s <= min(slot + 1, i32(digits) - 1); s++) {
    var n = v;
    for (var k = s; k < i32(digits) - 1; k++) { n /= 10u; }
    d = min(d, numeral(vec2f(x - (f32(s) + 0.5) * pitch, q.y), n % 10u));
  }
  return d * size;
}
fn cover(d: f32) -> f32 { return clamp(0.5 - d, 0.0, 1.0); }

// HUD artwork (assets/hud.png, faces below it), in its own pixels; `k` is screen pixels per HUD unit.
const ART = vec2f(2048.0, 1840.0);
fn art(px: vec2f, k: f32) -> vec4f { return textureSampleLevel(t_c, clamp_sampler, px / ART, max(log2(8.0 / k), 0.0)); }
fn over(c: vec3f, paint: vec4f) -> vec3f { return mix(c, paint.rgb, paint.a); }

// Cast numerals, `tall` units high, centred on `at`.
fn figures(p: vec2f, at: vec2f, tall: f32, value: f32, k: f32) -> vec4f {
  let v = u32(clamp(value, 0.0, 999.0));
  let digits = select(select(1, 2, v > 9u), 3, v > 99u);
  let wide = tall * 0.75;
  let q = vec2f((p.x - at.x) / wide + f32(digits) * 0.5, (p.y - at.y) / tall + 0.5);
  let slot = i32(floor(q.x));
  if (slot < 0 || slot >= digits || q.y <= 0.0 || q.y >= 1.0) { return vec4f(0.0); }
  var n = v;
  for (var i = slot; i < digits - 1; i++) { n /= 10u; }
  n %= 10u;
  let inside = clamp(vec2f(fract(q.x), q.y), vec2f(0.01), vec2f(0.99));
  return art(vec2f(1152.0 + 96.0 * f32(n % 5u), 128.0 * f32(n / 5u)) + inside * vec2f(96.0, 128.0), k * tall / 16.0);
}

fn face(p: vec2f, k: f32, hit: f32, low: f32) -> vec3f { // p: 0..1 across the monitor
  let jolt = hit * vec2f(sin(F.time * 61.0), sin(F.time * 47.0)) * 0.03;
  let q = (p - 0.5) * (1.0 + 0.05 * dot(p - 0.5, p - 0.5)) * 0.97 + 0.5 + jolt;
  let spot = clamp(vec2f(q.x, 0.06 + q.y * 0.93), vec2f(0.01), vec2f(0.99)) * vec2f(192.0, 240.0);
  let cell = vec4f(F.hud_face.x % 10.0, floor(F.hud_face.x / 10.0), F.hud_face.y % 10.0, floor(F.hud_face.y / 10.0));
  let now = art(vec2f(0.0, 640.0) + cell.xy * vec2f(192.0, 240.0) + spot, k).rgb;
  let old = art(vec2f(0.0, 640.0) + cell.zw * vec2f(192.0, 240.0) + spot, k).rgb;
  var c = mix(old, now, smoothstep(0.0, 0.14, F.hud_face.z));
  // A helmet camera feed: fine lines, a rolling band, static when struck.
  c *= 0.90 + 0.10 * sin(p.y * 190.0);
  c *= 1.0 + 0.10 * smoothstep(0.12, 0.0, abs(fract(p.y - F.time * 0.16) - 0.5));
  let snow = fract(sin(dot(floor(p * vec2f(48.0, 54.0)) + f32(F.index % 97u), vec2f(12.9898, 78.233))) * 43758.5453);
  c = mix(c, vec3f(snow * 0.7, snow * 0.35, snow * 0.3), hit * hit * 0.2);
  c = mix(c, c * vec3f(1.35, 0.55, 0.5), low * (0.45 + 0.25 * sin(F.time * 7.0)));
  let e = abs(p - 0.5) * 2.0;
  c *= 1.0 - 0.55 * pow(max(e.x, e.y), 5.0);
  return c * 1.08 + 0.05 * smoothstep(0.35, 0.0, abs(p.x + p.y * 0.6 - 0.42)) * vec3f(0.7, 0.9, 1.0) * (1.0 - p.y);
}

fn hud(c0: vec3f, pixel: vec2f) -> vec3f {
  let u = F.out_size.y / 1000.0;
  let size = F.out_size / u;
  let p = pixel / u;
  var c = c0;
  let show = F.hud_more.y;
  let health = F.hud.x; let armor = F.hud.y; let ammo = F.hud.z;
  let white = vec3f(0.93, 0.95, 0.96);
  let low = smoothstep(36.0, 14.0, health);
  let hit = exp(-F.hud_more.z * 5.0) * step(0.001, F.time);
  let k = 3.5 * min(u, F.out_size.x / 1450.0);
  let left = (pixel - vec2f(4.0 * k, F.out_size.y - 41.0 * k)) / k;
  let right = (pixel - F.out_size + vec2f(144.0, 41.0) * k) / k;

  // Plates throw a soft shadow on the world behind.
  let drop = min(rect(left - vec2f(70.0, 21.0), vec2f(68.0, 18.0), 4.0), rect(right - vec2f(70.0, 21.0), vec2f(68.0, 18.0), 4.0));
  c *= 1.0 - 0.45 * smoothstep(7.0, -2.0, drop) * show;

  if (all(left > vec2f(0.0)) && all(left < vec2f(140.0, 38.0))) {
    let base = art(left * 8.0, k);
    var paint = base.rgb;
    let screen = (left - vec2f(4.0, 4.0)) / vec2f(27.0, 30.0);
    let pane = cover(rect(left - vec2f(17.5, 19.0), vec2f(13.0, 14.5), 1.0) * k);
    if (pane > 0.0) { paint = mix(paint, face(screen, k, hit, low), pane); }
    let beat = low * (0.5 + 0.5 * sin(F.time * 7.0));
    let life = figures(left, vec2f(60.0, 16.75), 19.0, health, k);
    paint = over(paint, vec4f(life.rgb * (1.0 + 0.9 * beat + 1.2 * hit), life.a));
    paint += vec3f(0.5, 0.02, 0.01) * (0.12 + 0.35 * max(beat, hit)) * smoothstep(20.0, 4.0, length((left - vec2f(60.0, 16.75)) * vec2f(0.7, 1.2))) * cover(rect(left - vec2f(60.0, 16.75), vec2f(23.2, 12.0), 1.0) * k);
    let plate = figures(left, vec2f(108.0, 16.75), 15.0, armor, k);
    paint = over(paint, vec4f(plate.rgb * select(0.35, 1.0, armor > 0.0), plate.a));
    // Key cards, lit when held.
    let keys = u32(F.hud.w);
    let hues = array<vec3f, 3>(vec3f(0.16, 0.42, 1.0), vec3f(1.0, 0.78, 0.12), vec3f(1.0, 0.12, 0.08));
    for (var i = 0u; i < 3u; i++) {
      let d = left - vec2f(132.4, 12.4 + 6.9 * f32(i));
      let slot = rect(d, vec2f(2.7, 2.7), 0.6);
      let held = ((keys >> i) & 1u) != 0u;
      paint = mix(paint, vec3f(0.02), cover(slot * k));
      let card = rect(d, vec2f(2.0, 2.0), 0.3);
      paint = mix(paint, hues[i] * select(0.12, 1.0 - 0.35 * step(0.6, d.y), held), cover(card * k));
      if (held) { paint += hues[i] * 0.3 * smoothstep(3.5, 0.0, slot); }
    }
    c = mix(c, paint, base.a * show);
  }

  if (all(right > vec2f(0.0)) && all(right < vec2f(140.0, 38.0))) {
    let base = art(right * 8.0 + vec2f(0.0, 304.0), k);
    var paint = base.rgb;
    let packed = u32(F.hud_face.w);
    let ready = packed % 16u; let owned = packed / 16u;
    for (var n = 2u; n <= 7u; n++) { // weapon slots, by the key that draws them
      let at = vec2f(18.9 + 10.1 * f32((n - 2u) % 3u), 10.6 + 12.4 * f32((n - 2u) / 3u));
      let d = right - at;
      if (any(abs(d) > vec2f(5.2, 6.4))) { continue; }
      let has = ((owned >> (n - 1u)) & 1u) != 0u; let held = ready == n - 1u;
      let box = rect(d, vec2f(4.4, 5.5), 0.7);
      paint = mix(paint, select(select(vec3f(0.035), vec3f(0.09, 0.085, 0.08), has), vec3f(0.42, 0.03, 0.02), held), cover(box * k));
      paint = mix(paint, select(vec3f(0.12), vec3f(0.95, 0.4, 0.2), held), cover((abs(box + 0.25) - 0.16) * k));
      let ink = select(select(vec3f(0.14), vec3f(1.0, 0.76, 0.2), has), vec3f(1.0, 0.95, 0.85), held);
      paint = mix(paint, ink, cover((numeral(d / 7.6 + vec2f(-0.0, 0.0), n) - 0.035) * 7.6 * k));
    }
    let spare = ammo / max(F.hud_more.x, 1.0);
    if (ammo >= 0.0) {
      let few = smoothstep(0.16, 0.04, spare) * (0.5 + 0.5 * sin(F.time * 7.0));
      let count = figures(right, vec2f(71.0, 16.75), 17.0, ammo, k);
      paint = over(paint, vec4f(count.rgb * (1.0 + 0.9 * few + 0.5 * max(F.hud_more.w, 0.0)), count.a));
      paint += vec3f(0.5, 0.02, 0.01) * (0.10 + 0.35 * few) * smoothstep(20.0, 4.0, length((right - vec2f(71.0, 16.75)) * vec2f(0.75, 1.2))) * cover(rect(right - vec2f(71.0, 16.75), vec2f(20.2, 12.0), 1.0) * k);
    }
    // Everything carried: bullets, shells, rockets, cells.
    let order = array<u32, 4>(0u, 1u, 3u, 2u);
    let tones = array<vec3f, 4>(vec3f(0.95, 0.70, 0.25), vec3f(0.95, 0.22, 0.12), vec3f(0.62, 0.66, 0.70), vec3f(0.30, 0.95, 0.40));
    for (var i = 0u; i < 4u; i++) {
      let y = 8.0 + 7.35 * f32(i);
      if (abs(right.y - y) > 3.6) { continue; }
      let stock = F.hud_stock[order[i]]; let limit = max(F.hud_limit[order[i]], 1.0);
      let uses = array<u32, 9>(9u, 0u, 1u, 0u, 2u, 3u, 3u, 9u, 1u);
      let current = uses[min(ready, 8u)] == i;
      let bright = select(select(0.25, 0.75, stock > 0.0), 1.0, current);
      let d = right - vec2f(102.0, y);
      var icon = rect(d + vec2f(0.6, 0.0), vec2f(1.7, 1.15), 0.2);
      icon = min(icon, select(rect(d - vec2f(1.9, 0.0), vec2f(0.5, 1.5), 0.1), max(abs(d.y) + (d.x - 1.1) * 0.55 - 1.15, abs(d.x - 2.3) - 1.2), i == 0u || i == 2u));
      paint = mix(paint, tones[i] * bright, cover(icon * k));
      let bar = right - vec2f(114.0, y);
      paint = mix(paint, vec3f(0.10), cover(rect(bar, vec2f(7.0, 1.1), 0.3) * k));
      let full = 14.0 * clamp(stock / limit, 0.0, 1.0);
      if (full > 0.0) { paint = mix(paint, tones[i] * bright * 0.85, cover(max(rect(bar, vec2f(7.0, 1.1), 0.3), bar.x + 7.0 - full) * k)); }
      paint = mix(paint, mix(vec3f(0.82, 0.78, 0.66), white, f32(current)) * max(bright, 0.42), cover(number(right, vec2f(134.0, y), 4.7, stock, 1.0) * k));
    }
    c = mix(c, paint, base.a * show);
  }
  // Crosshair: a dot and four ticks that jump apart with each shot.
  if (F.hud_more.w >= 0.0) {
    let d = p - size * 0.5;
    let gap = 7.0 + F.hud_more.w * 16.0;
    let a = abs(d);
    let ticks = min(seg(a, vec2f(gap, 0.0), vec2f(gap + 6.0, 0.0)), seg(a, vec2f(0.0, gap), vec2f(0.0, gap + 6.0)));
    let aim = min(ticks - 0.8, length(d) - 1.3);
    c = mix(c, vec3f(0.0), cover((aim - 1.2) * u) * show * 0.35);
    c = mix(c, white, cover(aim * u) * show * 0.8);
  }
  return c;
}

@fragment fn finish(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let over = canvas(pos.xy);
  if (F.classic != 0u) { return vec4f(over.rgb * over.a, 1.0); }
  let uv = pos.xy / F.out_size;
  var c = textureSampleLevel(t_a, clamp_sampler, uv, 0.0).rgb;
  // Undo a little of the softness temporal upsampling leaves behind.
  let p = 1.0 / F.out_size;
  let around = textureSampleLevel(t_a, clamp_sampler, uv + vec2f(p.x, 0.0), 0.0).rgb + textureSampleLevel(t_a, clamp_sampler, uv - vec2f(p.x, 0.0), 0.0).rgb
             + textureSampleLevel(t_a, clamp_sampler, uv + vec2f(0.0, p.y), 0.0).rgb + textureSampleLevel(t_a, clamp_sampler, uv - vec2f(0.0, p.y), 0.0).rgb;
  let sharp = squash(c) + (squash(c) - squash(around * 0.25)) * 0.35;
  c = unsquash(clamp(sharp, vec3f(0.0), vec3f(0.995)));
  c += textureSampleLevel(t_b, clamp_sampler, uv, 0.0).rgb * 0.05;
  let q = uv - 0.5;
  c *= F.exposure * (1.0 - dot(q, q) * 0.45);
  var s = pow(aces(c), vec3f(1.0 / 2.2));
  if (F.effect.x > 0.0) { // invulnerability: inverted greyscale, as the original colormap did
    let g = 1.0 - luma(s);
    s = mix(s, vec3f(g * g * 1.05, g * 1.0, g * 0.98), F.effect.x);
  }
  if (F.effect.y > 0.0) { s = mix(s, vec3f(luma(s)) * vec3f(0.75, 1.08, 0.72), 0.45 * F.effect.y); }
  // Damage and pickups: strongest at the edges so the action stays readable.
  let edge = smoothstep(0.1, 0.75, length(q * vec2f(1.0, 0.9)));
  s = mix(s, F.tint.rgb, F.tint.a * mix(0.35, 1.0, edge));
  // Close to death the edges throb.
  let dying = smoothstep(30.0, 8.0, F.hud.x) * F.hud_more.y;
  s = mix(s, vec3f(0.35, 0.0, 0.0), dying * edge * (0.35 + 0.2 * sin(F.time * 5.0)));
  if (F.hud_more.y > 0.0) { s = hud(s, pos.xy); }
  s *= F.effect.w;
  // A still dither, just enough to hide the steps between dark shades.
  s += (fract(52.9829189 * fract(dot(floor(pos.xy), vec2f(0.06711056, 0.00583715)))) - 0.5) / 255.0;
  return vec4f(mix(s, over.rgb, over.a), 1.0);
}

// Present, with the classic column melt when the game changes screens.
@fragment fn present(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let now = textureLoad(t_a, vec2i(pos.xy), 0);
  if (F.effect.z >= 1.0) { return now; }
  let col = floor(pos.x / F.out_size.x * 160.0);
  let wander = sin(col * 0.37) * 0.5 + sin(col * 0.113 + 2.0) * 0.5 + fract(sin(col * 91.7) * 4375.5) * 0.35;
  let t = max(F.effect.z * 1.55 - 0.18 * (wander + 1.0), 0.0);
  let y = pos.y - t * t * 1.6 * F.out_size.y;
  if (y < 0.0) { return now; }
  return textureLoad(t_b, vec2i(i32(pos.x), i32(y)), 0);
}
