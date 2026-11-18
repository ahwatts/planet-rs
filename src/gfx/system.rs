use std::{cmp::min, iter, sync::Arc};

use tracing::debug;
use wgpu::{
    Backends, Color, CommandEncoderDescriptor, CurrentSurfaceTexture, Device, DeviceDescriptor,
    ExperimentalFeatures, Features, Instance, InstanceDescriptor, Limits, LoadOp, Operations,
    PowerPreference, Queue, RenderPassColorAttachment, RenderPassDepthStencilAttachment,
    RenderPassDescriptor, RequestAdapterOptions, StoreOp, Surface, SurfaceColorSpace,
    SurfaceConfiguration, TextureUsages, TextureViewDescriptor,
};
use winit::window::Window;

use crate::{
    application::SceneState,
    gfx::{
        self, CameraUniform, TerrainRenderer, atmosphere_renderer::AtmosphereRenderer,
        curve_renderer::CurveRenderer, ocean_renderer::OceanRenderer,
    },
};

pub struct System {
    window: Arc<Window>,

    // wgpu handles
    surface: Surface<'static>,
    device: Device,
    queue: Queue,

    // Other wgpu structs
    surface_config: SurfaceConfiguration,
    surface_configured: bool,

    // Depth buffer
    depth_texture: Option<gfx::Texture>,

    // App-specific stuff holding wgpu handles
    terrain_renderer: TerrainRenderer,
    ocean_renderer: OceanRenderer,
    atmosphere_renderer: AtmosphereRenderer,
    curve_renderer: CurveRenderer,
    // control_point_renderer: CurveControlPointRenderer,

    // Other app-specifc stuff (Uniforms)
    camera_uniform: CameraUniform,
    show_curve: bool,

    max_tex_dimension: u32,
}

impl System {
    pub async fn new(window: Arc<Window>, scene: &SceneState) -> anyhow::Result<Self> {
        let instance = Instance::new(InstanceDescriptor {
            #[cfg(not(target_arch = "wasm32"))]
            backends: Backends::PRIMARY,
            #[cfg(target_arch = "wasm32")]
            backends: Backends::GL | Backends::BROWSER_WEBGPU,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        let surface = instance.create_surface(window.clone())?;

        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::default(),
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
                apply_limit_buckets: false,
            })
            .await?;

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: None,
                required_features: Features::empty(), /* Features::POLYGON_MODE_LINE | Features::PRIMITIVE_INDEX */
                #[cfg(not(target_arch = "wasm32"))]
                required_limits: Limits::defaults(),
                #[cfg(target_arch = "wasm32")]
                required_limits: Limits::downlevel_webgl2_defaults(),
                experimental_features: ExperimentalFeatures::disabled(),
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
            })
            .await?;

        let max_tex_dimension = device.limits().max_texture_dimension_2d;
        let size = window.inner_size();
        let surface_caps = surface.get_capabilities(&adapter);
        debug!("formats = {:#?}", &surface_caps.formats);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);
        debug!("surfoace_format = {:?}", &surface_format);
        let surface_config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: min(size.width, max_tex_dimension),
            height: min(size.height, max_tex_dimension),
            present_mode: surface_caps.present_modes[0],
            desired_maximum_frame_latency: 2,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: Vec::new(),
            color_space: SurfaceColorSpace::Auto,
        };

        let depth_texture = if size.height == 0 || size.width == 0 {
            None
        } else {
            Some(gfx::Texture::create_depth_texture(&device, &surface_config))
        };

        let camera_uniform = CameraUniform::new(&device, scene.camera());
        let terrain_renderer =
            TerrainRenderer::new(&device, &surface_config, scene.terrain(), &camera_uniform);
        let ocean_renderer =
            OceanRenderer::new(&device, &surface_config, scene.ocean(), &camera_uniform);
        let atmosphere_renderer =
            AtmosphereRenderer::new(&device, &surface_config, 2.25, &camera_uniform);
        let curve_renderer = CurveRenderer::new(
            &device,
            &surface_config,
            scene.curve(),
            scene.curve_bounds(),
        );
        // let control_point_renderer = CurveControlPointRenderer::new(
        //     &device,
        //     &surface_config,
        //     scene.curve(),
        //     scene.curve_bounds(),
        // );

        Ok(Self {
            window,
            surface,
            device,
            queue,

            surface_config,
            surface_configured: false,

            depth_texture,

            camera_uniform,
            terrain_renderer,
            ocean_renderer,
            atmosphere_renderer,
            curve_renderer,
            // control_point_renderer,
            show_curve: false,

            max_tex_dimension,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.surface_config.width = min(width, self.max_tex_dimension);
            self.surface_config.height = min(height, self.max_tex_dimension);
            self.surface.configure(&self.device, &self.surface_config);
            self.depth_texture = Some(gfx::Texture::create_depth_texture(
                &self.device,
                &self.surface_config,
            ));
            self.surface_configured = true;
        }
    }

    pub fn update(&mut self, scene: &SceneState) {
        self.camera_uniform.update(scene.camera(), &self.queue);
        self.terrain_renderer.update(scene, &self.queue);
        self.ocean_renderer.update(scene, &self.queue);
        self.atmosphere_renderer.update(scene, &self.queue);
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        self.window.request_redraw();

        if !self.surface_configured {
            return Ok(());
        }

        let output = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            CurrentSurfaceTexture::Suboptimal(surface_texture) => {
                self.surface.configure(&self.device, &self.surface_config);
                surface_texture
            }
            CurrentSurfaceTexture::Timeout
            | CurrentSurfaceTexture::Occluded
            | CurrentSurfaceTexture::Validation => {
                return Ok(());
            }
            CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.surface_config);
                return Ok(());
            }
            CurrentSurfaceTexture::Lost => {
                anyhow::bail!("Lost device");
            }
        };

        let view = output
            .texture
            .create_view(&TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("Render encoder"),
            });

        {
            let mut planet_render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Render pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: self.depth_texture.as_ref().map(|t| {
                    RenderPassDepthStencilAttachment {
                        view: &t.view,
                        depth_ops: Some(Operations {
                            load: LoadOp::Clear(1.0),
                            store: StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            self.terrain_renderer.render(&mut planet_render_pass);
            self.ocean_renderer.render(&mut planet_render_pass);
            self.atmosphere_renderer.render(&mut planet_render_pass);
        }

        if self.show_curve {
            let mut curve_render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Curve render pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.curve_renderer.render(&mut curve_render_pass);
            // self.control_point_renderer.render(&mut curve_render_pass);
        }

        self.queue.submit(iter::once(encoder.finish()));
        self.queue.present(output);

        Ok(())
    }

    pub fn window(&self) -> Arc<Window> {
        self.window.clone()
    }

    pub fn toggle_curve_display(&mut self) {
        self.show_curve = !self.show_curve;
    }
}
