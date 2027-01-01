//! wgpu device, pipelines and the frame graph.

use std::cell::RefCell;
use std::num::NonZeroU32;
use std::thread;
use std::time::Instant;

use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use wgpu::util::DeviceExt;

use crate::actors::Draw;
use crate::assets::{Assets, Material, TexInfo, Texels, mips};
use crate::models::VERTEX_SIZE;
use crate::pace::Clock;
use crate::scene::{SPR_FUZZ, SPR_MODEL, Scene};

const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub const OUTPUT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
/// Even, so the result always lands in `filtered[1]`.
const ATROUS_PASSES: usize = 4;
const ATROUS_FULL: usize = 3;
const BLOOM_LEVELS: usize = 6;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct FrameUniform {
    pub view_proj: [[f32; 4]; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    pub prev_view_proj: [[f32; 4]; 4],
    pub eye: [f32; 3],
    pub time: f32,
    pub prev_eye: [f32; 3],
    pub index: u32,
    pub forward: [f32; 3],
    pub pitch: f32,
    pub right: [f32; 3],
    pub yaw: f32,
    pub size: [f32; 2],
    pub out_size: [f32; 2],
    pub jitter: [f32; 2],
    pub grid_origin: [f32; 2],
    pub grid_size: [u32; 2],
    pub sky_tex: u32,
    pub flags: u32,
    pub sun_dir: [f32; 3],
    pub ambient: f32,
    pub sun_color: [f32; 3],
    pub exposure: f32,
    pub sky_color: [f32; 3],
    pub p0: f32,
    pub hud: [f32; 4],
    pub hud_more: [f32; 4],
    pub hud_face: [f32; 4],
    pub hud_stock: [f32; 4],
    pub hud_limit: [f32; 4],
    pub overlay: [f32; 4],
    pub tint: [f32; 4],
    pub effect: [f32; 4],
    pub player_sprite: u32,
    pub classic: u32,
    pub first_frame: u32,
    pub p1: u32,
    pub full_size: [f32; 2],
    pub prev_size: [f32; 2],
}

/// What to draw this frame besides the scene itself.
#[derive(Clone, Copy)]
pub struct Options {
    pub world: bool,
    pub enhanced_textures: bool,
    /// Keep the previous output around as the source of a screen melt.
    pub hold_last: bool,
}

/// Storage buffer that grows as needed.
struct Storage {
    buffer: wgpu::Buffer,
}

impl Storage {
    fn new(device: &wgpu::Device, size: u64) -> Self {
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
        Self { buffer }
    }

    fn upload<T: Pod>(&mut self, gpu: &(wgpu::Device, wgpu::Queue), data: &[T]) {
        let bytes: &[u8] = cast_slice(data);
        if bytes.len() as u64 > self.buffer.size() {
            *self = Self::new(&gpu.0, (bytes.len() as u64).next_power_of_two());
        }
        if !bytes.is_empty() {
            gpu.1.write_buffer(&self.buffer, 0, bytes);
        }
    }
}

/// Everything in pixels.
#[derive(Clone, Copy)]
pub struct Sizes {
    /// The window.
    pub out: [u32; 2],
    /// The picture rendered for it, before it is brought to the size of the window.
    pub size: [u32; 2],
    /// The most `size` can be. Targets are this large, so that `size` can change from one frame to the next.
    pub full: [u32; 2],
    /// `size` of the last frame, which the history buffers hold.
    pub prev: [u32; 2],
}

struct Targets {
    gbuffer: Vec<wgpu::TextureView>,
    depth: wgpu::TextureView,
    raw: Vec<wgpu::TextureView>,
    geo: [wgpu::TextureView; 2],
    /// What lamps would deliver if nothing stood in their way.
    lit: wgpu::TextureView,
    history: [Vec<wgpu::TextureView>; 2],
    filtered: [Vec<wgpu::TextureView>; 2],
    fog: wgpu::TextureView,
    fog_history: [wgpu::TextureView; 2],
    scene: wgpu::Texture,
    scene_copy: wgpu::Texture,
    resolved: [wgpu::TextureView; 2],
    bloom: Vec<wgpu::TextureView>,
    output: [wgpu::Texture; 2],
}

struct Pass {
    name: &'static str,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    textured: bool,
}

/// Entry points that sample the material arrays. Binding well over a thousand textures costs
/// about 0.3 ms per pass, so no other pass does it.
const TEXTURED: [&str; 7] = ["world", "sprite_fs", "fs", "fog", "fuzz_fs", "bounce", "mirror"];

type Timings = Vec<(&'static str, f32)>;

pub struct Gpu {
    /// When set, every pass is submitted alone and timed. Timestamp queries are useless on
    /// tile-based GPUs, where passes overlap.
    profile: RefCell<Option<Timings>>,
    gpu: (wgpu::Device, wgpu::Queue),
    scene_layout: wgpu::BindGroupLayout,
    materials: [wgpu::BindGroup; 2],
    uniform: wgpu::Buffer,
    storages: Vec<Storage>,
    tex_info: wgpu::Buffer,
    samplers: [wgpu::Sampler; 2],
    overlay: wgpu::Texture,
    hud_art: wgpu::TextureView,
    steps: Vec<wgpu::BindGroup>,
    targets: Targets,
    sizes: Sizes,
    clock: Option<Clock>,
    /// Vertices and indices of every model.
    meshes: [wgpu::Buffer; 2],
    world: Pass,
    sprites: Pass,
    solids: Pass,
    bounce: Pass,
    mirror: Pass,
    light: Pass,
    temporal: Pass,
    atrous: Pass,
    atrous_ambient: Pass,
    fog: Pass,
    fog_blend: Pass,
    shade: Pass,
    particles: Pass,
    fuzz: Pass,
    veil: Pass,
    resolve: Pass,
    bloom_down: Pass,
    bloom_up: Pass,
    finish: Pass,
    present: Pass,
    frame: usize,
    output_index: usize,
}

const FRAG: wgpu::ShaderStages = wgpu::ShaderStages::VERTEX_FRAGMENT;

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: FRAG, ty, count: None }
}

