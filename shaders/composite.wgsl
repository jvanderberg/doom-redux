// Volumetric light, final shading, and the forward layer (particles, spectres).
@group(2) @binding(0) var g_albedo: texture_2d<f32>;
@group(2) @binding(1) var g_normal: texture_2d<f32>;
@group(2) @binding(2) var g_emissive: texture_2d<f32>;
@group(2) @binding(3) var g_id: texture_2d<u32>;
@group(2) @binding(4) var g_depth: texture_depth_2d;
@group(2) @binding(5) var t_direct: texture_2d<f32>;
@group(2) @binding(6) var t_ambient: texture_2d<f32>;
@group(2) @binding(7) var t_specular: texture_2d<f32>;
@group(2) @binding(8) var t_fog: texture_2d<f32>;
@group(2) @binding(9) var t_scene: texture_2d<f32>;
@group(2) @binding(10) var t_lit: texture_2d<f32>;

fn world_pos(pixel: vec2f, depth: f32) -> vec3f {
  let ndc = pixel / F.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0) - F.jitter;
  let p = F.inv_view_proj * vec4f(ndc, max(depth, 1e-5), 1.0);
  return p.xyz / p.w;
}

// Half resolution. The air is thick with drifting dust: lamps get halos, openings get shafts, pits fume.
@fragment fn fog(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let px = min(vec2i(pos.xy) * 2, vec2i(F.size) - 1);
  seed(vec2u(pos.xy), 5u);
  map_only = true;
  let end = world_pos(vec2f(px) + 0.5, textureLoad(g_depth, px, 0));
  let ray = end - F.eye;
  let is_sky = ((textureLoad(g_id, px, 0).r >> 12u) & 1u) != 0u;
  let dist = select(min(length(ray), 1400.0), 1400.0, is_sky);
  let d = normalize(ray);
  const STEPS = 6;
  let dt = dist / f32(STEPS);
  var scatter = vec3f(0.0); var trans = 1.0;
  let offset = rand();
  for (var i = 0; i < STEPS; i++) {
    let p = F.eye + d * (f32(i) + offset) * dt;
    let c = cell_of(p.xy);
    if (!cell_ok(c)) { break; }
    let base = cell_base(c);
    var l_in = vec3f(0.0);
    // One shadow ray per step, aimed at a light picked in proportion to what it would add here.
    // Picking evenly instead leaves visible blotches around every lamp.
    let first = grid[base + 4u]; let last = first + min(grid[base + 5u], 24u);
    var total = 0.0; var pick = 0u; var add = vec3f(0.0); var u = rand();
    for (var k = first; k < last; k++) {
      let li = lights[grid[k]];
      let to = li.pos - p; let d2 = dot(to, to);
      if (d2 >= li.radius * li.radius) { continue; }
      // A muzzle flash sits in front of the eye; at full strength it would just white out the view.
      var share = select(select(0.032, 0.012, li.owner == F.player_sprite), 0.012, li.owner >= OWNER_TUBE);
      if (li.owner == OWNER_POOL) { share = 0.014 * (1.0 + 4.0 * exp(min(to.z, 0.0) / 24.0)); } // fumes lie low
      if (li.owner == OWNER_VAULT) { share = 0.014; }
      let e = li.color * arriving(li, to, d2) * share;
      let w = luma(e);
      total += w;
      let part = w / max(total, 1e-12);
      if (u < part) { pick = grid[k]; add = e / max(w, 1e-6); u /= part; } else { u = (u - part) / (1.0 - part); }
    }
    let chance = clamp(total * 4.0, 0.15, 1.0);
    if (total > 1e-4 && rand() <= chance && !occluded(p, lights[pick].pos, lights[pick].owner, NO_SPRITE)) { l_in += add * total / chance; }
    l_in += add * total * 0.2; // what the dust itself passes on
    if (luma(F.sun_color) > 0.0 && (i & 1) == i32(F.index & 1u) && sun_near(p)) {
      if (trace(p, F.sun_dir, 20000.0, false, NO_SPRITE, 0.0).kind == HIT_SKY) {
        let g = 0.6; let mu = dot(d, F.sun_dir);
        l_in += F.sun_color * 0.45 * (0.35 + 0.65 * (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * mu, 1.5) * 0.25);
      }
    }
    // Banks of it drift through the rooms.
    let bank = noise3(p * vec3f(0.011, 0.011, 0.017) + vec3f(F.time * 0.05, F.time * 0.032, -F.time * 0.02));
    let density = 0.00085 * (0.45 + 1.1 * bank);
    scatter += l_in * trans * density * dt;
    trans *= exp(-density * 0.5 * dt);
  }
  return vec4f(scatter, trans);
}

