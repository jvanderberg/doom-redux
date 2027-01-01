// Spatio-temporal filtering of the three noisy light buffers.
@group(2) @binding(0) var t_direct: texture_2d<f32>;
@group(2) @binding(1) var t_ambient: texture_2d<f32>;
@group(2) @binding(2) var t_specular: texture_2d<f32>; // half as wide when it comes straight from the tracer
@group(2) @binding(3) var t_geo: texture_2d<f32>;
@group(2) @binding(4) var h_direct: texture_2d<f32>;
@group(2) @binding(5) var h_ambient: texture_2d<f32>;
@group(2) @binding(6) var h_specular: texture_2d<f32>;
@group(2) @binding(7) var h_geo: texture_2d<f32>;
@group(2) @binding(8) var g_velocity: texture_2d<f32>;
@group(2) @binding(9) var g_normal: texture_2d<f32>;

struct Lights { @location(0) direct: vec4f, @location(1) ambient: vec4f, @location(2) specular: vec4f }

var<private> peak: f32; // brightest neighbour seen by the last clamp_to()
fn clamp_to(tex: texture_2d<f32>, size: vec2i, px: vec2i, v: vec3f, k: f32) -> vec3f {
  var m = vec3f(0.0); var m2 = vec3f(0.0); peak = 0.0;
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
    let s = textureLoad(tex, clamp(px + vec2i(x, y), vec2i(0), size - 1), 0).rgb;
    m += s; m2 += s * s;
    if (x != 0 || y != 0) { peak = max(peak, luma(s)); }
  } }
  m /= 9.0;
  let dev = sqrt(max(m2 / 9.0 - m * m, vec3f(0.0))) * k + 0.01;
  return clamp(v, m - dev, m + dev);
}

fn clamp_share(px: vec2i, v: vec4f, k: f32) -> vec4f {
  var m = vec4f(0.0); var m2 = vec4f(0.0);
  for (var y = -2; y <= 2; y++) { for (var x = -2; x <= 2; x++) { // every other one will do, as on a chessboard
    if (((x + y) & 1) != 0) { continue; }
    let s = textureLoad(t_direct, clamp(px + vec2i(x, y), vec2i(0), vec2i(F.size) - 1), 0);
    m += s; m2 += s * s;
  } }
  m /= 13.0;
  let dev = sqrt(max(m2 / 13.0 - m * m, vec4f(0.0))) * k + 0.02;
  return clamp(v, m - dev, m + dev);
}

// A pixel brighter than everything around it is a stray ray, not a detail.
fn calm(v: vec3f) -> vec3f { return v * min(1.0, peak / max(luma(v), 1e-4)); }

// The bounce light sample near this pixel that best belongs to its surface.
fn bounce_at(px: vec2i, geo: vec4f) -> vec3f {
  let top = vec2i(F.size) / 2 - 1; let off = bounce_offset();
  let home = clamp((px - off + 1) / 2, vec2i(0), top);
  var sum = vec3f(0.0); var total = 0.0;
  for (var i = 0; i < 5; i++) {
    let q = clamp(home + vec2i(select(0, i * 2 - 3, i == 1 || i == 2), select(0, i * 2 - 7, i >= 3)), vec2i(0), top);
    let g = textureLoad(t_geo, min(q * 2 + off, vec2i(F.size) - 1), 0);
    let fit = pow(max(dot(g.xyz, geo.xyz), 0.0), 8.0) * exp(-abs(g.w - geo.w) / (1.0 + geo.w * 0.03));
    let w = fit * select(0.35, 1.0, i == 0) + 1e-5;
    sum += textureLoad(t_ambient, q, 0).rgb * w; total += w;
  }
  return sum / total;
}

