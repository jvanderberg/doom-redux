// Direct light with traced soft shadows, one bounce of traced ambient, and reflections.
@group(2) @binding(0) var g_albedo: texture_2d<f32>;
@group(2) @binding(1) var g_normal: texture_2d<f32>;
@group(2) @binding(2) var g_id: texture_2d<u32>;
@group(2) @binding(3) var g_depth: texture_depth_2d;

const BOUNCE = 0.45;

// Lamps are added up exactly; only what depends on random rays goes through the filters, and all of
// that is a share of the exact sum. So an unshadowed highlight is perfectly steady.
struct LightOut {
  @location(0) direct: vec4f,   // tint of the light that arrives, relative to `lit.a`; share of the highlight left
  @location(1) geo: vec4f,      // geometric normal, view depth
  @location(2) lit: vec4f,      // unshadowed highlight, unshadowed diffuse strength
}
fn mean3(c: vec3f) -> f32 { return dot(c, vec3f(1.0 / 3.0)); }

fn unpack_normal(id: u32) -> vec3f {
  let o = vec2f(f32(id >> 24u), f32((id >> 16u) & 255u)) / 254.0 * 2.0 - 1.0;
  var n = vec3f(o, 1.0 - abs(o.x) - abs(o.y));
  let t = max(-n.z, 0.0);
  n = vec3f(n.xy + select(vec2f(t), vec2f(-t), n.xy >= vec2f(0.0)), n.z);
  return normalize(n);
}

fn ggx(n: vec3f, v: vec3f, l: vec3f, rough: f32, f0: vec3f) -> vec3f {
  let h = normalize(v + l);
  let a = rough * rough; let a2 = a * a;
  let nh = max(dot(n, h), 0.0); let nl = max(dot(n, l), 0.0); let nv = max(dot(n, v), 0.05);
  let q = nh * nh * (a2 - 1.0) + 1.0;
  let vis = 0.25 / (mix(nl, 1.0, a * 0.5) * mix(nv, 1.0, a * 0.5) + 1e-3);
  let x = 1.0 - max(dot(h, v), 0.0); let x2 = x * x;
  let f = f0 + (1.0 - f0) * (x2 * x2 * x);
  return f * min(a2 / (q * q), 60.0) * vis * nl;
}

// Billboards are thin: light wraps around them so back-lit monsters keep a rim.
fn facing(nl: f32, flat_card: bool) -> f32 { return max(select(nl, (nl + 0.35) / 1.35, flat_card), 0.0); }

// A lamp skimming along a surface reaches only the tips of its bumps, as broken bright lines. Fade it out with the surface itself.
fn skim(ng: vec3f, l: vec3f, flat_card: bool) -> f32 { return select(smoothstep(-0.02, 0.14, dot(ng, l)), 1.0, flat_card); }

