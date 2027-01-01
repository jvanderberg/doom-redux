// Primary visibility: ray-traced world, rasterised billboards and weapon.
struct GOut {
  @location(0) albedo: vec4f,    // rgb, metal
  @location(1) normal: vec4f,    // shading normal, roughness
  @location(2) emissive: vec4f,
  @location(3) velocity: vec2f,  // previous uv - current uv
  @location(4) id: u32,
}
struct GOutDepth { // GOut plus depth; WGSL cannot nest output structs
  @location(0) albedo: vec4f,
  @location(1) normal: vec4f,
  @location(2) emissive: vec4f,
  @location(3) velocity: vec2f,
  @location(4) id: u32,
  @builtin(frag_depth) depth: f32,
}

const ID_SKY = 1u;
const ID_WEAPON = 2u;
const ID_LIQUID = 4u;
const ID_MODEL = 8u;
const RELIEF_DEPTH = 4.0; // map units, as baked

fn pack_id(n: vec3f, flags: u32, sprite: u32) -> u32 {
  var o = n.xy / (abs(n.x) + abs(n.y) + abs(n.z));
  if (n.z < 0.0) { o = (1.0 - abs(o.yx)) * select(vec2f(-1.0), vec2f(1.0), o >= vec2f(0.0)); }
  let q = vec2u(round((o * 0.5 + 0.5) * 254.0));
  return (q.x << 24u) | (q.y << 16u) | (flags << 12u) | min(sprite, 4095u);
}
fn to_uv(clip: vec4f) -> vec2f { return clip.xy / clip.w * vec2f(0.5, -0.5) + 0.5; }
fn ray_dir(pixel: vec2f) -> vec3f {
  let ndc = pixel / F.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0) - F.jitter;
  let p = F.inv_view_proj * vec4f(ndc, 1.0, 1.0);
  return normalize(p.xyz / p.w - F.eye);
}
fn surface_uv(h: Hit, p: vec3f) -> vec2f { // uv offset for a point displaced within the surface plane
  let size = tex_info[h.tex].size;
  if (h.kind == HIT_WALL) { return vec2f(dot(p, h.tangent), -p.z) / size; }
  return vec2f(p.x, -p.y) / 64.0;
}
fn shading_normal(s: vec2f, t: vec3f, b: vec3f, n: vec3f) -> vec3f {
  let m = s * 2.0 - 1.0 - vec2f(1.0 / 255.0);
  return normalize(t * m.x + b * m.y + n * sqrt(max(1.0 - dot(m, m), 0.05)));
}
fn ripple(p: vec2f) -> vec2f {
  var g = vec2f(0.0);
  var f = 0.045; var a = 1.0; var dir = vec2f(0.8, 0.6);
  for (var i = 0; i < 5; i++) {
    let w = dot(p, dir) * f + F.time * (0.9 + f * 14.0) + sin(dot(p, dir.yx) * f * 0.6 + F.time * 0.5);
    g += dir * cos(w) * a;
    dir = vec2f(dir.x * -0.45 - dir.y * 0.89, dir.x * 0.89 - dir.y * 0.45);
    f *= 1.75; a *= 0.72;
  }
  return g;
}

// The lamp let into a ceiling: a steel ring round a ribbed lens.
fn fitting(p: vec3f, sector: u32, footprint: f32, glow: vec3f, surface: ptr<function, Surface>) -> vec3f {
  let c = cell_of(p.xy);
  if (!cell_ok(c)) { return glow; }
  let base = cell_base(c);
  let first = grid[base + 4u];
  for (var k = first; k < first + min(grid[base + 5u], 24u); k++) {
    let l = lights[grid[k]];
    if (l.owner != OWNER_FITTING || abs(p.z - l.pos.z) > 9.0) { continue; }
    let d = p.xy - l.pos.xy; let r = length(d);
    if (r > 12.5) { continue; }
    let soft = 0.15 + footprint;
    let ring = smoothstep(11.5 + soft, 11.5 - soft, r); let lens = smoothstep(9.0 + soft, 9.0 - soft, r);
    let out = vec3f(d / max(r, 0.1), 0.0);
    (*surface).albedo = mix((*surface).albedo * mix(0.4, 1.0, smoothstep(11.5, 12.5, r)), vec3f(0.22, 0.22, 0.23), ring);
    (*surface).metal = mix((*surface).metal, 0.9 * (1.0 - lens), ring);
    (*surface).rough = mix((*surface).rough, 0.35, ring);
    (*surface).normal = normalize(mix((*surface).normal, vec3f(0.0, 0.0, -1.0) + out * (r - 10.2) * 0.45, ring));
    let ribs = 0.78 + 0.22 * smoothstep(0.1, 0.5, abs(fract(d.x / 1.8) - 0.5)) ;
    let hot = l.color / max(max(l.color.r, l.color.g), max(l.color.b, 1e-3));
    return mix(glow * (1.0 - ring), hot * (1.2 + 5.5 * lamp_level(sector)) * lamp_level(sector) * ribs * (1.0 - 0.45 * smoothstep(2.0, 9.0, r)), lens);
  }
  return glow;
}

