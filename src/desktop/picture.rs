//! Shows the picture of the game with the graphics card, as large as it fits with its shape of 4 : 3. The
//! card gets the numbers of the colours of the points and the 256 colours, and finds the colour of each
//! point itself (palette.wgsl). The launcher gives the colours themselves (picture.wgsl).

use super::RACE_SHAPE;
use rustrally::computer::{MENU_HEIGHT, MENU_WIDTH, Mode, RACE_HEIGHT, RACE_WIDTH, Window};
use rustrally::diagnostics::log;
use rustrally::drawing::modern::ModernPicture;
use rustrally::menus::wide::{self, EDGES_WIDTH};
use std::sync::Arc;
use winit::dpi::PhysicalSize;
use winit::event_loop::OwnedDisplayHandle;

const SCALE_SIZE: usize = 16; // of `Scale` in picture.wgsl
const SHOWN_SIZE: usize = 32; // of `Shown` in palette.wgsl
const PALETTE_SIZE: usize = 16 * 256;

/// Where the picture of a mode waits for the window.
struct Picture {
    size: wgpu::Extent3d,
    texture: wgpu::Texture,
    layer: Option<wgpu::Texture>, // of the game, see `layer` in palette.wgsl
    bindings: wgpu::BindGroup,
}

/// What the pictures of the game share.
struct Uniforms<'a> {
    device: &'a wgpu::Device,
    pipeline: &'a wgpu::RenderPipeline,
    shown: &'a wgpu::Buffer,
    palette: &'a wgpu::Buffer,
    edges: &'a wgpu::Texture,
}

/// What palette.wgsl needs besides the picture: see `Shown` there.
struct Shown {
    size: [f32; 2],
    factor: [f32; 2],
    start: [f32; 2],
    width: f32,
    seen: f32,
}

impl Shown {
    fn bytes(&self) -> Vec<u8> {
        let Shown { size, factor, start, width, seen } = *self;
        [size, factor, start, [width, seen]].as_flattened().iter().flat_map(|part| part.to_ne_bytes()).collect()
    }
}

pub struct Screen {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline, // of the launcher
    scale: wgpu::Buffer,
    game_pipeline: wgpu::RenderPipeline,
    shown: wgpu::Buffer,
    palette: wgpu::Buffer,
    edges: wgpu::Texture,                  // of the background of the menus, see menus/wide.rs
    menu_background: Option<Arc<Vec<u8>>>, // whose edges are there already
    side: usize,                           // how much of it was last shown at each side of the menus
    menus: Picture,
    race: Picture,
    modern_race: Option<Picture>, // as large as the last one that was shown
    is_layer_clear: bool,         // of that one: nothing below the scenery is seen
    setup: Option<Picture>,       // as large as the window, see setup.rs
    pub card: String,             // for the log, which the launcher opens later
}

/// The middle of the window: left, top, width and height. `shape` is how wide the picture is for a height of 240.
fn place_of_picture(width: u32, height: u32, shape: u32) -> [u32; 4] {
    let wide = (height * shape / RACE_SHAPE).min(width);
    let high = (width * RACE_SHAPE / shape).min(height);
    [(width - wide) / 2, (height - high) / 2, wide.max(1), high.max(1)]
}

/// Only races have one.
fn modern_picture(window: &Window) -> Option<&ModernPicture> {
    window.modern.as_ref().filter(|_| window.mode == Mode::Race)
}

/// All systems show the numbers of the original as they are, also where they are mixed.
fn choose_format(surface: &wgpu::Surface, adapter: &wgpu::Adapter) -> Option<wgpu::TextureFormat> {
    use wgpu::TextureFormat::{Bgra8Unorm, Rgba8Unorm};
    let formats = surface.get_capabilities(adapter).formats;
    formats.iter().find(|format| matches!(format, Bgra8Unorm | Rgba8Unorm)).or(formats.first()).copied()
}

fn texture(device: &wgpu::Device, width: usize, height: usize, format: wgpu::TextureFormat) -> (wgpu::Extent3d, wgpu::Texture) {
    let size = wgpu::Extent3d { width: width as u32, height: height as u32, depth_or_array_layers: 1 };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    (size, texture)
}

fn bindings(device: &wgpu::Device, pipeline: &wgpu::RenderPipeline, resources: &[wgpu::BindingResource]) -> wgpu::BindGroup {
    let entries: Vec<_> =
        (0..).zip(resources).map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource: resource.clone() }).collect();
    let layout = &pipeline.get_bind_group_layout(0);
    device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
}