fn texture_type(sample_type: wgpu::TextureSampleType) -> wgpu::BindingType {
    wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }
}

const UNIFORM: wgpu::BindingType =
    wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None };

fn view(texture: &wgpu::Texture) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

fn target(device: &wgpu::Device, size: [u32; 2], format: wgpu::TextureFormat) -> wgpu::Texture {
    let mut usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
    if format != DEPTH {
        usage |= wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST;
    }
    device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: size[0].max(1), height: size[1].max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

impl Targets {
    fn new(device: &wgpu::Device, out: [u32; 2], size: [u32; 2]) -> Self {
        let make = |format| view(&target(device, size, format));
        let trio = || (0..3).map(|_| make(HDR)).collect::<Vec<_>>();
        let output = || target(device, out, OUTPUT);
        Self {
            gbuffer: GBUFFER.iter().map(|f| make(*f)).collect(),
            depth: make(DEPTH),
            // Bounce light is traced at half resolution, reflections at half the width.
            raw: vec![make(HDR), view(&target(device, size.map(|s| s / 2), HDR)), view(&target(device, [size[0].div_ceil(2), size[1]], HDR))],
            geo: [make(HDR), make(HDR)],
            lit: make(HDR),
            history: [trio(), trio()],
            filtered: [trio(), trio()],
            fog: view(&target(device, size.map(|s| s / 2), HDR)),
            fog_history: [0, 1].map(|_| view(&target(device, size.map(|s| s / 2), HDR))),
            scene: target(device, size, HDR),
            scene_copy: target(device, size, HDR),
            resolved: [view(&target(device, out, HDR)), view(&target(device, out, HDR))],
            bloom: (1..=BLOOM_LEVELS).map(|i| view(&target(device, out.map(|s| s >> i), HDR))).collect(),
            output: [output(), output()],
        }
    }
}

const GBUFFER: [wgpu::TextureFormat; 5] =
    [wgpu::TextureFormat::Rgba8UnormSrgb, HDR, HDR, wgpu::TextureFormat::Rg16Float, wgpu::TextureFormat::R32Uint];

/// Everything that varies between the full-screen and geometry passes.
struct PassSpec<'a> {
    module: &'a wgpu::ShaderModule,
    vertex: &'a str,
    fragment: &'static str,
    /// Inputs in group 2: f = float texture, u = uint texture, d = depth texture.
    inputs: &'a str,
    targets: &'a [wgpu::TextureFormat],
    blend: Option<wgpu::BlendState>,
    /// (writes depth, comparison)
    depth: Option<(bool, wgpu::CompareFunction)>,
}

struct Layouts<'a> {
    scene: &'a wgpu::BindGroupLayout,
    materials: &'a wgpu::BindGroupLayout,
    step: &'a wgpu::BindGroupLayout,
}

