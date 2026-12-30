mod builtin;
mod runtime;

use crate::context::Context;
use librashader::{
    presets::ShaderFeatures,
    runtime::{Size, Viewport},
};
use librashader_runtime::parameters::FilterChainParameters;
use std::error::Error;
use std::sync::Arc;

pub type Filter = String;

/// Tells a filter how many physical pixels make up a logical one, for filters
/// that declare a parameter with this name.
const DISPLAY_SCALE_PARAMETER: &str = "omni_display_scale";

/// How `newpixiecrt` bends the picture, kept in step with `newpixie-crt.slang`.
const CRT_OVERSCAN: f32 = 1.008;
const CRT_CURVE: [f32; 2] = [0.030, 0.050];

/// Where the terminal drew what the CRT filter shows at `x`, `y`.
fn crt_scene_position(x: f32, y: f32, width: f32, height: f32) -> (f32, f32) {
    let (flat_x, flat_y) = (x / width * 2.0 - 1.0, y / height * 2.0 - 1.0);
    // Drags can leave the window, where the bend would keep growing
    let (near_x, near_y) = (flat_x.clamp(-1.0, 1.0), flat_y.clamp(-1.0, 1.0));
    let bent_x = flat_x * (CRT_OVERSCAN + CRT_CURVE[0] * near_y * near_y);
    let bent_y = flat_y * (CRT_OVERSCAN + CRT_CURVE[1] * near_x * near_x);
    ((bent_x * 0.5 + 0.5) * width, (bent_y * 0.5 + 0.5) * height)
}

/// How `stereo` and `vr` place the terminal, kept in step with `vr.slang`.
const EYE_MARGIN: f32 = 1.025;
const EYE_DEPTH: f32 = 0.006;
const EYE_BOW: f32 = 0.012;
const EYE_BEND: [f32; 2] = [0.28, 0.10];
const EYE_REACH: f32 = 1.22;

/// Where the terminal drew what either eye of a side by side filter shows at
/// `x`, `y`.
fn eye_scene_position(x: f32, y: f32, width: f32, height: f32, lens: bool) -> (f32, f32) {
    let half = width * 0.5;
    let (eye, x) = if x < half { (1.0, x) } else { (-1.0, x - half) };
    // Drags can leave the window, where the bend would keep growing
    let mut pos_x = (x / half * 2.0 - 1.0).clamp(-1.0, 1.0);
    let mut pos_y = (y / height * 2.0 - 1.0).clamp(-1.0, 1.0);
    if lens {
        let short = half.min(height);
        let (round_x, round_y) = (pos_x * half / short, pos_y * height / short);
        let r2 = round_x * round_x + round_y * round_y;
        let bend = (1.0 + EYE_BEND[0] * r2 + EYE_BEND[1] * r2 * r2) / EYE_REACH;
        pos_x = round_x * bend;
        pos_y = round_y * bend * width / height;
    }
    pos_x = pos_x * EYE_MARGIN - eye * (EYE_DEPTH + EYE_BOW * pos_x * pos_x);
    ((pos_x * 0.5 + 0.5) * width, (pos_y * 0.5 + 0.5) * height)
}

/// Built-in filters that move the picture, which clicks have to follow.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Warp {
    Crt,
    Stereo,
    Vr,
}

impl Warp {
    fn of(filter: &str) -> Option<Self> {
        match filter.to_lowercase().as_str() {
            "newpixiecrt" => Some(Self::Crt),
            "stereo" => Some(Self::Stereo),
            "vr" => Some(Self::Vr),
            _ => None,
        }
    }

    fn scene_position(self, x: f32, y: f32, width: f32, height: f32) -> (f32, f32) {
        match self {
            Self::Crt => crt_scene_position(x, y, width, height),
            Self::Stereo => eye_scene_position(x, y, width, height, false),
            Self::Vr => eye_scene_position(x, y, width, height, true),
        }
    }
}

/// The GPU handles filters need, so they can run without a window.
#[derive(Clone, Copy)]
pub(crate) struct Gpu<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
}

impl<'a> From<&'a Context<'_>> for Gpu<'a> {
    fn from(ctx: &'a Context<'_>) -> Self {
        Self {
            device: &ctx.device,
            queue: &ctx.queue,
        }
    }
}