@fragment fn world(@builtin(position) pos: vec4f) -> GOutDepth {
  let d = ray_dir(pos.xy);
  let dx = ray_dir(pos.xy + vec2f(1.0, 0.0));
  let dy = ray_dir(pos.xy + vec2f(0.0, 1.0));
  let pixel = length(dx - d);
  let h = trace(F.eye, d, 1e6, false, NO_SPRITE, pixel);
  var o: GOutDepth;
  if (h.kind == HIT_SKY || h.kind == HIT_NONE) {
    o.albedo = vec4f(0.0);
    o.normal = vec4f(-d, 1.0);
    o.emissive = vec4f(select(vec3f(0.0), sky(d, 0.0), h.kind == HIT_SKY), 1.0);
    let far = F.eye + d * 30000.0;
    o.velocity = to_uv(F.prev_view_proj * vec4f(far + F.prev_eye - F.eye, 1.0)) - to_uv(F.view_proj * vec4f(far, 1.0));
    o.id = pack_id(vec3f(0.0, 0.0, 1.0), ID_SKY, 0u);
    // Real depth of the sky plane, so things beyond the map edge stay hidden.
    let edge = F.view_proj * vec4f(F.eye + d * (h.t + 24.0), 1.0);
    o.depth = select(0.0, edge.z / edge.w, h.kind == HIT_SKY);
    return o;
  }
  let p = F.eye + d * h.t;
  let info = tex_info[h.tex];
  // Ray differentials: where neighbouring pixels land on this same plane.
  let dist = h.t * dot(d, h.normal);
  let px = F.eye + dx * clamp(dist / dot(dx, h.normal), 0.0, 1e5) - p;
  let py = F.eye + dy * clamp(dist / dot(dy, h.normal), 0.0, 1e5) - p;
  let ddx = surface_uv(h, px) * 0.75; let ddy = surface_uv(h, py) * 0.75;
  var uv = h.uv;
  let liquid = (info.liquid > 0.5 && h.kind == HIT_FLOOR) || is_plasma(h);
  var wave = vec2f(0.0);
  if (liquid) { wave = ripple(p.xy); uv += wave * 0.012; }
  // Solid textures carry their height where others keep coverage: walk the ray down into them.
  var q = p; var hollow = 1.0;
  let near = smoothstep(620.0, 260.0, h.t);
  if (h.solid && !liquid && near > 0.0) {
    let facing = max(-dot(d, h.normal), 0.12);
    let slide = (d + h.normal * facing) / facing * RELIEF_DEPTH * near; // sideways travel over the full depth
    let duv = surface_uv(h, slide);
    let steps = mix(16.0, 7.0, facing);
    var deep = 0.0; var before = 0.0; var level = 0.0;
    for (var i = 0.0; i <= steps; i += 1.0) {
      deep = i / steps;
      level = 2.0 - 2.0 * textureSampleGrad(color_tex[h.tex], wrap_sampler, uv + duv * deep, ddx, ddy).a;
      if (level <= deep) { break; }
      before = level - deep;
    }
    let over = deep - level;
    deep = max(deep - over / max(over + before, 1e-4) / steps, 0.0);
    uv += duv * deep; q = p + slide * deep;
    hollow = 1.0 - 0.55 * smoothstep(0.05, 0.85, deep) * near;
  }
  let c = textureSampleGrad(color_tex[h.tex], wrap_sampler, uv, ddx, ddy) * vec4f(vec3f(hollow), 1.0);
  let s = textureSampleGrad(surface_tex[h.tex], wrap_sampler, uv, ddx * 1.5, ddy * 1.5); // steady highlights matter more than crisp ones
  let parts = split_material(info.metal, s.a);
  let up = select(vec3f(0.0, 1.0, 0.0), vec3f(0.0, 0.0, 1.0), h.kind == HIT_WALL);
  var n = shading_normal(s.xy, h.tangent, up, h.normal);
  if (liquid) { n = normalize(n * vec3f(0.5, 0.5, 1.0) + vec3f(-wave * 0.05, 0.0)); }
  var bare = Surface(c.rgb, s.z, n, parts.x);
  if (!liquid && parts.y < 0.02) { bare = close_up(q, h.normal, h.t * pixel / max(-dot(d, h.normal), 0.3), bare); }
  var surface = apply_marks(q, h.normal, h.tangent, h.t * pixel, bare);
  var glow = c.rgb * parts.y * 8.0 * select(1.0, lamp_level(h.sector) * 0.6, info.listed > 0.0);
  if (is_plasma(h)) {
    let at = plasma_spot(h, p); let far = h.t * pixel / max(-dot(d, h.normal), 0.06);
    glow = plasma(at, d, far);
    // Nothing of the texture is left: the swell of the surface is made up here too.
    let slow = noised(vec3f(at * 0.035, F.time * 0.35)).yz * smoothstep(20.0, 5.0, far);
    let quick = noised(vec3f(at * 0.11 + slow * 0.4, F.time * 0.8)).yz * smoothstep(6.0, 1.5, far);
    let tilt = slow * 0.05 + quick * 0.035;
    surface = Surface(vec3f(0.012, 0.045, 0.012), 0.33, normalize(h.normal - h.tangent * tilt.x - up * tilt.y), 0.0);
  }
  else if (h.kind == HIT_CEIL) { glow = fitting(p, h.sector, h.t * pixel, glow, &surface); }
  o.albedo = vec4f(surface.albedo, surface.metal);
  o.normal = vec4f(surface.normal, surface.rough);
  // Lamps keep their hue but burn brighter than any lit surface can.
  o.emissive = vec4f(glow, 1.0);
  let clip = F.view_proj * vec4f(p, 1.0);
  o.velocity = to_uv(F.prev_view_proj * vec4f(p, 1.0)) - to_uv(clip);
  o.id = pack_id(h.normal, select(0u, ID_LIQUID, liquid), 0u);
  o.depth = clip.z / clip.w;
  return o;
}