@fragment fn fs(@builtin(position) pos: vec4f) -> LightOut {
  let px = vec2i(pos.xy);
  var o: LightOut;
  let id = textureLoad(g_id, px, 0).r;
  let flags = (id >> 12u) & 15u;
  let ng = unpack_normal(id);
  if ((flags & 1u) != 0u) { o.geo = vec4f(ng, 1e6); return o; }
  seed(vec2u(px), 1u);
  let depth = textureLoad(g_depth, px, 0);
  let ndc = pos.xy / F.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0) - F.jitter;
  let wp = F.inv_view_proj * vec4f(ndc, depth, 1.0);
  let p = wp.xyz / wp.w;
  let nr = textureLoad(g_normal, px, 0);
  let am = textureLoad(g_albedo, px, 0);
  let n = nr.xyz; let rough = max(nr.w, 0.04);
  let view = F.eye - p; let dist = length(view); let v = view / dist;
  let weapon = (flags & 2u) != 0u;
  let model = (flags & 8u) != 0u;
  var self_sprite = (id & 4095u) - 1u; // wraps to NO_SPRITE for walls
  if ((id & 4095u) == 0u) { self_sprite = NO_SPRITE; }
  let f0 = mix(vec3f(0.04), am.rgb, am.a);
  let start = p + ng * 0.35 + v * 0.1;

  // The player's own billboard must not shade the gun it is holding.
  if (weapon) { self_sprite = F.player_sprite; }

  // Bumps finer than a pixel would flash as single points of light; spread them into a duller, steady sheen.
  var lean = n; var count = 1.0;
  for (var i = 0; i < 4; i++) {
    let q = clamp(px + vec2i(select(0, i * 2 - 1, i < 2), select(0, i * 2 - 5, i >= 2)), vec2i(0), vec2i(F.size) - 1);
    let m = textureLoad(g_normal, q, 0).xyz;
    if (dot(m, ng) > 0.3 && dot(m, n) > 0.2) { lean += m; count += 1.0; }
  }
  let spread = 1.0 - length(lean) / count;
  let gloss_rough = pow(min(pow(max(rough, 0.2), 4.0) + min(spread * 2.5, 0.35), 1.0), 0.25);

  var arrived = vec3f(0.0);  // diffuse light that got through, except from sampled lamps
  var steady = 0.0;          // strength of the sources behind `arrived`, had nothing been in the way
  var sheen = vec3f(0.0); var sheen_left = 0.0;
  // Glowing things would otherwise be lit by the lamp inside them.
  let lamp = !weapon && self_sprite != NO_SPRITE && (!model || (sprites[self_sprite].flags & SPR_GLOW) != 0u);
  let flat_card = (id & 4095u) != 0u && !model;
  if (F.effect.y > 0.0) { arrived += vec3f(0.35) * F.effect.y; steady = mean3(arrived); } // light amplification visor
  let sun = dot(n, F.sun_dir) * skim(ng, F.sun_dir, flat_card);
  if (sun > 0.0 && luma(F.sun_color) > 0.0) {
    var seen = 0.0;
    if (sun_near(start) && sun_visible(start, self_sprite)) { seen = 1.0; }
    arrived += F.sun_color * sun * seen; steady += mean3(F.sun_color) * sun;
    sheen = F.sun_color * ggx(n, v, F.sun_dir, gloss_rough, f0) * skim(ng, F.sun_dir, flat_card); sheen_left = mean3(sheen) * seen;
  }
  var total = 0.0;
  let c = cell_of(p.xy);
  if (cell_ok(c)) {
    let base = cell_base(c);
    let first = grid[base + 4u]; let last = first + min(grid[base + 5u], 24u);
    var sum = vec2f(0.0); var pick = vec3u(NO_SPRITE); var u = vec3f(rand(), 0.0, rand()); u.y = fract(u.x + 0.5);
    for (var k = first; k < last; k++) {
      let l = lights[grid[k]];
      if (l.owner == self_sprite && lamp) { arrived += l.color * 0.15; steady += mean3(l.color) * 0.15; continue; }
      let to = l.pos - p;
      let d2 = max(dot(to, to), 1.0);
      if (d2 > l.radius * l.radius || (l.owner <= OWNER_POOL && l.owner >= OWNER_VAULT && (flags & 4u) != 0u)) { continue; } // a pit does not light itself
      let ld = to * inverseSqrt(d2); let graze = skim(ng, ld, flat_card);
      if (graze <= 0.0) { continue; }
      let power = arriving(l, to, d2) * graze;
      let shine = l.color * power * ggx(n, v, ld, gloss_rough, f0);
      let w = vec2f(facing(dot(n, ld), flat_card) * power * mean3(l.color), mean3(shine));
      sum += w;
      let p = w.xxy / max(sum.xxy, vec3f(1e-12)); let take = u < p;
      pick = select(pick, vec3u(grid[k]), take);
      u = select((u - p) / max(1.0 - p, vec3f(1e-6)), u / max(p, vec3f(1e-6)), take); sheen += shine;
    }
    // Shadow rays go to lamps in proportion to what they add, evenly spread over the sum.
    total = sum.x;
    let rays = select(1.0, 2.0, total > 0.06);
    if (rays < 1.5) { pick.y = NO_SPRITE; }
    if (sum.y < 0.004) { pick.z = NO_SPRITE; sheen_left += sum.y; }
    var clear = vec3f(0.0);
    for (var j = 0; j < 3; j++) {
      if (pick[j] == NO_SPRITE || (j == 1 && total < 0.0004)) { continue; }
      if (j > 0 && pick[j] == pick.x) { clear[j] = clear.x; }
      else if (j == 2 && pick.z == pick.y) { clear.z = clear.y; }
      else {
        let l = lights[pick[j]];
        let jitter = (vec3f(rand(), rand(), rand()) - 0.5) * select(vec3f(9.0), vec3f(64.0, 64.0, 6.0), l.owner <= OWNER_POOL && l.owner >= OWNER_VAULT);
        clear[j] = select(1.0, 0.0, occluded(start, l.pos + jitter, l.owner, self_sprite));
      }
      if (j < 2) { let hue = lights[pick[j]].color; arrived += hue / max(mean3(hue), 1e-5) * clear[j] * total / rays; }
      else { sheen_left += sum.y * clear.z; }
    }
  }
  let strength = steady + total;
  let bright = mean3(sheen);
  o.direct = vec4f(arrived / max(strength, 1e-5), min(sheen_left / max(bright, 1e-5), 1.0));
  o.lit = vec4f(sheen * min(1.0, 4.0 / max(bright, 1e-5)), strength);

  o.geo = vec4f(ng, dot(p - F.eye, F.forward));
  return o;
}