/// Textures that depend on the size of the window.
struct Targets {
    size: wgpu::Extent3d,
    format: wgpu::TextureFormat,
    /// What the terminal draws into while filters are on.
    scene: Arc<wgpu::Texture>,
    /// Filters expect sRGB encoded values. When the window format decodes them
    /// on read, this holds a copy of the scene that does not.
    encoded_scene: Option<Arc<wgpu::Texture>>,
    /// Same for the result, copied to the window at the end.
    encoded_output: Option<Arc<wgpu::Texture>>,
    /// What each filter but the last draws into.
    between: Vec<Arc<wgpu::Texture>>,
}

impl Targets {
    fn new(
        device: &wgpu::Device,
        size: wgpu::Extent3d,
        format: wgpu::TextureFormat,
        filters: usize,
    ) -> Self {
        let texture = |label, format| {
            Arc::new(device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::COPY_SRC
                    | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            }))
        };
        let encoded = format.remove_srgb_suffix();

        Self {
            size,
            format,
            scene: texture("Filter Scene", format),
            encoded_scene: format
                .is_srgb()
                .then(|| texture("Filter Encoded Scene", encoded)),
            encoded_output: format
                .is_srgb()
                .then(|| texture("Filter Encoded Output", encoded)),
            between: (1..filters)
                .map(|_| texture("Filter Intermediate", encoded))
                .collect(),
        }
    }
}

/// A brush for applying RetroArch filters.
#[derive(Default)]
pub struct FiltersBrush {
    filter_chains: Vec<runtime::FilterChain>,
    /// How the loaded filters move the picture, in the order they run.
    warps: Vec<Warp>,
    targets: Option<Targets>,
    framecount: usize,
}

impl FiltersBrush {
    #[inline]
    pub fn update_filters(&mut self, ctx: &Context, filters: &[Filter]) {
        self.filter_chains.clear();
        self.warps.clear();
        self.targets = None;

        // Only an sRGB window needs the result copied into it
        if ctx.format.is_srgb()
            && !ctx
                .surface_caps()
                .usages
                .contains(wgpu::TextureUsages::COPY_DST)
        {
            tracing::warn!("Filters are off: the selected backend does not support them");
            return;
        }

        self.load(ctx.into(), filters);
    }

    /// Load every filter that works, logging and skipping the ones that do not.
    fn load(&mut self, gpu: Gpu, filters: &[Filter]) {
        for filter in filters {
            tracing::debug!("Loading filter {filter}");

            // Anything the GPU rejects would otherwise abort the terminal
            let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
            let chain = load_filter(gpu, filter);
            let rejected = futures::executor::block_on(scope.pop());

            match (chain, rejected) {
                (Ok(chain), None) => {
                    self.filter_chains.push(chain);
                    self.warps.extend(Warp::of(filter));
                }
                (Ok(_), Some(err)) => {
                    tracing::error!("Failed to load filter {filter}: {err}")
                }
                (Err(err), _) => {
                    tracing::error!("Failed to load filter {filter}: {}", describe(&*err))
                }
            }
        }
    }