struct Surface { albedo: vec3f, rough: f32, normal: vec3f, metal: f32 }

// Grit, pores and hairline scratches finer than a texel. Each layer appears once its grains cover a few pixels.
fn close_up(p: vec3f, n: vec3f, footprint: f32, surface: Surface) -> Surface {
  var s = surface;
  let f = smoothstep(vec3f(0.55), vec3f(0.22), vec3f(4.3, 9.0, 19.0) * footprint);
  if (f.x <= 0.0) { return s; }
  let coarse = noised(p * 4.3) * f.x;
  let medium = noised(p * 9.0 + 11.0) * f.y;
  let fine = noised(p * 19.0 + 23.0) * f.z;
  let dull = smoothstep(0.3, 0.75, s.rough); // polished steel shows less of it
  var slope = coarse.yzw * 0.10 + medium.yzw * 0.16 + fine.yzw * 0.14;
  let pit = smoothstep(0.42, 0.75, medium.x + 0.35 * fine.x) * mix(0.25, 1.0, dull);
  slope -= n * dot(slope, n);
  s.normal = normalize(s.normal - slope * mix(0.15, 1.0, dull));
  let grain = 0.10 * coarse.x + 0.16 * medium.x + 0.14 * fine.x;
  s.albedo *= (1.0 + grain * mix(0.6, 1.2, dull)) * (1.0 - 0.5 * pit);
  s.rough = clamp(s.rough + 0.10 * (medium.x + coarse.x) + 0.25 * pit + 0.04 * f.y, 0.08, 1.0);
  return s;
}