// Averages the haze over time. Inputs here: t_direct = velocity, t_ambient = last frame's haze, t_fog = this frame's.
@fragment fn fog_blend(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let c = vec2i(pos.xy); let top = vec2i(F.size) / 2 - 1;
  var m = vec4f(0.0); var m2 = vec4f(0.0);
  for (var y = -2; y <= 2; y++) { for (var x = -2; x <= 2; x++) {
    let s = textureLoad(t_fog, clamp(c + vec2i(x, y), vec2i(0), top), 0);
    m += s; m2 += s * s;
  } }
  m /= 25.0;
  let prev = pos.xy * 2.0 / F.size + textureLoad(t_direct, min(c * 2, vec2i(F.size) - 1), 0).rg;
  if (F.first_frame != 0u || any(prev < vec2f(0.0)) || any(prev > vec2f(1.0))) { return m; }
  let dev = sqrt(max(m2 / 25.0 - m * m, vec4f(0.0))) + 0.002;
  let was = floor(F.prev_size / 2.0);
  let h = clamp(textureSampleLevel(t_ambient, clamp_sampler, within(prev * was, was, floor(F.full_size / 2.0)), 0.0), m - dev, m + dev);
  return mix(h, m, 0.07);
}

fn fog_at(px: vec2i) -> vec4f {
  var sum = vec4f(0.0);
  let c = px / 2;
  // Nine samples between texels weigh a five by five block.
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
    let at = vec2f(c) + 0.5 + vec2f(f32(x), f32(y)) * 1.5;
    sum += textureSampleLevel(t_fog, clamp_sampler, within(at, floor(F.size / 2.0), floor(F.full_size / 2.0)), 0.0);
  } }
  return sum / 9.0;
}

@fragment fn shade(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let px = vec2i(pos.xy);
  let id = textureLoad(g_id, px, 0).r;
  let emissive = textureLoad(g_emissive, px, 0).rgb;
  let fogc = fog_at(px);
  if (((id >> 12u) & 1u) != 0u) { return vec4f(emissive * mix(1.0, fogc.a, 0.5) + fogc.rgb, 1.0); }
  let am = textureLoad(g_albedo, px, 0);
  let nr = textureLoad(g_normal, px, 0);
  let share = textureLoad(t_direct, px, 0); let lit = textureLoad(t_lit, px, 0);
  let direct = share.rgb * lit.a;
  let ambient = textureLoad(t_ambient, px, 0).rgb;
  let spec = textureLoad(t_specular, px, 0).rgb + lit.rgb * share.a;
  // The ambient filter is wide, so restore relief from the normal map: light mostly falls from above.
  let relief = 0.82 + 0.22 * nr.z;
  let f0 = mix(vec3f(0.04), am.rgb, am.a);
  let env = ambient * f0 * (1.0 - nr.w) * 0.9;
  let gun = ((id >> 12u) & 10u) == 10u;
  var c = am.rgb * (1.0 - am.a * select(0.55, 0.86, gun)) * (direct + ambient * relief) + spec + env + emissive;
  if (((id >> 12u) & 10u) == 8u) {
    // Monsters catch what light the haze around them holds, so their outline survives the dark.
    let ndc = pos.xy / F.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
    let far = F.inv_view_proj * vec4f(ndc, 0.5, 1.0);
    let edge = 1.0 - clamp(dot(nr.xyz, normalize(F.eye - far.xyz / far.w)), 0.0, 1.0);
    c += ambient * am.rgb * 0.8 + (ambient * 0.16 + 0.0012) * edge * edge * edge;
  }
  if (gun) {
    // Polished steel held this close needs something to mirror: soft lamps overhead, as bright as
    // the light really falling on the gun.
    let ndc = pos.xy / F.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
    let far = F.inv_view_proj * vec4f(ndc, 0.5, 1.0);
    let r = reflect(normalize(far.xyz / far.w - F.eye), nr.xyz);
    let up = cross(F.right, F.forward);
    let q = vec3f(dot(r, F.right), dot(r, normalize(up)), dot(r, F.forward));
    let soft = 0.04 + nr.w * 0.32;
    let strip = smoothstep(0.30 - soft, 0.30 + soft, q.y) * smoothstep(0.16 + soft, 0.16 - soft, abs(q.x + 0.12));
    let side = smoothstep(0.80 - soft, 0.80 + soft, -q.x) * 0.5 + smoothstep(0.90 - soft, 0.90 + soft, q.x) * 0.3;
    let sky = smoothstep(-0.1, 1.0, q.y) * 0.07;
    let falling = luma(ambient) * 0.9 + luma(direct) * 0.5;
    let tone = mix(vec3f(0.04), max(am.rgb, vec3f(0.26, 0.27, 0.29)), am.a);
    c += mix(vec3f(luma(ambient)), ambient, 0.5) / max(luma(ambient), 1e-3) * falling * tone * mix(0.25, 1.0, am.a) * (strip * 2.6 + side + sky);
  }
  if ((F.flags & FLAG_DEBUG_LIGHT) != 0u) { c = (direct + ambient * relief) * 0.4 + spec; }
  return vec4f(c * fogc.a + fogc.rgb, 1.0);
}