    /// Where the terminal drew what the window shows at `x`, `y`, so clicks land
    /// on the text under the pointer. Everything is in pixels.
    pub(crate) fn scene_position(
        &self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> (f32, f32) {
        if width <= 0.0 || height <= 0.0 {
            return (x, y);
        }
        // The last filter is the one on screen, so undo it first
        self.warps.iter().rev().fold((x, y), |(x, y), warp| {
            warp.scene_position(x, y, width, height)
        })
    }

    /// The texture to draw the terminal into, or `None` to draw straight to the
    /// window because no filter is on. Call [`Self::render`] afterwards.
    pub(crate) fn scene_view(
        &mut self,
        gpu: Gpu,
        window: &wgpu::Texture,
    ) -> Option<wgpu::TextureView> {
        if self.filter_chains.is_empty() {
            return None;
        }

        let (size, format) = (window.size(), window.format());
        if self
            .targets
            .as_ref()
            .is_none_or(|targets| targets.size != size || targets.format != format)
        {
            self.targets = Some(Targets::new(
                gpu.device,
                size,
                format,
                self.filter_chains.len(),
            ));
        }

        self.targets.as_ref().map(|targets| {
            targets
                .scene
                .create_view(&wgpu::TextureViewDescriptor::default())
        })
    }

    /// Run the filters over the scene and draw the result to the window.
    pub(crate) fn render(
        &mut self,
        gpu: Gpu,
        encoder: &mut wgpu::CommandEncoder,
        window: &wgpu::Texture,
        display_scale: f32,
    ) {
        let Some(targets) = &self.targets else {
            return;
        };

        let mut input = &targets.scene;
        if let Some(encoded) = &targets.encoded_scene {
            encoder.copy_texture_to_texture(
                input.as_image_copy(),
                encoded.as_image_copy(),
                targets.size,
            );
            input = encoded;
        }
        let output = targets.encoded_output.as_deref().unwrap_or(window);

        // Framecount should be added forever (upstream: raphamorim/rio#753)
        self.framecount = self.framecount.wrapping_add(1);

        for (idx, filter) in self.filter_chains.iter_mut().enumerate() {
            let next = targets.between.get(idx);
            let target = next.map_or(output, |texture| texture);

            let parameters = filter.parameters();
            if parameters
                .parameter_value(DISPLAY_SCALE_PARAMETER)
                .is_some_and(|scale| scale != display_scale)
            {
                parameters.set_parameter_value(DISPLAY_SCALE_PARAMETER, display_scale);
            }

            let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());
            let output_view = runtime::WgpuOutputView::new_from_raw(
                &target_view,
                Size::new(targets.size.width, targets.size.height),
                target.format(),
            );
            let result = Viewport::new_render_target_sized_origin(output_view, None)
                .map_err(Into::into)
                .and_then(|viewport| {
                    filter.frame(
                        input.clone(),
                        &viewport,
                        encoder,
                        self.framecount,
                        None,
                        gpu,
                    )
                });
            if let Err(err) = result {
                tracing::error!("Filter rendering failed: {err}");
            }

            if let Some(next) = next {
                input = next;
            }
        }

        if let Some(encoded) = &targets.encoded_output {
            encoder.copy_texture_to_texture(
                encoded.as_image_copy(),
                window.as_image_copy(),
                targets.size,
            );
        }
    }
}

/// Load a built-in filter by name, or a preset file by path.
fn load_filter(gpu: Gpu, filter: &str) -> Result<runtime::FilterChain, Box<dyn Error>> {
    let chain = match builtin::load(&filter.to_lowercase()) {
        Some(pack) => {
            runtime::FilterChain::load_from_pack(pack?, gpu.device, gpu.queue, None)
        }
        None => runtime::FilterChain::load_from_path(
            filter,
            ShaderFeatures::NONE,
            gpu.device,
            gpu.queue,
            None,
        ),
    };
    Ok(chain?)
}