// Bullet holes, blood and soot lying on a wall or floor.
fn apply_marks(p: vec3f, n: vec3f, tangent: vec3f, footprint: f32, surface: Surface) -> Surface {
  var s = surface;
  let c = cell_of(p.xy);
  if (!cell_ok(c)) { return s; }
  let base = cell_base(c);
  let first = grid[base + 6u];
  let up = cross(n, tangent);
  for (var k = first; k < first + grid[base + 7u]; k++) {
    let m = marks[grid[k]];
    let d = p - m.pos;
    if (dot(m.normal, n) < 0.9 || abs(dot(d, n)) > 1.5) { continue; }
    let a = m.seed * 6.283; let flat = vec2f(dot(d, tangent), dot(d, up));
    let q = vec2f(flat.x * cos(a) - flat.y * sin(a), flat.x * sin(a) + flat.y * cos(a)) / m.radius;
    var r = length(q);
    if (r > 1.0) { continue; }
    let salt = vec3f(0.0, 0.0, m.seed * 91.0);
    if (m.kind == 0u) { // a pit with a raised, chipped rim
      let chips = noise3(vec3f(q * 3.5, 0.0) + salt) - 0.5;
      r = r + chips * 0.28;
      let soft = 0.06 + footprint / m.radius;
      let pit = smoothstep(0.34 + soft, 0.34 - soft, r);
      let rim = smoothstep(0.78 + soft, 0.5, r) * (1.0 - pit);
      let out = normalize(tangent * flat.x + up * flat.y + n * 1e-3);
      s.normal = normalize(s.normal + out * (rim * 0.75 - smoothstep(0.1, 0.3, r) * pit * 1.1));
      s.albedo = mix(mix(s.albedo, s.albedo * 1.25 + 0.05, rim * 0.7), vec3f(0.006), pit);
      s.rough = mix(s.rough, 0.95, max(pit, rim * 0.6)); s.metal *= 1.0 - max(pit, rim);
    } else if (m.kind == 1u) { // wet blood: pools in blotches, flung drops at the edge
      let blot = noise3(vec3f(q * 2.3, 1.0) + salt) * 0.65 + noise3(vec3f(q * 6.5, 2.0) + salt) * 0.35;
      var edge = blot * 1.25 - r * 0.95 + 0.12;
      if (abs(n.z) < 0.5) { // runs down walls
        let run = noise3(vec3f(dot(d, tangent) * 1.1, 3.0, 4.0) + salt);
        edge = max(edge, smoothstep(0.55, 0.9, run) * 0.3 - max(d.z / m.radius, -0.9 * run - 0.1) * 0.0 - abs(d.z / m.radius + 0.35) * 0.55);
      }
      let cover = smoothstep(0.0, 0.05 + footprint / m.radius, edge);
      let thick = smoothstep(0.0, 0.5, edge);
      s.albedo = mix(s.albedo, mix(vec3f(0.11, 0.004, 0.003), vec3f(0.032, 0.0015, 0.001), thick), cover * 0.96);
      s.rough = mix(s.rough, mix(0.34, 0.14, thick), cover);
      s.normal = normalize(mix(s.normal, n, cover * 0.75));
      s.metal *= 1.0 - cover;
    } else { // soot
      let ash = noise3(vec3f(q * 4.0, 0.0) + salt) * 0.5 + noise3(vec3f(q * 11.0, 5.0) + salt) * 0.3;
      let cover = smoothstep(1.0, 0.15, r + ash * 0.55 - 0.2);
      s.albedo = mix(s.albedo, vec3f(0.008, 0.007, 0.006), cover * 0.93);
      s.rough = mix(s.rough, 0.95, cover); s.metal *= 1.0 - cover;
    }
  }
  return s;
}

struct Worn { albedo: vec3f, rough: f32, slope: vec3f }