fn make_pass(device: &wgpu::Device, layouts: &Layouts<'_>, spec: &PassSpec<'_>) -> Pass {
    let entries: Vec<_> = spec
        .inputs
        .chars()
        .enumerate()
        .map(|(i, c)| {
            entry(
                i as u32,
                texture_type(match c {
                    'u' => wgpu::TextureSampleType::Uint,
                    'd' => wgpu::TextureSampleType::Depth,
                    _ => wgpu::TextureSampleType::Float { filterable: true },
                }),
            )
        })
        .collect();
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(spec.fragment), entries: &entries });
    let textured = TEXTURED.contains(&spec.fragment);
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(layouts.scene), textured.then_some(layouts.materials), Some(&layout), Some(layouts.step)],
        immediate_size: 0,
    });
    let targets: Vec<_> =
        spec.targets.iter().map(|&format| Some(wgpu::ColorTargetState { format, blend: spec.blend, write_mask: wgpu::ColorWrites::ALL })).collect();
    let mesh = spec.vertex == "model_vs";
    let strip = spec.vertex != "fullscreen" && !mesh;
    let buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: VERTEX_SIZE as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm8x4, 3 => Unorm8x4, 4 => Uint8x4, 5 => Unorm8x4],
    })];
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(spec.fragment),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: spec.module,
            entry_point: Some(spec.vertex),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: if mesh { &buffers } else { &[] },
        },
        primitive: wgpu::PrimitiveState {
            topology: if strip { wgpu::PrimitiveTopology::TriangleStrip } else { wgpu::PrimitiveTopology::TriangleList },
            cull_mode: mesh.then_some(wgpu::Face::Back),
            ..wgpu::PrimitiveState::default()
        },
        depth_stencil: spec.depth.map(|(write, compare)| wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(write),
            depth_compare: Some(compare),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: spec.module,
            entry_point: Some(spec.fragment),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &targets,
        }),
        multiview_mask: None,
        cache: None,
    });
    Pass { name: spec.fragment, pipeline, layout, textured }
}

fn upload_materials(gpu: &(wgpu::Device, wgpu::Queue), layout: &wgpu::BindGroupLayout, materials: &[Material]) -> wgpu::BindGroup {
    let workers = thread::available_parallelism().map_or(4, usize::from);
    let chunk = materials.len().div_ceil(workers).max(1);
    let build = |m: &Material, srgb: bool| {
        let texels = if srgb { Texels::Color } else { Texels::Surface };
        let source = if srgb { &m.color } else { &m.surface };
        let desc = wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: m.w, height: m.h, depth_or_array_layers: 1 },
            mip_level_count: m.w.max(m.h).ilog2() + 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: if srgb { wgpu::TextureFormat::Rgba8UnormSrgb } else { wgpu::TextureFormat::Rgba8Unorm },
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        };
        let data = mips(m.w, m.h, source, texels);
        view(&gpu.0.create_texture_with_data(&gpu.1, &desc, wgpu::util::TextureDataOrder::LayerMajor, &data))
    };
    let views: Vec<(wgpu::TextureView, wgpu::TextureView)> = thread::scope(|scope| {
        let jobs: Vec<_> = materials
            .chunks(chunk)
            .map(|part| scope.spawn(move || part.iter().map(|m| (build(m, true), build(m, false))).collect::<Vec<_>>()))
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("texture worker panicked")).collect()
    });
    let colors: Vec<_> = views.iter().map(|v| &v.0).collect();
    let surfaces: Vec<_> = views.iter().map(|v| &v.1).collect();
    gpu.0.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("materials"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureViewArray(&colors) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureViewArray(&surfaces) },
        ],
    })
}

/// Compiles WGSL, turning diagnostics into a readable error with the offending line.
fn compile(device: &wgpu::Device, name: &str, source: &str) -> Result<wgpu::ShaderModule> {
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let desc = wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl(source.into()) };
    // SAFETY: the shaders are our own. Every index comes from a count or an offset in the same scene,
    // and every loop has a fixed limit.
    let module = unsafe { device.create_shader_module_trusted(desc, wgpu::ShaderRuntimeChecks::unchecked()) };
    let Some(error) = pollster::block_on(scope.pop()) else { return Ok(module) };
    let info = pollster::block_on(module.get_compilation_info());
    let notes: Vec<String> = info
        .messages
        .iter()
        .map(|m| {
            let line = m.location.map_or(0, |l| l.line_number as usize);
            format!("{}\n  {line}: {}", m.message, source.lines().nth(line.saturating_sub(1)).unwrap_or_default().trim())
        })
        .collect();
    anyhow::bail!("shader {name}: {error}\n{}", notes.join("\n"))
}

/// Device with the features the renderer needs: indexable texture arrays above all.
pub fn open_device(instance: &wgpu::Instance, surface: Option<&wgpu::Surface<'_>>) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue)> {
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: surface,
        ..wgpu::RequestAdapterOptions::default()
    }))?;
    let needed = wgpu::Features::TEXTURE_BINDING_ARRAY | wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING;
    anyhow::ensure!(
        adapter.features().contains(needed),
        "{} does not support indexable texture arrays, which this renderer requires",
        adapter.get_info().name
    );
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        // Without the clock the game simply runs at one resolution.
        required_features: needed | (adapter.features() & wgpu::Features::TIMESTAMP_QUERY),
        required_limits: adapter.limits(),
        ..wgpu::DeviceDescriptor::default()
    }))?;
    Ok((adapter, device, queue))
}