struct PV {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) color: vec4f,
  @location(2) @interpolate(flat) look: vec2u,
  @location(3) @interpolate(flat) age: f32,
}
@vertex fn particle_vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> PV {
  let p = particles[i];
  let corner = vec2f(f32(v & 1u), f32(v >> 1u)) * 2.0 - 1.0;
  let a = F.view_proj * vec4f(p.pos + p.stretch * 0.5, 1.0);
  let b = F.view_proj * vec4f(p.pos - p.stretch * 0.5, 1.0);
  var o: PV;
  o.uv = corner; o.color = p.color;
  let kind = u32(p.look);
  o.look = vec2u(kind, u32(abs(p.pos.x * 7.0) + abs(p.pos.z * 13.0)) & 255u); o.age = fract(p.look);
  if (a.w < 2.0 || b.w < 2.0) { o.pos = vec4f(0.0, 0.0, 0.0, -1.0); return o; }
  let clip = F.view_proj * vec4f(p.pos + p.stretch * 0.5 * corner.y, 1.0);
  let aspect = F.size.x / F.size.y;
  var axis = (a.xy / a.w - b.xy / b.w) * vec2f(aspect, 1.0);
  axis = select(vec2f(0.0, 1.0), normalize(axis), length(axis) > 1e-4);
  let side = vec2f(axis.y, -axis.x);
  // Keep sparks at least about a pixel wide so they do not flicker at range, and small when point-blank.
  let r = clamp(p.size * 1.35, clip.w / F.size.y * 1.2, select(clip.w * 2.0, clip.w * 0.012, kind == 0u));
  let off = (side * corner.x + axis * corner.y) * r / vec2f(aspect, 1.0);
  o.pos = vec4f(clip.xy + off + F.jitter * clip.w, clip.z, clip.w);
  return o;
}
fn puff(p: vec2f) -> f32 {
  let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
  let h = fract(sin(vec4f(dot(i, vec2f(127.1, 311.7)), dot(i + vec2f(1.0, 0.0), vec2f(127.1, 311.7)),
                          dot(i + vec2f(0.0, 1.0), vec2f(127.1, 311.7)), dot(i + 1.0, vec2f(127.1, 311.7)))) * 43758.5);
  return mix(mix(h.x, h.y, u.x), mix(h.z, h.w, u.x), u.y);
}
@fragment fn particle_fs(v: PV) -> @location(0) vec4f {
  let r = dot(v.uv, v.uv);
  if (r > 1.0) { discard; }
  let salt = f32(v.look.y);
  if (v.look.x == 1u) { // burning gas thrown out in uneven tongues
    let a = atan2(v.uv.y, v.uv.x);
    let reach = 0.42 + 0.33 * abs(sin(a * 2.5 + salt)) + 0.2 * sin(a * 7.0 + salt * 1.7);
    let d = sqrt(r);
    return v.color * (smoothstep(reach, reach * 0.15, d) + 1.4 * smoothstep(0.32, 0.0, d));
  }
  if (v.look.x == 2u) { // smoke and fire: torn by noise, breaking up as it ages
    let n = puff(v.uv * 1.7 + salt) * 0.6 + puff(v.uv * 4.1 + salt * 1.3) * 0.4;
    let body = smoothstep(1.0, 0.1, sqrt(r));
    return v.color * smoothstep(0.0, 0.5, body * 1.35 - n * (0.45 + v.age * 0.8));
  }
  let solid = smoothstep(1.0, 0.0, r);
  return v.color * select(solid, solid * solid, v.look.x == 3u);
}