// What the mesh is too coarse to hold: pores and veins, sinew and cracks, weave and creases, dents and chipped paint.
// `px` is how many map units one pixel spans; anything finer than about two pixels is left out.
fn wear_and_tear(b: vec3f, px: f32, metal: f32, cloth: f32, flesh: f32, hide: f32, rough: f32, albedo: vec3f) -> Worn {
  let paint = (1.0 - step(0.2, metal)) * max(1.0 - cloth - flesh - hide, 0.0);
  let steel = step(0.2, metal);
  let warp = noised(b * 0.45).xyz * 0.7;
  let broad = noised(b * 0.6 + 7.0);
  // Sinew runs along a limb, creases in cloth across it.
  let grainy = mix(vec3f(1.5, 1.5, 1.9), vec3f(1.9, 1.9, 0.6), hide);
  let f1 = smoothstep(0.30, 0.10, px); let f2 = smoothstep(0.14, 0.05, px); let f3 = smoothstep(0.06, 0.02, px);
  let r1 = ridged(noised((b + warp) * grainy)) * f1;
  let n2 = noised(b * 4.1 + warp) * f2; let r2 = ridged(n2);
  let n3 = noised(b * 9.5) * f3;
  var slope = r1.yzw * grainy * (0.10 * hide + 0.035 * cloth + 0.012 * flesh);
  slope += (r2.yzw * (0.022 * hide + 0.006 * flesh) + n2.yzw * (0.010 * cloth + 0.006 * paint + 0.003 * steel)) * 4.1;
  slope += n3.yzw * 9.5 * (0.006 * hide + 0.0045 * flesh + 0.004 * paint + 0.0015 * steel);
  let weave = sin(b.x * 21.0 + b.y * 17.0) * sin(b.z * 23.0 + b.y * 7.0) * f3 * cloth;
  var color = albedo;
  // Creases hold dirt, crests are rubbed.
  color *= 1.0 + hide * (0.34 * r1.x + 0.14 * r2.x - 0.14) + cloth * (0.16 * r1.x + 0.10 * n2.x + 0.16 * weave - 0.05) + flesh * (0.09 * n2.x + 0.10 * n3.x);
  color *= 1.0 + 0.22 * broad.x;
  // Under thin skin: veins, and blood that has settled.
  let vein = smoothstep(0.80, 0.97, ridged(noised((b + warp * 1.6) * 0.85 + 31.0)).x) * f1 * flesh;
  color = mix(color, color * vec3f(0.62, 0.66, 0.84), vein * 0.75);
  color = mix(color, color * vec3f(0.95, 0.62, 0.60), smoothstep(0.1, 0.7, broad.x) * 0.5 * flesh);
  // Paint is chipped to dull primer and scored by long scratches.
  let chip = smoothstep(0.34, 0.46, broad.x * 0.45 + n2.x * 0.42 + n3.x * 0.2) * paint * f2;
  color = mix(color, vec3f(0.030, 0.027, 0.025), chip * 0.8);
  let score = smoothstep(0.72, 0.9, noised(vec3f(b.x * 1.3, b.y * 8.0, b.z * 8.0)).x) * f2 * (paint + steel);
  color += score * (color * 0.5 + 0.012);
  var gloss = rough + broad.x * 0.10 + (0.10 - r1.x * 0.08) * hide - n3.x * 0.06 * (flesh + hide) + chip * 0.15 - score * 0.12;
  return Worn(color, clamp(gloss, 0.12, 1.0), slope);
}

@fragment fn model_fs(v: ModelV) -> GOut {
  let inst = instances[v.index];
  let weapon = (inst.flags & 1u) != 0u;
  let metal = v.material.x; let cloth = v.material.z;
  var rough = v.material.y;
  var albedo = pow(v.color.rgb, vec3f(2.2)) * inst.tint.rgb;
  let glow = v.color.a * 8.0 * inst.tint.a;
  var n = normalize(v.normal);
  let ng = n;

  // Things in hand: weave, pores, scratches finer than the mesh. Each fades out before it can shimmer.
  let px = length(fwidth(v.bind)) * 3.0;
  let fine = clamp(1.3 - px * 6.0, 0.0, 1.0); let medium = clamp(1.3 - px * 2.0, 0.0, 1.0);
  if (weapon && glow < 0.05 && medium > 0.0) {
    let b = v.bind * 3.0; // held things are modelled larger than life
    let broad = noise3(b * 1.7);
    let grain = noise3(b * 5.0);
    let weave = sin(b.x * 19.0 + b.y * 15.0) * sin(b.z * 21.0 + b.y * 6.0) * fine;
    let scratch = smoothstep(0.80, 0.9, noise3(vec3f(b.x * 1.2, b.y * 9.0, b.z * 9.0))) * 0.0;
    let hard = step(0.2, metal);
    let height = mix(mix(grain * 0.10 + broad * 0.10, weave * 0.020 + grain * 0.06, cloth), -scratch * 0.03 + grain * 0.012, hard) * medium;
    let dpx = dpdx(v.world); let dpy = dpdy(v.world);
    let r1 = cross(dpy, n); let r2 = cross(n, dpx); let det = dot(dpx, r1);
    let g = (r1 * dpdx(height) + r2 * dpdy(height)) * sign(det) * 0.05;
    n = normalize(abs(det) * n - g);
    albedo *= 1.0 + ((grain - 0.5) * 0.28 + (broad - 0.5) * 0.30) * medium * (1.0 - hard * 0.5) * 0.25;
    albedo += scratch * hard * 0.10 * albedo + scratch * hard * 0.02;
    rough = clamp(rough + (broad - 0.5) * 0.22 * medium - scratch * hard * 0.15, 0.08, 1.0);
  }
  if (!weapon && glow < 0.05) {
    let dbx = dpdx(v.bind); let dby = dpdy(v.bind);
    let skin = wear_and_tear(v.bind, px / 3.0, metal, cloth, max(v.flesh, 0.0), v.material.w, rough, albedo);
    // The relief is known exactly in the model's own space; carry its slope over to the screen.
    let dpx = dpdx(v.world); let dpy = dpdy(v.world);
    let r1 = cross(dpy, n); let r2 = cross(n, dpx); let det = dot(dpx, r1);
    let g = (r1 * dot(skin.slope, dbx) + r2 * dot(skin.slope, dby)) * sign(det);
    n = normalize(abs(det) * n - g);
    albedo = skin.albedo;
    rough = skin.rough;
  }
  var o: GOut;
  o.albedo = vec4f(albedo, metal);
  o.normal = vec4f(n, rough);
  o.emissive = vec4f(albedo * glow * 1.5, 1.0);
  o.velocity = (v.before.xy / v.before.z - v.now.xy / v.now.z) * vec2f(0.5, -0.5);
  o.id = pack_id(ng, ID_MODEL | select(0u, ID_WEAPON, weapon), inst.sprite + 1u);
  return o;
}