// Reflections for anything polished or wet, at half the width; see mirror_pixel().
@fragment fn mirror(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let px = min(mirror_pixel(vec2i(pos.xy)), vec2i(F.size) - 1);
  let id = textureLoad(g_id, px, 0).r;
  let flags = (id >> 12u) & 15u;
  let nr = textureLoad(g_normal, px, 0); let am = textureLoad(g_albedo, px, 0);
  let n = nr.xyz; let rough = max(nr.w, 0.04);
  let gloss = smoothstep(0.42, 0.15, rough);
  if ((flags & 1u) != 0u || (gloss <= 0.0 && am.a <= 0.6)) { return vec4f(0.0); }
  seed(vec2u(px), 3u);
  let ng = unpack_normal(id);
  let ndc = (vec2f(px) + 0.5) / F.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0) - F.jitter;
  let wp = F.inv_view_proj * vec4f(ndc, textureLoad(g_depth, px, 0), 1.0);
  let p = wp.xyz / wp.w;
  let v = normalize(F.eye - p);
  var self_sprite = select((id & 4095u) - 1u, NO_SPRITE, (id & 4095u) == 0u);
  if ((flags & 2u) != 0u) { self_sprite = F.player_sprite; }
  let start = p + ng * 0.35 + v * 0.1;
  let f0 = mix(vec3f(0.04), am.rgb, am.a);
  let a = rough * rough; let u = rand(); let phi = rand() * 2.0 * PI;
  let ct = sqrt((1.0 - u) / (1.0 + (a * a - 1.0) * u)); let st = sqrt(max(1.0 - ct * ct, 0.0));
  let hv = basis(n) * vec3f(st * cos(phi), st * sin(phi), ct);
  var r = reflect(-v, hv);
  if (dot(r, ng) < 0.02) { r = normalize(r + ng * (0.03 - dot(r, ng))); }
  let h = trace(start, r, 6000.0, true, self_sprite, 0.0);
  let f = f0 + (1.0 - f0) * pow(1.0 - max(dot(n, v), 0.0), 5.0);
  let lod = clamp(log2(h.t * 0.01) + rough * 5.0, 0.0, 6.0);
  return vec4f(min(radiance(h, start, r, lod, true), vec3f(mix(5.0, 0.9, smoothstep(0.08, 0.32, rough)))) * f * max(gloss, am.a * 0.6), 1.0);
}

// Bounce light at half resolution: soft enough that the filters restore the rest.
@fragment fn bounce(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let px = min(vec2i(pos.xy) * 2 + bounce_offset(), vec2i(F.size) - 1);
  let id = textureLoad(g_id, px, 0).r;
  let flags = (id >> 12u) & 15u;
  if ((flags & 1u) != 0u) { return vec4f(0.0); }
  seed(vec2u(px), 9u);
  let ng = unpack_normal(id);
  let ndc = (vec2f(px) + 0.5) / F.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0) - F.jitter;
  let wp = F.inv_view_proj * vec4f(ndc, textureLoad(g_depth, px, 0), 1.0);
  let p = wp.xyz / wp.w;
  let n = textureLoad(g_normal, px, 0).xyz;
  var self_sprite = select((id & 4095u) - 1u, NO_SPRITE, (id & 4095u) == 0u);
  if ((flags & 2u) != 0u) { self_sprite = F.player_sprite; }
  let start = p + ng * 0.35 + normalize(F.eye - p) * 0.1;
  // Ambient: one cosine-weighted ray. Near hits count less, which is ambient occlusion.
  let gd = cosine_dir(n);
  let gi_dir = select(reflect(gd, ng), gd, dot(gd, ng) > 0.0);
  let h = trace(start, gi_dir, 4000.0, true, self_sprite, 0.0);
  let open = 1.0 - exp(-h.t / 22.0);
  var gi = radiance(h, start, gi_dir, 4.0, true);
  // Only what lamps, sun and glowing things delivered over there comes back. Textures painted in 1993
  // are darker than real walls, so surfaces reflect as if they were moderately pale.
  if (h.kind != HIT_SKY && h.kind != HIT_NONE) {
    let listed = h.kind != HIT_SPRITE && (tex_info[h.tex].listed > 0.0 || is_plasma(h)); // already counted as a lamp
    gi = (gi - emitted) / max(base_luma(h), 0.04) * BOUNCE * mix(0.5, 1.0, open) + emitted * select(1.0, 0.2, listed);
  }
  gi = min(gi, vec3f(5.0));
  return vec4f(gi, 1.0);
}