fn pipeline(device: &wgpu::Device, shader: wgpu::ShaderModuleDescriptor, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    let shader = &device.create_shader_module(shader);
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("corner"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("colour"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Each point has `bytes`.
fn write(queue: &wgpu::Queue, texture: &wgpu::Texture, points: &[u8], size: wgpu::Extent3d, bytes: u32) {
    let lines = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bytes * size.width), rows_per_image: None };
    queue.write_texture(texture.as_image_copy(), &points[..(bytes * size.width * size.height) as usize], lines, size);
}

fn uniforms(device: &wgpu::Device, size: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: size as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Picture {
    /// Of the launcher: red, green, blue and 255 for each point.
    fn of_colours(
        device: &wgpu::Device,
        pipeline: &wgpu::RenderPipeline,
        scale: &wgpu::Buffer,
        width: usize,
        height: usize,
    ) -> Picture {
        let (size, texture) = self::texture(device, width, height, wgpu::TextureFormat::Rgba8Unorm);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let view = texture.create_view(&Default::default());
        let resources =
            [wgpu::BindingResource::TextureView(&view), wgpu::BindingResource::Sampler(&sampler), scale.as_entire_binding()];
        Picture { size, texture, layer: None, bindings: bindings(device, pipeline, &resources) }
    }

    /// Of the game: the number of a colour for each point, and with `has_layer` what is below the scenery.
    fn of_numbers(uniforms: &Uniforms, width: usize, height: usize, has_layer: bool) -> Picture {
        let Uniforms { device, pipeline, shown, palette, edges } = uniforms;
        let (size, texture) = self::texture(device, width, height, wgpu::TextureFormat::R8Uint);
        let (layer_width, layer_height) = if has_layer { (width, height) } else { (1, 1) };
        let (_, layer) = self::texture(device, layer_width, layer_height, wgpu::TextureFormat::Rg8Uint);
        let view = |texture: &wgpu::Texture| texture.create_view(&Default::default());
        let (points, edges, below) = (view(&texture), view(edges), view(&layer));
        let resources = [
            wgpu::BindingResource::TextureView(&points),
            shown.as_entire_binding(),
            palette.as_entire_binding(),
            wgpu::BindingResource::TextureView(&edges),
            wgpu::BindingResource::TextureView(&below),
        ];
        Picture { size, texture, layer: Some(layer), bindings: bindings(device, pipeline, &resources) }
    }

    fn write(&self, queue: &wgpu::Queue, points: &[u8]) {
        write(queue, &self.texture, points, self.size, 1);
    }

    /// Two bytes for each point.
    fn write_layer(&self, queue: &wgpu::Queue, layer: &[u8]) {
        if let Some(texture) = &self.layer {
            write(queue, texture, layer, texture.size(), 2);
        }
    }
}

impl Screen {
    pub fn new(display: OwnedDisplayHandle, window: Arc<winit::window::Window>) -> Result<Screen, String> {
        // WGPU_BACKEND=gl and the like choose another one.
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(display)));
        let size = window.inner_size();
        let surface = instance.create_surface(window).map_err(|error| error.to_string())?;
        let wanted = wgpu::RequestAdapterOptions { compatible_surface: Some(&surface), ..Default::default() };
        let adapter = pollster::block_on(instance.request_adapter(&wanted)).map_err(|error| error.to_string())?;
        let about = adapter.get_info();
        let card = format!("graphics card: {} with {}", about.name, about.backend);
        log(&card);
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|error| error.to_string())?;
        let format = choose_format(&surface, &adapter).ok_or("the graphics card cannot show a window")?;
        let modes = surface.get_capabilities(&adapter).present_modes;
        let is_fast = modes.contains(&wgpu::PresentMode::Mailbox);
        let config = wgpu::SurfaceConfiguration {
            format,
            present_mode: if is_fast { wgpu::PresentMode::Mailbox } else { wgpu::PresentMode::Fifo },
            desired_maximum_frame_latency: 1,
            ..surface
                .get_default_config(&adapter, size.width.max(1), size.height.max(1))
                .ok_or("the graphics card cannot show a window")?
        };
        surface.configure(&device, &config);

        let pipeline = self::pipeline(&device, wgpu::include_wgsl!("picture.wgsl"), format);
        let game_pipeline = self::pipeline(&device, wgpu::include_wgsl!("palette.wgsl"), format);
        let (scale, shown, palette) =
            (uniforms(&device, SCALE_SIZE), uniforms(&device, SHOWN_SIZE), uniforms(&device, PALETTE_SIZE));
        let (_, edges) = texture(&device, EDGES_WIDTH, MENU_HEIGHT, wgpu::TextureFormat::R8Uint);
        let uniforms = Uniforms { device: &device, pipeline: &game_pipeline, shown: &shown, palette: &palette, edges: &edges };
        let menus = Picture::of_numbers(&uniforms, MENU_WIDTH, MENU_HEIGHT, false);
        let race = Picture::of_numbers(&uniforms, RACE_WIDTH, RACE_HEIGHT, false);
        Ok(Screen {
            surface,
            config,
            device,
            queue,
            pipeline,
            scale,
            game_pipeline,
            shown,
            palette,
            edges,
            menu_background: None,
            side: 0,
            menus,
            race,
            modern_race: None,
            is_layer_clear: true,
            setup: None,
            card,
        })
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width > 0 && size.height > 0 {
            (self.config.width, self.config.height) = (size.width, size.height);
            self.surface.configure(&self.device, &self.config);
        }
    }

    fn place_of_picture(&self, window: &Window) -> [u32; 4] {
        let shape = match window.mode {
            Mode::Menus => (MENU_WIDTH + 2 * self.side) / 2, // the points of the menus are square
            Mode::Race => modern_picture(window).map_or(RACE_WIDTH, |modern| modern.size().0),
        };
        place_of_picture(self.config.width, self.config.height, shape as u32)
    }

    /// How much of the wide background fits beside the menus in the window.
    fn side_of_menus(&self, window: &Window, is_wide: bool) -> usize {
        if window.mode != Mode::Menus || !is_wide || window.menu_background.is_none() {
            return 0;
        }
        let room = self.config.width as usize * MENU_HEIGHT / self.config.height.max(1) as usize;
        room.saturating_sub(MENU_WIDTH) / 2
    }

    fn uniforms(&self) -> Uniforms<'_> {
        Uniforms {
            device: &self.device,
            pipeline: &self.game_pipeline,
            shown: &self.shown,
            palette: &self.palette,
            edges: &self.edges,
        }
    }

    /// The points of the window, and the edges of the background of the menus when it is new, go to the graphics card.
    fn upload(&mut self, window: &Window, is_wide: bool) {
        self.side = self.side_of_menus(window, is_wide);
        let modern = modern_picture(window);
        let (width, height) = match modern {
            Some(modern) => modern.size(),
            None if window.mode == Mode::Menus => (MENU_WIDTH + 2 * self.side, MENU_HEIGHT),
            None => window.size(),
        };
        let mut shown =
            Shown { size: [width as f32, height as f32], factor: [0.0; 2], start: [0.0; 2], width: width as f32, seen: 1.0 };
        match window.mode {
            Mode::Menus => {
                if let Some(background) = &window.menu_background
                    && self.menu_background.as_ref().is_none_or(|uploaded| !Arc::ptr_eq(uploaded, background))
                {
                    write(&self.queue, &self.edges, &wide::edges(background), self.edges.size(), 1);
                    self.menu_background = Some(background.clone());
                }
                self.menus.write(&self.queue, &window.points);
                shown.start = [-(self.side as f32), 0.0];
                shown.width = MENU_WIDTH as f32;
                if let Some(background) = window.menu_background.as_deref().filter(|_| self.side > 0) {
                    shown.seen = wide::seen_sides(&window.points, background);
                }
            }
            Mode::Race if let Some(modern) = modern => {
                let size = wgpu::Extent3d { width: width as u32, height: height as u32, depth_or_array_layers: 1 };
                if self.modern_race.as_ref().is_none_or(|picture| picture.size != size) {
                    self.modern_race = Some(Picture::of_numbers(&self.uniforms(), width, height, true));
                    self.is_layer_clear = true;
                }
                let (points, layer) = modern.compose(&window.points);
                let picture = self.modern_race.as_ref().unwrap();
                picture.write(&self.queue, &points);
                match &layer {
                    Some(layer) => picture.write_layer(&self.queue, layer),
                    None if !self.is_layer_clear => picture.write_layer(&self.queue, &vec![0; 2 * width * height]),
                    None => (),
                }
                self.is_layer_clear = layer.is_none();
            }
            Mode::Race => self.race.write(&self.queue, &window.points),
        }
        let [_, _, shown_width, shown_height] = self.place_of_picture(window);
        let is_smooth = window.mode == Mode::Menus;
        let factor = |shown: u32, size: usize| if is_smooth { 0.0 } else { (shown as f32 / size as f32).max(1.0) };
        shown.factor = [factor(shown_width, width), factor(shown_height, height)];
        self.queue.write_buffer(&self.shown, 0, &shown.bytes());
        let palette = window.colours.map(|[red, green, blue]| [red, green, blue].map(|part| (4 * part) as f32 / 255.0));
        let palette: Vec<u8> =
            palette.iter().flat_map(|&[red, green, blue]| [red, green, blue, 1.0]).flat_map(f32::to_ne_bytes).collect();
        self.queue.write_buffer(&self.palette, 0, &palette);
    }

    fn picture(&self, window: &Window) -> &Picture {
        match window.mode {
            Mode::Menus => &self.menus,
            Mode::Race => modern_picture(window).and(self.modern_race.as_ref()).unwrap_or(&self.race),
        }
    }

    fn draw(&self, commands: &mut wgpu::CommandEncoder, target: &wgpu::Texture, window: &Window) {
        self.draw_picture(commands, target, &self.game_pipeline, self.picture(window), self.place_of_picture(window));
    }

    fn draw_picture(
        &self,
        commands: &mut wgpu::CommandEncoder,
        target: &wgpu::Texture,
        pipeline: &wgpu::RenderPipeline,
        picture: &Picture,
        place: [u32; 4],
    ) {
        let view = &target.create_view(&Default::default());
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store };
        let mut pass = commands.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops })],
            ..Default::default()
        });
        let [x, y, width, height] = place.map(|number| number as f32);
        pass.set_viewport(x, y, width, height, 0.0, 1.0);
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &picture.bindings, &[]);
        pass.draw(0..3, 0..1);
    }

    /// Of the window, in its points.
    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    fn next_target(&mut self) -> Option<(wgpu::SurfaceTexture, bool)> {
        use wgpu::CurrentSurfaceTexture::*;
        match self.surface.get_current_texture() {
            Success(target) => Some((target, false)),
            Suboptimal(target) => Some((target, true)),
            Outdated | Lost => {
                self.surface.configure(&self.device, &self.config); // the next picture comes soon
                None
            }
            Timeout | Occluded | Validation => None,
        }
    }

    fn present(&mut self, commands: wgpu::CommandEncoder, target: wgpu::SurfaceTexture, is_outdated: bool) {
        self.queue.submit([commands.finish()]);
        self.queue.present(target);
        if is_outdated {
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Red, green, blue and 255 for each point of the whole window, as large as `size` says.
    pub fn show_points(&mut self, points: &[u8], width: u32, height: u32) {
        let Some((target, is_outdated)) = self.next_target() else { return };
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        if self.setup.as_ref().is_none_or(|picture| picture.size != size) {
            self.setup = Some(Picture::of_colours(&self.device, &self.pipeline, &self.scale, width as usize, height as usize));
        }
        let picture = self.setup.as_ref().unwrap();
        let lines = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * width), rows_per_image: None };
        self.queue.write_texture(picture.texture.as_image_copy(), points, lines, size);
        let scale = [width as f32, height as f32, 0.0, 0.0]; // one point of the picture on each of the window
        self.queue.write_buffer(&self.scale, 0, scale.map(f32::to_ne_bytes).as_flattened());
        let mut commands = self.device.create_command_encoder(&Default::default());
        self.draw_picture(&mut commands, &target.texture, &self.pipeline, picture, [0, 0, width, height]);
        self.present(commands, target, is_outdated);
    }

    /// A race has clean points. The menus are smooth, which only matters in a window of another size than theirs.
    pub fn show(&mut self, window: &Window, is_wide: bool) {
        let Some((target, is_outdated)) = self.next_target() else { return };
        self.upload(window, is_wide);
        let mut commands = self.device.create_command_encoder(&Default::default());
        self.draw(&mut commands, &target.texture, window);
        self.present(commands, target, is_outdated);
    }

    /// What was shown last, as red, green and blue, and how wide it is.
    pub fn screenshot(&self, window: &Window) -> Option<(Vec<[u8; 3]>, usize)> {
        let wgpu::SurfaceConfiguration { width, height, format, .. } = self.config;
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let line_size = (4 * width).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (line_size * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut commands = self.device.create_command_encoder(&Default::default());
        self.draw(&mut commands, &texture, window);
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(line_size), rows_per_image: None };
        commands.copy_texture_to_buffer(texture.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buffer, layout }, size);
        self.queue.submit([commands.finish()]);
        buffer.map_async(wgpu::MapMode::Read, .., |_| ());
        self.device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
        let bytes = buffer.get_mapped_range(..).ok()?;
        let is_blue_first = matches!(format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        let order = if is_blue_first { [2, 1, 0] } else { [0, 1, 2] };
        let lines = bytes.chunks_exact(line_size as usize).map(|line| &line[..4 * width as usize]);
        let points = lines.flat_map(|line| line.chunks_exact(4)).map(|point| order.map(|part| point[part])).collect();
        Some((points, width as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_keeps_its_shape() {
        assert_eq!(place_of_picture(640, 480, 320), [0, 0, 640, 480]);
        assert_eq!(place_of_picture(1920, 1080, 320), [240, 0, 1440, 1080]);
        assert_eq!(place_of_picture(600, 800, 320), [0, 175, 600, 450]);
        assert_eq!(place_of_picture(1920, 1080, 426), [1, 0, 1917, 1080]);
    }
}