impl Gpu {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, assets: &Assets, out: [u32; 2], size: [u32; 2]) -> Result<Self> {
        let storage =
            wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None };
        let mut entries = vec![entry(0, UNIFORM)];
        entries.extend((1..=8).map(|i| entry(i, storage)));
        entries.extend((9..=10).map(|i| entry(i, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering))));
        entries.extend((11..=14).map(|i| entry(i, storage)));
        let scene_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("scene"), entries: &entries });
        let count = NonZeroU32::new(u32::try_from(assets.info.len())?).context("WAD has no graphics")?;
        let array = |binding| wgpu::BindGroupLayoutEntry {
            count: Some(count),
            ..entry(binding, texture_type(wgpu::TextureSampleType::Float { filterable: true }))
        };
        let material_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("materials"), entries: &[array(0), array(1)] });
        let step_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("step"), entries: &[entry(0, UNIFORM)] });

        let common = include_str!("../shaders/common.wgsl");
        let module = |name: &str, body: &str| compile(&device, name, &format!("{common}\n{body}"));
        let gbuffer = module("gbuffer", include_str!("../shaders/gbuffer.wgsl"))?;
        let light = module("light", include_str!("../shaders/light.wgsl"))?;
        let denoise = module("denoise", include_str!("../shaders/denoise.wgsl"))?;
        let composite = module("composite", include_str!("../shaders/composite.wgsl"))?;
        let post = module("post", include_str!("../shaders/post.wgsl"))?;
        let layouts = Layouts { scene: &scene_layout, materials: &material_layout, step: &step_layout };
        let pass = |module, vertex, fragment, inputs, targets: &[wgpu::TextureFormat], blend, depth| {
            make_pass(&device, &layouts, &PassSpec { module, vertex, fragment, inputs, targets, blend, depth })
        };
        let full = |module, fragment, inputs, targets: &[wgpu::TextureFormat]| pass(module, "fullscreen", fragment, inputs, targets, None, None);
        let greater = wgpu::CompareFunction::Greater;
        let additive = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;

        let samplers = [wgpu::AddressMode::Repeat, wgpu::AddressMode::ClampToEdge].map(|mode| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                address_mode_u: mode,
                address_mode_v: mode,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                anisotropy_clamp: if mode == wgpu::AddressMode::Repeat { 16 } else { 1 },
                ..wgpu::SamplerDescriptor::default()
            })
        });
        let tex_info = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("texture info"),
            contents: cast_slice::<TexInfo, u8>(&assets.info),
            usage: wgpu::BufferUsages::STORAGE,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame"),
            size: size_of::<FrameUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let steps = (0..ATROUS_PASSES)
            .map(|i| {
                let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents: cast_slice(&[1i32 << i, 0, 0, 0]),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &step_layout,
                    entries: &[wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() }],
                })
            })
            .collect();
        let overlay = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("overlay"),
            size: wgpu::Extent3d { width: 320, height: 200, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let (hud_w, hud_h, art) = &assets.hud;
        let hud_art = device
            .create_texture_with_data(
                &queue,
                &wgpu::TextureDescriptor {
                    label: Some("hud"),
                    size: wgpu::Extent3d { width: *hud_w, height: *hud_h, depth_or_array_layers: 1 },
                    mip_level_count: 1 + hud_w.min(hud_h).ilog2(),
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                },
                wgpu::util::TextureDataOrder::LayerMajor,
                art,
            )
            .create_view(&wgpu::TextureViewDescriptor::default());
        let passes = (
            pass(&gbuffer, "fullscreen", "world", "", &GBUFFER, None, Some((true, wgpu::CompareFunction::Always))),
            pass(&gbuffer, "sprite_vs", "sprite_fs", "", &GBUFFER, None, Some((true, greater))),
            full(&light, "fs", "ffud", &[HDR; 3]),
            full(&denoise, "temporal", "ffffffffff", &[HDR; 3]),
            full(&denoise, "atrous", "ffffffffff", &[HDR; 3]),
            full(&denoise, "atrous_ambient", "ffffffffff", &[HDR]),
            full(&composite, "fog", "fffudffffff", &[HDR]),
            full(&composite, "shade", "fffudffffff", &[HDR]),
            pass(&composite, "particle_vs", "particle_fs", "", &[HDR], Some(additive), Some((false, greater))),
            pass(&composite, "fuzz_vs", "fuzz_fs", "fffufffffff", &[HDR], None, Some((false, greater))),
            pass(&composite, "model_vs", "veil_fs", "fffufffffff", &[HDR], None, Some((true, greater))),
            full(&post, "resolve", "fffdf", &[HDR]),
            full(&post, "bloom_down", "f", &[HDR]),
            pass(&post, "fullscreen", "bloom_up", "f", &[HDR], Some(ADD), None),
            full(&post, "finish", "fffdf", &[OUTPUT]),
            full(&post, "present", "ff", &[OUTPUT]),
            full(&composite, "fog_blend", "fffudffffff", &[HDR]),
        );
        let bounce = full(&light, "bounce", "ffud", &[HDR]);
        let mirror = full(&light, "mirror", "ffud", &[HDR]);
        let solids = pass(&gbuffer, "model_vs", "model_fs", "", &GBUFFER, None, Some((true, greater)));
        let mesh = |contents, usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("meshes"), contents, usage });
        let meshes = [mesh(&assets.models.vertices, wgpu::BufferUsages::VERTEX), mesh(cast_slice(&assets.models.indices), wgpu::BufferUsages::INDEX)];
        let targets = Targets::new(&device, out, size);
        let storages = (0..11).map(|_| Storage::new(&device, 65536)).collect();
        let clock = Clock::new(&device, &queue);
        let gpu = (device, queue);
        let base = upload_materials(&gpu, &material_layout, &assets.originals);
        let best = assets.enhanced.as_ref().map_or_else(|| base.clone(), |m| upload_materials(&gpu, &material_layout, m));
        Ok(Self {
            profile: RefCell::new(None),
            gpu,
            scene_layout,
            materials: [base, best],
            uniform,
            storages,
            tex_info,
            samplers,
            overlay,
            hud_art,
            steps,
            targets,
            sizes: Sizes { out, size, full: size, prev: size },
            clock,
            meshes,
            world: passes.0,
            sprites: passes.1,
            solids,
            bounce,
            mirror,
            light: passes.2,
            temporal: passes.3,
            atrous: passes.4,
            atrous_ambient: passes.5,
            fog: passes.6,
            fog_blend: passes.16,
            shade: passes.7,
            particles: passes.8,
            fuzz: passes.9,
            veil: passes.10,
            resolve: passes.11,
            bloom_down: passes.12,
            bloom_up: passes.13,
            finish: passes.14,
            present: passes.15,
            frame: 0,
            output_index: 0,
        })
    }

    pub fn sizes(&self) -> Sizes {
        self.sizes
    }

    /// Renders at this size from now on, at most the one given to `resize`.
    pub fn set_size(&mut self, size: [u32; 2]) {
        self.sizes.size = [0, 1].map(|i| size[i].min(self.sizes.full[i]));
    }

    /// Size and milliseconds of frames the GPU has finished since the last call.
    pub fn frame_times(&mut self) -> Vec<([u32; 2], f32)> {
        self.clock.as_mut().map(|c| c.finished(&self.gpu.0)).unwrap_or_default()
    }

    pub fn resize(&mut self, out: [u32; 2], size: [u32; 2]) {
        self.targets = Targets::new(&self.gpu.0, out, size);
        self.sizes = Sizes { out, size, full: size, prev: size };
    }

    pub fn set_overlay(&self, rgba: &[u8]) {
        self.gpu.1.write_texture(
            self.overlay.as_image_copy(),
            rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(320 * 4), rows_per_image: None },
            wgpu::Extent3d { width: 320, height: 200, depth_or_array_layers: 1 },
        );
    }

    fn inputs(&self, pass: &Pass, views: &[&wgpu::TextureView]) -> wgpu::BindGroup {
        let entries: Vec<_> = views
            .iter()
            .enumerate()
            .map(|(i, v)| wgpu::BindGroupEntry { binding: i as u32, resource: wgpu::BindingResource::TextureView(v) })
            .collect();
        self.gpu.0.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pass.layout, entries: &entries })
    }

    fn draw_models(&self, pass: &mut wgpu::RenderPass<'_>, draws: &[Draw]) {
        pass.set_vertex_buffer(0, self.meshes[0].slice(..));
        pass.set_index_buffer(self.meshes[1].slice(..), wgpu::IndexFormat::Uint32);
        for d in draws {
            let first = d.level.first_index;
            pass.draw_indexed(first..first + d.level.indices, d.level.base_vertex, d.instance..d.instance + 1);
        }
    }

    /// Everything solid, nearest surface per pixel: the traced level, then billboards and models over it.
    fn draw_geometry(&self, encoder: &mut wgpu::CommandEncoder, scene: &Scene, scene_group: &wgpu::BindGroup, materials: &wgpu::BindGroup) {
        let t = &self.targets;
        let attachments: Vec<_> = t.gbuffer.iter().map(|v| Some(fresh(v))).collect();
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &attachments,
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &t.depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: self.clock.as_ref().and_then(Clock::first_pass),
            ..wgpu::RenderPassDescriptor::default()
        });
        limit(&mut rp, self.sizes.size);
        rp.set_bind_group(0, scene_group, &[]);
        rp.set_bind_group(1, materials, &[]);
        rp.set_bind_group(3, &self.steps[0], &[]);
        for pass in [&self.world, &self.sprites, &self.solids] {
            rp.set_pipeline(&pass.pipeline);
            rp.set_bind_group(2, &self.inputs(pass, &[]), &[]);
            match pass.name {
                "world" => rp.draw(0..3, 0..1),
                "sprite_fs" => rp.draw(0..4, 0..scene.sprites.len() as u32),
                _ => self.draw_models(&mut rp, &scene.actors.draws),
            }
        }
        drop(rp);
        self.profile_pass(encoder, "geometry");
    }

    /// Renders one frame into `surface` (or only into the internal output when `None`).
    pub fn render(&mut self, frame: &FrameUniform, scene: &Scene, options: Options, surface: Option<&wgpu::TextureView>) {
        self.gpu.1.write_buffer(&self.uniform, 0, bytes_of(frame));
        if options.world {
            self.storages[0].upload(&self.gpu, &scene.sectors);
            self.storages[1].upload(&self.gpu, &scene.sides);
            self.storages[2].upload(&self.gpu, &scene.walls);
            self.storages[3].upload(&self.gpu, &scene.sprites);
            self.storages[4].upload(&self.gpu, &scene.lights);
            self.storages[5].upload(&self.gpu, &scene.grid);
            self.storages[6].upload(&self.gpu, &scene.particles);
            self.storages[7].upload(&self.gpu, &scene.actors.bones);
            self.storages[8].upload(&self.gpu, &scene.actors.instances);
            self.storages[9].upload(&self.gpu, &scene.actors.capsules);
            self.storages[10].upload(&self.gpu, &scene.actors.marks);
        }
        if let Some(clock) = self.clock.as_mut().filter(|_| options.world && self.profile.borrow().is_none()) {
            clock.begin(self.sizes.size);
        }
        if !options.hold_last {
            self.output_index ^= 1;
        }
        let s = &self.storages;
        let buffers =
            [&self.uniform, &s[0].buffer, &s[1].buffer, &s[2].buffer, &s[3].buffer, &s[4].buffer, &s[5].buffer, &self.tex_info, &s[6].buffer];
        let mut entries: Vec<_> =
            buffers.iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() }).collect();
        for (i, sampler) in self.samplers.iter().enumerate() {
            entries.push(wgpu::BindGroupEntry { binding: 9 + i as u32, resource: wgpu::BindingResource::Sampler(sampler) });
        }
        for (i, storage) in s[7..].iter().enumerate() {
            entries.push(wgpu::BindGroupEntry { binding: 11 + i as u32, resource: storage.buffer.as_entire_binding() });
        }
        let scene_group =
            self.gpu.0.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("scene"), layout: &self.scene_layout, entries: &entries });
        let materials = &self.materials[usize::from(options.enhanced_textures)];
        let t = &self.targets;
        let (cur, old) = (self.frame & 1, (self.frame & 1) ^ 1);
        let mut encoder = self.gpu.0.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        if options.world {
            self.draw_geometry(&mut encoder, scene, &scene_group, materials);
        }
        let size = self.sizes.size;
        let (half, narrow) = (size.map(|v| v / 2), [size[0].div_ceil(2), size[1]]);
        let mut draw = |pass: &Pass, inputs: &wgpu::BindGroup, step: usize, targets: &[&wgpu::TextureView], area: [u32; 2]| {
            let attachments: Vec<_> = targets.iter().map(|v| Some(fresh(v))).collect();
            let mut rp =
                encoder.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &attachments, ..wgpu::RenderPassDescriptor::default() });
            limit(&mut rp, area);
            rp.set_pipeline(&pass.pipeline);
            rp.set_bind_group(0, &scene_group, &[]);
            if pass.textured {
                rp.set_bind_group(1, materials, &[]);
            }
            rp.set_bind_group(2, inputs, &[]);
            rp.set_bind_group(3, &self.steps[step], &[]);
            rp.draw(0..3, 0..1);
            drop(rp);
            self.profile_pass(&mut encoder, pass.name);
        };
        let g = &t.gbuffer;
        let (scene_view, copy_view) = (view(&t.scene), view(&t.scene_copy));
        if options.world {
            let inputs = self.inputs(&self.light, &[&g[0], &g[1], &g[4], &t.depth]);
            draw(&self.light, &inputs, 0, &[&t.raw[0], &t.geo[cur], &t.lit], size);
            let inputs = self.inputs(&self.bounce, &[&g[0], &g[1], &g[4], &t.depth]);
            draw(&self.bounce, &inputs, 0, &[&t.raw[1]], half);
            let inputs = self.inputs(&self.mirror, &[&g[0], &g[1], &g[4], &t.depth]);
            draw(&self.mirror, &inputs, 0, &[&t.raw[2]], narrow);

            let h = &t.history;
            let inputs = self.inputs(
                &self.temporal,
                &[&t.raw[0], &t.raw[1], &t.raw[2], &t.geo[cur], &h[old][0], &h[old][1], &h[old][2], &t.geo[old], &g[3], &g[1]],
            );
            draw(&self.temporal, &inputs, 0, &h[cur].iter().collect::<Vec<_>>(), size);
            for i in 0..ATROUS_PASSES {
                let src = if i == 0 { &h[cur] } else { &t.filtered[(i - 1) & 1] };
                // Bindings 4-7 are unused by this entry point; history of the other frame fills them.
                let pass = if i < ATROUS_FULL { &self.atrous } else { &self.atrous_ambient };
                let inputs =
                    self.inputs(pass, &[&src[0], &src[1], &src[2], &t.geo[cur], &h[old][0], &h[old][1], &h[old][2], &t.geo[old], &g[3], &g[1]]);
                let dst = &t.filtered[i & 1];
                let all: Vec<_> = dst.iter().collect();
                draw(pass, &inputs, i, if i < ATROUS_FULL { &all } else { &all[1..2] }, size);
            }
            let f = &t.filtered[(ATROUS_PASSES - 1) & 1];
            let views = |fog, scene| [&g[0], &g[1], &g[2], &g[4], &t.depth, &f[0], &f[1], &f[2], fog, scene, &t.lit];
            draw(&self.fog, &self.inputs(&self.fog, &views(&copy_view, &copy_view)), 0, &[&t.fog], half);
            let mut blend = views(&t.fog, &copy_view);
            (blend[5], blend[6]) = (&g[3], &t.fog_history[old]);
            draw(&self.fog_blend, &self.inputs(&self.fog_blend, &blend), 0, &[&t.fog_history[cur]], half);
            draw(&self.shade, &self.inputs(&self.shade, &views(&t.fog_history[cur], &copy_view)), 0, &[&scene_view], size);
        }
        drop(draw);
        self.finish_frame(encoder, scene, options, &scene_group, [&scene_view, &copy_view], surface);
        self.frame += 1;
        if options.world {
            self.sizes.prev = self.sizes.size;
        }
        if let Some(clock) = &mut self.clock {
            clock.end();
        }
    }

    /// Forward layer, anti-aliasing, bloom and everything drawn in screen space.
    fn finish_frame(
        &self,
        mut encoder: wgpu::CommandEncoder,
        scene: &Scene,
        options: Options,
        scene_group: &wgpu::BindGroup,
        [scene_view, copy_view]: [&wgpu::TextureView; 2],
        surface: Option<&wgpu::TextureView>,
    ) {
        let t = &self.targets;
        let g = &t.gbuffer;
        let (cur, old) = (self.frame & 1, (self.frame & 1) ^ 1);
        let materials = &self.materials[usize::from(options.enhanced_textures)];
        let veiled = options.world && !scene.actors.veils.is_empty();
        let fuzzy = options.world && scene.sprites.iter().any(|s| s.flags & (SPR_FUZZ | SPR_MODEL) == SPR_FUZZ);
        if fuzzy || veiled {
            let [width, height] = self.sizes.size;
            let extent = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
            encoder.copy_texture_to_texture(t.scene.as_image_copy(), t.scene_copy.as_image_copy(), extent);
        }
        if fuzzy || veiled || (options.world && !scene.particles.is_empty()) {
            // The first two sample only the scene copy. Binding 4 is the depth buffer elsewhere in this
            // module, but here it is the attachment being tested, so a stand-in fills it.
            let f = &t.filtered[0];
            let behind = [&g[0], &g[1], &g[2], &g[4], &t.raw[0], &f[0], &f[1], &f[2], &t.fog, copy_view, &t.lit];
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                    ..fresh(scene_view)
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..wgpu::RenderPassDescriptor::default()
            });
            limit(&mut rp, self.sizes.size);
            rp.set_bind_group(0, scene_group, &[]);
            rp.set_bind_group(1, materials, &[]);
            rp.set_bind_group(3, &self.steps[0], &[]);
            if veiled {
                rp.set_pipeline(&self.veil.pipeline);
                rp.set_bind_group(2, &self.inputs(&self.veil, &behind), &[]);
                self.draw_models(&mut rp, &scene.actors.veils);
            }
            if fuzzy {
                rp.set_pipeline(&self.fuzz.pipeline);
                rp.set_bind_group(2, &self.inputs(&self.fuzz, &behind), &[]);
                rp.draw(0..4, 0..scene.sprites.len() as u32);
            }
            rp.set_pipeline(&self.particles.pipeline);
            rp.set_bind_group(2, &self.inputs(&self.particles, &[]), &[]);
            rp.draw(0..4, 0..scene.particles.len() as u32);
            drop(rp);
            self.profile_pass(&mut encoder, "forward");
        }
        let mut draw = |pass: &Pass, inputs: &wgpu::BindGroup, target: &wgpu::TextureView, load: bool| {
            let attachment = wgpu::RenderPassColorAttachment {
                ops: wgpu::Operations {
                    load: if load { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::BLACK) },
                    store: wgpu::StoreOp::Store,
                },
                ..fresh(target)
            };
            let last = pass.name == if surface.is_some() { "present" } else { "finish" };
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(attachment)],
                timestamp_writes: self.clock.as_ref().filter(|_| last).and_then(Clock::last_pass),
                ..wgpu::RenderPassDescriptor::default()
            });
            rp.set_pipeline(&pass.pipeline);
            rp.set_bind_group(0, scene_group, &[]);
            if pass.textured {
                rp.set_bind_group(1, materials, &[]);
            }
            rp.set_bind_group(2, inputs, &[]);
            rp.set_bind_group(3, &self.steps[0], &[]);
            rp.draw(0..3, 0..1);
            drop(rp);
            self.profile_pass(&mut encoder, pass.name);
        };
        if options.world {
            let overlay = view(&self.overlay);
            let inputs = self.inputs(&self.resolve, &[scene_view, &t.resolved[old], &g[3], &t.depth, &overlay]);
            draw(&self.resolve, &inputs, &t.resolved[cur], false);
            for i in 0..BLOOM_LEVELS {
                let src = if i == 0 { &t.resolved[cur] } else { &t.bloom[i - 1] };
                draw(&self.bloom_down, &self.inputs(&self.bloom_down, &[src]), &t.bloom[i], false);
            }
            for i in (1..BLOOM_LEVELS).rev() {
                draw(&self.bloom_up, &self.inputs(&self.bloom_up, &[&t.bloom[i]]), &t.bloom[i - 1], true);
            }
        }
        let overlay = view(&self.overlay);
        let outputs = [view(&t.output[self.output_index]), view(&t.output[self.output_index ^ 1])];
        let inputs = self.inputs(&self.finish, &[&t.resolved[cur], &t.bloom[0], &self.hud_art, &t.depth, &overlay]);
        draw(&self.finish, &inputs, &outputs[0], false);
        if let Some(surface) = surface {
            draw(&self.present, &self.inputs(&self.present, &[&outputs[0], &outputs[1]]), surface, false);
        }
        drop(draw);
        if let Some(clock) = &self.clock {
            clock.collect(&mut encoder);
        }
        self.gpu.1.submit([encoder.finish()]);
    }

    /// Reads back the last rendered frame as RGB.
    pub fn read_output(&self) -> Result<(u32, u32, Vec<u8>)> {
        let [w, h] = self.sizes.out;
        let stride = (w * 4).next_multiple_of(256);
        let buffer = self.gpu.0.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(stride * h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.gpu.0.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            self.targets.output[self.output_index].as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(stride), rows_per_image: None },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.gpu.1.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("read back"));
        self.wait()?;
        let data = buffer.slice(..).get_mapped_range()?;
        let mut rgb = Vec::with_capacity((w * h * 3) as usize);
        for row in data.chunks_exact(stride as usize) {
            for px in row[..(w * 4) as usize].as_chunks::<4>().0 {
                rgb.extend([px[2], px[1], px[0]]);
            }
        }
        Ok((w, h, rgb))
    }

    /// Begins per-pass timing; `take_timings` ends it.
    pub fn start_profile(&self) {
        *self.profile.borrow_mut() = Some(Vec::new());
    }

    pub fn take_timings(&self) -> Timings {
        self.profile.take().unwrap_or_default()
    }

    fn profile_pass(&self, encoder: &mut wgpu::CommandEncoder, name: &'static str) {
        if let Some(timings) = self.profile.borrow_mut().as_mut() {
            let fresh = self.gpu.0.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            let start = Instant::now();
            self.gpu.1.submit([std::mem::replace(encoder, fresh).finish()]);
            if self.wait().is_ok() {
                timings.push((name, start.elapsed().as_secs_f32() * 1000.0));
            }
        }
    }

    pub fn wait(&self) -> Result<()> {
        self.gpu.0.poll(wgpu::PollType::wait_indefinitely())?;
        Ok(())
    }
}

/// Confines drawing to the part of the targets in use.
fn limit(pass: &mut wgpu::RenderPass<'_>, [width, height]: [u32; 2]) {
    pass.set_viewport(0.0, 0.0, width as f32, height as f32, 0.0, 1.0);
    pass.set_scissor_rect(0, 0, width, height);
}

/// A colour target whose old contents do not matter.
fn fresh(view: &wgpu::TextureView) -> wgpu::RenderPassColorAttachment<'_> {
    wgpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
    }
}

const ADD: wgpu::BlendState = {
    let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
    wgpu::BlendState { color: add, alpha: add }
};