/// The error followed by everything that caused it.
fn describe(err: &dyn Error) -> String {
    let mut text = err.to_string();
    let mut source = err.source();
    while let Some(err) = source {
        text = format!("{text}: {err}");
        source = err.source();
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A device that validates every call but draws nothing, so this runs without a GPU
    fn validating_device() -> (wgpu::Device, wgpu::Queue) {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::NOOP,
            backend_options: wgpu::BackendOptions {
                noop: wgpu::NoopBackendOptions { enable: true },
                ..Default::default()
            },
            ..Default::default()
        });
        let adapter = futures::executor::block_on(
            instance.request_adapter(&wgpu::RequestAdapterOptions::default()),
        )
        .unwrap();
        futures::executor::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: wgpu::Features::ADDRESS_MODE_CLAMP_TO_BORDER,
            ..Default::default()
        }))
        .unwrap()
    }

    fn texture(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("window"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        })
    }

    fn brush(gpu: Gpu, filters: &[&str]) -> FiltersBrush {
        let filters: Vec<Filter> = filters.iter().map(|f| f.to_string()).collect();
        let mut brush = FiltersBrush::default();
        brush.load(gpu, &filters);
        brush
    }

    /// Draw one frame, panicking on anything the GPU would reject
    fn draw(gpu: Gpu, brush: &mut FiltersBrush, window: &wgpu::Texture) {
        assert!(brush.scene_view(gpu, window).is_some());
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        brush.render(gpu, &mut encoder, window, 2.0);
        gpu.queue.submit([encoder.finish()]);
    }

    #[test]
    fn builtin_filters_build_valid_pipelines() {
        let (device, queue) = validating_device();
        for name in ["newpixiecrt", "stereo", "vr"] {
            let pack = builtin::load(name).unwrap().unwrap();
            runtime::FilterChain::load_from_pack(pack, &device, &queue, None).unwrap();
        }
    }

    #[test]
    fn filters_survive_resizing_and_chaining() {
        let (device, queue) = validating_device();
        let gpu = Gpu {
            device: &device,
            queue: &queue,
        };
        for names in [
            &["newpixiecrt"][..],
            &["newpixiecrt", "vr"],
            &["stereo"],
            &["vr", "NewPixieCRT", "newpixiecrt"],
        ] {
            let mut brush = brush(gpu, names);
            assert_eq!(brush.filter_chains.len(), names.len());
            for format in [
                wgpu::TextureFormat::Bgra8Unorm,
                wgpu::TextureFormat::Bgra8UnormSrgb,
            ] {
                for (width, height) in [(800, 600), (1600, 900), (320, 200), (1, 1)] {
                    let window = texture(&device, width, height, format);
                    draw(gpu, &mut brush, &window);
                    draw(gpu, &mut brush, &window);
                }
            }
        }
    }

    #[test]
    fn crt_filter_follows_the_display_scale() {
        let (device, queue) = validating_device();
        let gpu = Gpu {
            device: &device,
            queue: &queue,
        };
        let mut brush = brush(gpu, &["newpixiecrt"]);
        let window = texture(&device, 800, 600, wgpu::TextureFormat::Bgra8Unorm);
        draw(gpu, &mut brush, &window);
        assert_eq!(
            brush.filter_chains[0]
                .parameters()
                .parameter_value(DISPLAY_SCALE_PARAMETER),
            Some(2.0)
        );
    }

    #[test]
    fn clicks_follow_the_crt_bend() {
        let (device, queue) = validating_device();
        let gpu = Gpu {
            device: &device,
            queue: &queue,
        };
        let (width, height) = (1920.0, 1080.0);
        let flat = brush(gpu, &["no-such-filter"]);
        assert_eq!(flat.scene_position(5.0, 9.0, width, height), (5.0, 9.0));

        let crt = brush(gpu, &["NewPixieCRT"]);
        let (x, y) = crt.scene_position(960.0, 540.0, width, height);
        assert!((x - 960.0).abs() < 0.01 && (y - 540.0).abs() < 0.01);

        // The corner of the window shows the glass around the picture
        let (x, y) = crt.scene_position(0.0, 0.0, width, height);
        assert!((x + 36.48).abs() < 0.01, "{x}");
        assert!((y + 31.32).abs() < 0.01, "{y}");

        // A drag far above the window keeps its column
        let (inside, _) = crt.scene_position(300.0, 0.0, width, height);
        let (outside, _) = crt.scene_position(300.0, -9000.0, width, height);
        assert_eq!(inside, outside);

        // Two of them bend twice
        let twice = brush(gpu, &["newpixiecrt", "newpixiecrt"]);
        let (x, y) = crt.scene_position(200.0, 100.0, width, height);
        assert_eq!(
            twice.scene_position(200.0, 100.0, width, height),
            crt.scene_position(x, y, width, height)
        );
    }

    #[test]
    fn click_bend_matches_the_crt_shader() {
        let shader = include_str!("builtin/newpixiecrt/newpixie-crt.slang");
        let [x, y] = CRT_CURVE;
        for line in [
            format!("const vec2 CURVE = vec2({x:.3}, {y:.3});"),
            format!("const float OVERSCAN = {CRT_OVERSCAN:.3};"),
            "flat_pos * (OVERSCAN + CURVE * flat_pos.yx * flat_pos.yx)".to_string(),
        ] {
            assert!(shader.contains(&line), "{line}");
        }
    }

    #[test]
    fn clicks_work_in_either_eye() {
        let (width, height) = (1920.0, 1080.0);
        for warp in [Warp::Stereo, Warp::Vr] {
            // The middle of each half shows the middle of the terminal
            for x in [480.0, 1440.0] {
                let (x, y) = warp.scene_position(x, 540.0, width, height);
                assert!((x - 960.0).abs() < 8.0, "{warp:?} {x}");
                assert!((y - 540.0).abs() < 0.01, "{warp:?} {y}");
            }
            // The eyes see the same spot from slightly different angles
            let (left, _) = warp.scene_position(200.0, 540.0, width, height);
            let (right, _) = warp.scene_position(1160.0, 540.0, width, height);
            assert!(left < right && right - left < 40.0, "{warp:?}");

            // Neither eye loses the first or last column
            for (start, end) in [(0.0, 959.0), (960.0, 1919.0)] {
                let (first, _) = warp.scene_position(start, 540.0, width, height);
                let (last, _) = warp.scene_position(end, 540.0, width, height);
                assert!(
                    first <= 0.0 && last >= width - 1.0,
                    "{warp:?} {first} {last}"
                );
            }
        }
        // Without lenses each half is the whole terminal squeezed
        let (_, y) = Warp::Stereo.scene_position(100.0, 77.0, width, height);
        assert!((y - 77.0).abs() < 0.01);
    }

    #[test]
    fn clicks_undo_the_last_filter_first() {
        let (device, queue) = validating_device();
        let gpu = Gpu {
            device: &device,
            queue: &queue,
        };
        let (width, height) = (1920.0, 1080.0);
        let both = brush(gpu, &["newpixiecrt", "stereo"]);
        let (x, y) = Warp::Stereo.scene_position(100.0, 80.0, width, height);
        assert_eq!(
            both.scene_position(100.0, 80.0, width, height),
            Warp::Crt.scene_position(x, y, width, height)
        );
    }

    #[test]
    fn eye_positions_match_the_shader() {
        let shader = include_str!("builtin/vr/vr.slang");
        let [near, far] = EYE_BEND;
        for line in [
            format!("const float MARGIN = {EYE_MARGIN:.3};"),
            format!("const float DEPTH = {EYE_DEPTH:.3};"),
            format!("const float BOW = {EYE_BOW:.3};"),
            format!("const vec2 BEND = vec2({near:.2}, {far:.2});"),
            format!("const float REACH = {EYE_REACH:.2};"),
        ] {
            assert!(shader.contains(&line), "{line}");
        }
    }

    #[test]
    fn broken_filters_are_skipped() {
        let (device, queue) = validating_device();
        let gpu = Gpu {
            device: &device,
            queue: &queue,
        };
        let dir = builtin::ScratchDir::new().unwrap();
        let write = |name: &str, content: &str| {
            let path = dir.path().join(name);
            std::fs::write(&path, content).unwrap();
            path.to_str().unwrap().to_string()
        };

        write("garbage.slang", "#version 450\nnot a shader\n");
        let garbage = write("garbage.slangp", "shaders = 1\nshader0 = garbage.slang\n");

        // Parses, but the fragment stage reads a value the vertex stage never
        // writes, which only the device notices
        write(
            "rejected.slang",
            "#version 450
layout(std140, set = 0, binding = 0) uniform UBO { mat4 MVP; } global;
#pragma stage vertex
layout(location = 0) in vec4 Position;
layout(location = 1) in vec2 TexCoord;
layout(location = 0) out vec2 uv;
void main() { gl_Position = global.MVP * Position; uv = TexCoord; }
#pragma stage fragment
layout(location = 0) in vec2 uv;
layout(location = 1) in vec4 missing;
layout(location = 0) out vec4 FragColor;
layout(set = 0, binding = 2) uniform sampler2D Source;
void main() { FragColor = texture(Source, uv) + missing; }
",
        );
        let rejected =
            write("rejected.slangp", "shaders = 1\nshader0 = rejected.slang\n");
        let err = load_filter(gpu, &rejected).err().unwrap();
        assert!(describe(&*err).contains("rejected"), "{}", describe(&*err));

        let missing = dir.path().join("missing.slangp");
        let mut brush = brush(
            gpu,
            &[
                "no-such-filter",
                missing.to_str().unwrap(),
                dir.path().to_str().unwrap(),
                &garbage,
                &rejected,
                "newpixiecrt",
            ],
        );
        assert_eq!(brush.filter_chains.len(), 1);
        let window = texture(&device, 800, 600, wgpu::TextureFormat::Bgra8Unorm);
        draw(gpu, &mut brush, &window);
    }

    #[test]
    fn without_working_filters_the_window_is_drawn_directly() {
        let (device, queue) = validating_device();
        let gpu = Gpu {
            device: &device,
            queue: &queue,
        };
        let window = texture(&device, 800, 600, wgpu::TextureFormat::Bgra8Unorm);
        let mut brush = brush(gpu, &["no-such-filter"]);
        assert!(brush.scene_view(gpu, &window).is_none());
    }
}