struct SpriteV {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) velocity: vec2f,
  @location(2) @interpolate(flat) index: u32,
}
@vertex fn sprite_vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> SpriteV {
  let s = sprites[i];
  let corner = vec2f(f32(v & 1u), f32(v >> 1u));
  var o: SpriteV;
  o.index = i;
  o.uv = vec2f(select(corner.x, 1.0 - corner.x, s.flip > 0.5), corner.y);
  if ((s.flags & SPR_WEAPON) != 0u) {
    let scale = F.overlay.zw / vec2f(320.0, 200.0);
    let px = F.overlay.xy + (s.pos.xy + corner * s.rect.zw) * scale;
    let ndc = px / F.out_size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
    o.pos = vec4f((ndc + F.jitter) * s.pos.z, 1.0, s.pos.z);
    o.velocity = (s.prev.xy - s.pos.xy) * scale / F.out_size;
    return o;
  }
  if ((s.flags & (SPR_PLAYER | SPR_HIDDEN | SPR_MODEL)) != 0u) { o.pos = vec4f(0.0, 0.0, 0.0, -1.0); return o; } // never see yourself
  let fwd = normalize(F.forward.xy);
  let right = vec3f(fwd.y, -fwd.x, 0.0);
  let local = right * (corner.x * s.rect.z - s.rect.x) + vec3f(0.0, 0.0, s.rect.y - corner.y * s.rect.w);
  let clip = F.view_proj * vec4f(s.pos + local, 1.0);
  let prev = F.prev_view_proj * vec4f(s.prev + local, 1.0);
  o.velocity = to_uv(prev) - to_uv(clip);
  // Nudge towards the viewer so a billboard is not sliced by the wall it stands against.
  let biased = F.view_proj * vec4f(s.pos + local - vec3f(fwd, 0.0) * min(10.0, clip.w * 0.25), 1.0);
  o.pos = vec4f(clip.xy + F.jitter * clip.w, biased.z / biased.w * clip.w, clip.w);
  return o;
}
@fragment fn sprite_fs(v: SpriteV) -> GOut {
  let s = sprites[v.index];
  let c = textureSample(color_tex[s.tex], clamp_sampler, v.uv);
  let m = textureSample(surface_tex[s.tex], clamp_sampler, v.uv);
  if (c.a < 0.5 || (s.flags & SPR_FUZZ) != 0u) { discard; }
  let fwd = vec3f(normalize(F.forward.xy), 0.0);
  let right = vec3f(fwd.y, -fwd.x, 0.0);
  let nm = vec2f(select(m.x, 1.0 - m.x, s.flip > 0.5), m.y);
  var o: GOut;
  let weapon = (s.flags & SPR_WEAPON) != 0u;
  o.albedo = vec4f(c.rgb, select(0.0, 0.25, weapon));
  o.normal = vec4f(shading_normal(nm, right, vec3f(0.0, 0.0, 1.0), -fwd), m.z);
  var glow = select(0.0, m.a * 6.0, (s.flags & SPR_GLOW) != 0u);
  if ((s.flags & SPR_FULLBRIGHT) != 0u) { let hot = max(c.r, max(c.g, c.b));
    glow = max(glow, 0.35 + 4.5 * smoothstep(0.3, 0.95, hot) * hot); }
  o.emissive = vec4f(c.rgb * glow, 1.0);
  o.velocity = v.velocity;
  o.id = pack_id(-fwd, select(0u, ID_WEAPON, weapon), v.index + 1u);
  return o;
}