struct FV { @builtin(position) pos: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) index: u32 }
@vertex fn fuzz_vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> FV {
  let s = sprites[i];
  let corner = vec2f(f32(v & 1u), f32(v >> 1u));
  var o: FV; o.index = i;
  o.uv = vec2f(select(corner.x, 1.0 - corner.x, s.flip > 0.5), corner.y);
  if ((s.flags & SPR_FUZZ) == 0u || (s.flags & (SPR_PLAYER | SPR_MODEL)) != 0u) { o.pos = vec4f(0.0, 0.0, 0.0, -1.0); return o; }
  if ((s.flags & SPR_WEAPON) != 0u) {
    let px = F.overlay.xy + (s.pos.xy + corner * s.rect.zw) * F.overlay.zw / vec2f(320.0, 200.0);
    o.pos = vec4f((px / F.out_size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0) + F.jitter) * s.pos.z, 1.0, s.pos.z);
    return o;
  }
  let fwd = normalize(F.forward.xy);
  let local = vec3f(fwd.y, -fwd.x, 0.0) * (corner.x * s.rect.z - s.rect.x) + vec3f(0.0, 0.0, s.rect.y - corner.y * s.rect.w);
  let clip = F.view_proj * vec4f(s.pos + local, 1.0);
  o.pos = vec4f(clip.xy + F.jitter * clip.w, clip.zw);
  return o;
}
// Spectres bend the light behind them instead of smearing pixels.
@fragment fn fuzz_fs(v: FV) -> @location(0) vec4f {
  let s = sprites[v.index];
  let a = textureSample(color_tex[s.tex], clamp_sampler, v.uv).a;
  let m = textureSample(surface_tex[s.tex], clamp_sampler, v.uv);
  if (a < 0.5) { discard; }
  let n = m.xy * 2.0 - 1.0;
  let wob = vec2f(sin(v.uv.y * 40.0 + F.time * 7.0), cos(v.uv.x * 34.0 - F.time * 6.0)) * 0.006;
  let uv = v.pos.xy / F.size + n * vec2f(-0.035, 0.035) + wob;
  let c = textureSampleLevel(t_scene, clamp_sampler, within(uv * F.size, F.size, F.full_size), 0.0).rgb;
  let rim = pow(clamp(length(n), 0.0, 1.0), 3.0);
  return vec4f(c * (0.5 - rim * 0.25) + vec3f(0.01, 0.014, 0.02) * rim, 1.0);
}

// A spectre: glass in the shape of a demon. It bends what is behind it, most at its outline, and its hide ripples.
@fragment fn veil_fs(v: ModelV) -> @location(0) vec4f {
  let d = normalize(F.eye - v.world);
  let ripple = vec3f(sin(v.bind.z * 1.1 + F.time * 5.0), sin(v.bind.x * 0.9 - F.time * 4.0), sin(v.bind.y * 1.2 + F.time * 6.0)) * 0.16;
  let n = normalize(normalize(v.normal) + ripple);
  let up = cross(F.right, F.forward);
  let lean = vec2f(dot(n, F.right), -dot(n, up));
  let facing = clamp(dot(n, d), 0.0, 1.0);
  let bend = lean * vec2f(0.6, 1.0) * (0.020 + 0.055 * (1.0 - facing)) * clamp(220.0 / distance(F.eye, v.world), 0.25, 1.6);
  let uv = clamp(v.pos.xy / F.size + bend, vec2f(0.001), vec2f(0.999));
  // Frosted a little: single samples of a lamp behind a rough hide would glitter.
  var c = vec3f(0.0);
  for (var i = 0u; i < 8u; i++) {
    let a = f32(i) * 2.39996;
    let off = vec2f(cos(a), sin(a) * F.size.x / F.size.y) * 0.008 * sqrt((f32(i) + 0.5) / 8.0);
    c += min(textureSampleLevel(t_scene, clamp_sampler, within((uv + off) * F.size, F.size, F.full_size), 0.0).rgb, vec3f(0.22)) / 8.0;
  }
  let rim = pow(1.0 - facing, 3.0);
  return vec4f(c * (0.72 - 0.42 * (1.0 - facing)) + (c * 0.5 + vec3f(0.006, 0.008, 0.012)) * rim, 1.0);
}