@fragment fn temporal(@builtin(position) pos: vec4f) -> Lights {
  let px = vec2i(pos.xy);
  var o: Lights;
  let d = textureLoad(t_direct, px, 0);
  // Every other frame a pixel has no reflection ray of its own and keeps what it had.
  let half_px = vec2i(px.x / 2, px.y); let half_size = vec2i((i32(F.size.x) + 1) / 2, i32(F.size.y)); let own = all(mirror_pixel(half_px) == px);
  let s = textureLoad(t_specular, half_px, 0).rgb;
  let geo = textureLoad(t_geo, px, 0);
  let a = bounce_at(px, geo);
  let prev = (pos.xy / F.size + textureLoad(g_velocity, px, 0).rg) * F.prev_size - 0.5;
  let base = vec2i(floor(prev)); let f = fract(prev);
  var hd = vec4f(0.0); var ha = vec4f(0.0); var hs = vec4f(0.0); var sum = 0.0;
  if (F.first_frame == 0u && geo.w < 1e5) {
    for (var i = 0; i < 4; i++) {
      let q = base + vec2i(i & 1, i >> 1u);
      if (any(q < vec2i(0)) || any(q >= vec2i(F.prev_size))) { continue; }
      let g = textureLoad(h_geo, q, 0);
      if (abs(g.w - geo.w) > 4.0 + geo.w * 0.06 || dot(g.xyz, geo.xyz) < 0.85) { continue; }
      let w = (select(1.0 - f.x, f.x, (i & 1) == 1)) * (select(1.0 - f.y, f.y, (i >> 1u) == 1)) + 1e-4;
      hd += textureLoad(h_direct, q, 0) * w;
      ha += textureLoad(h_ambient, q, 0) * w;
      hs += textureLoad(h_specular, q, 0) * w;
      sum += w;
    }
  }
  if (sum < 0.01) { // just came into view: nothing to average with but the neighbours
    let near_d = clamp_share(px, d, 0.4); let near_s = clamp_to(t_specular, half_size, half_px, s, 0.2);
    o.direct = near_d; o.ambient = vec4f(a, 1.0); o.specular = vec4f(near_s, 1.0);
    return o;
  }
  hd /= sum; ha /= sum; hs /= sum;
  let n = ha.a + 1.0;
  var spec = vec3f(0.0);
  if (any(hs.rgb + s > vec3f(0.0))) { // most surfaces are dull
    let old = clamp_to(t_specular, half_size, half_px, hs.rgb, 1.0);
    spec = mix(old, calm(s), select(0.0, 1.0 / clamp(n * 0.5, 1.0, 16.0), own));
  }
  o.direct = mix(clamp_share(px, hd, 1.0), d, 1.0 / min(n, 16.0));
  o.ambient = vec4f(mix(clamp_to(t_ambient, vec2i(F.size) / 2, px / 2, ha.rgb, 1.6), a, 1.0 / min(n, 40.0)), min(n, 64.0));
  o.specular = vec4f(spec, 1.0);
  return o;
}

struct Step { size: i32, p0: i32, p1: i32, p2: i32 }
@group(3) @binding(0) var<uniform> S: Step;

// How much a neighbour lies on the same surface, by orientation and perspective-linear depth.
fn surface_weight(g: vec4f, geo: vec4f) -> f32 {
  let x = max(dot(g.xyz, geo.xyz), 0.0); let x2 = x * x; let x4 = x2 * x2; let x8 = x4 * x4;
  let same = x8 * x8 * x8;
  let plane = 0.6 + geo.w * 0.004 * f32(S.size);
  return same * exp(-abs(1.0 / g.w - 1.0 / geo.w) * geo.w * geo.w / (plane * 6.0));
}

// These passes filter everything; shadows and highlights stop there. The first looks at all eight neighbours,
// the next at the four beside it and the last at the four across its corners.
@fragment fn atrous(@builtin(position) pos: vec4f) -> Lights {
  let px = vec2i(pos.xy);
  let d0 = textureLoad(t_direct, px, 0); let a0 = textureLoad(t_ambient, px, 0); let s0 = textureLoad(t_specular, px, 0);
  let geo = textureLoad(t_geo, px, 0);
  var o: Lights; o.direct = d0; o.ambient = a0; o.specular = s0;
  if (geo.w > 1e5) { return o; }
  let nr = textureLoad(g_normal, px, 0);
  var d = d0; var a = a0.rgb; var s = s0.rgb; var wd = 1.0; var wa = 1.0; var ws = 1.0;
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
    if ((x == 0 && y == 0) || (S.size == 2 && ((x + y) & 1) == 0) || (S.size == 4 && ((x + y) & 1) != 0)) { continue; }
    let q = px + vec2i(x, y) * S.size;
    if (any(q < vec2i(0)) || any(q >= vec2i(F.size))) { continue; }
    let w = surface_weight(textureLoad(t_geo, q, 0), geo) * select(0.5, 0.25, x != 0 && y != 0);
    if (w < 1e-4) { continue; }
    a += textureLoad(t_ambient, q, 0).rgb * w; wa += w;
    let wn = w * pow(max(dot(textureLoad(g_normal, q, 0).xyz, nr.xyz), 0.0), 40.0);
    // Bumps are in the exact part, so shadows may be smoothed right across them.
    let qd = textureLoad(t_direct, q, 0);
    let apart = abs(qd - d0);
    let wl = w * exp(-(max(apart.r, max(apart.g, apart.b)) + apart.a * 0.5) * 3.0);
    d += qd * wl; wd += wl;
    s += textureLoad(t_specular, q, 0).rgb * wn; ws += wn;
  } }
  o.direct = d / wd; o.ambient = vec4f(a / wa, a0.a); o.specular = vec4f(s / ws, s0.a);
  return o;
}

@fragment fn atrous_ambient(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let px = vec2i(pos.xy);
  let a0 = textureLoad(t_ambient, px, 0);
  let geo = textureLoad(t_geo, px, 0);
  if (geo.w > 1e5) { return a0; }
  var a = a0.rgb; var wa = 1.0;
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
    let q = px + vec2i(x, y) * S.size;
    if ((x == 0 && y == 0) || any(q < vec2i(0)) || any(q >= vec2i(F.size))) { continue; }
    let w = surface_weight(textureLoad(t_geo, q, 0), geo) * select(0.5, 0.25, x != 0 && y != 0);
    a += textureLoad(t_ambient, q, 0).rgb * w; wa += w;
  } }
  return vec4f(a / wa, a0.a);
}
