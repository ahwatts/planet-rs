use std::{iter, sync::Arc};

use wgpu::{
    Backends, Color, CommandEncoderDescriptor, CurrentSurfaceTexture, Device, DeviceDescriptor,
    ExperimentalFeatures, Features, Instance, InstanceDescriptor, Limits, LoadOp, Operations,
    PowerPreference, Queue, RenderPassColorAttachment, RenderPassDepthStencilAttachment,
    RenderPassDescriptor, RequestAdapterOptions, Surface, SurfaceConfiguration, TextureUsages,
    TextureViewDescriptor,
};
use winit::window::Window;

use crate::{
    application::SceneState,
    gfx::{self, CameraUniform, TerrainRenderer},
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

    // Other app-specifc stuff (Uniforms)
    #[allow(unused)]
    camera_uniform: CameraUniform,
}

impl System {
    pub async fn new(window: Arc<Window>, scene: &SceneState) -> anyhow::Result<Self> {
        let instance = Instance::new(InstanceDescriptor {
            #[cfg(not(target_arch = "wasm32"))]
            backends: Backends::PRIMARY,
            #[cfg(target_arch = "wasm32")]
            backends: Backends::GL,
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
            })
            .await?;

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: None,
                required_features: Features::empty(),
                #[cfg(not(target_arch = "wasm32"))]
                required_limits: Limits::defaults(),
                #[cfg(target_arch = "wasm32")]
                required_limits: Limits::downlevel_webgl2_defaults(),
                experimental_features: ExperimentalFeatures::disabled(),
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
            })
            .await?;

        let size = window.inner_size();
        let surface_caps = surface.get_capabilities(&adapter);
        let suface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);
        let surface_config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: suface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            desired_maximum_frame_latency: 2,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: Vec::new(),
        };

        let depth_texture = if size.height == 0 || size.width == 0 {
            None
        } else {
            Some(gfx::Texture::create_depth_texture(&device, &surface_config))
        };

        let camera_uniform = CameraUniform::new(&device, scene.camera());
        let terrain_renderer =
            TerrainRenderer::new(&device, &surface_config, scene.terrain(), &camera_uniform);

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
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.surface_config.width = width;
            self.surface_config.height = height;
            self.surface.configure(&self.device, &self.surface_config);
            self.depth_texture = Some(gfx::Texture::create_depth_texture(&self.device, &self.surface_config));
            self.surface_configured = true;
        }
    }

    pub fn update(&mut self, scene: &SceneState) {
        self.camera_uniform.update(scene.camera(), &self.queue);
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
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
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
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: self.depth_texture.as_ref().map(|t| {
                    RenderPassDepthStencilAttachment {
                        view: &t.view,
                        depth_ops: Some(Operations {
                            load: LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            self.terrain_renderer.render(&mut render_pass);
        }

        self.queue.submit(iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    // pub fn device(&self) -> &Device {
    //     &self.device
    // }

    // pub fn queue(&self) -> &Queue {
    //     &self.queue
    // }

    // pub fn surface(&self) -> &Surface<'static> {
    //     &self.surface
    // }

    // pub fn surface_config(&self) -> &SurfaceConfiguration {
    //     &self.surface_config
    // }

    // pub fn surface_configured(&self) -> bool {
    //     self.surface_configured
    // }

    #[allow(unused)]
    pub fn window(&self) -> Arc<Window> {
        self.window.clone()
    }
}
