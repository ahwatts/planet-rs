use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};
use winit::event_loop::EventLoop;

use crate::application::Application;

mod application;
mod camera;
mod gfx;
mod models;
mod terrain;

// pub struct State {
//     camera_bind_group: BindGroup,
//     #[allow(unused)]
//     camera_buffer: Buffer,
//     #[allow(unused)]
//     camera_uniform: CameraUniform,
//     #[allow(unused)]
//     camera: Camera,
//     diffuse_bind_group: BindGroup,
//     #[allow(unused)]
//     diffuse_texture: Texture,
//     index_buffer: Buffer,
//     num_indices: u32,
//     render_pipeline: RenderPipeline,
//     system: gfx::System,
//     vertex_buffer: Buffer,
// }

// impl State {
//     pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
//         let system = gfx::System::new(window).await?;
//         let device = system.device();
//         let queue = system.queue();

//         let diffuse_bytes = include_bytes!("happy-tree.png");
//         let diffuse_texture = Texture::from_bytes(device, queue, diffuse_bytes, "Diffuse texture")?;

//         let texture_bind_group_layout =
//             device.create_bind_group_layout(&BindGroupLayoutDescriptor {
//                 label: Some("Texture bind group layout"),
//                 entries: &[
//                     BindGroupLayoutEntry {
//                         binding: 0,
//                         visibility: ShaderStages::FRAGMENT,
//                         ty: BindingType::Texture {
//                             sample_type: TextureSampleType::Float { filterable: true },
//                             view_dimension: TextureViewDimension::D2,
//                             multisampled: false,
//                         },
//                         count: None,
//                     },
//                     BindGroupLayoutEntry {
//                         binding: 1,
//                         visibility: ShaderStages::FRAGMENT,
//                         ty: BindingType::Sampler(SamplerBindingType::Filtering),
//                         count: None,
//                     },
//                 ],
//             });
//         let diffuse_bind_group = device.create_bind_group(&BindGroupDescriptor {
//             label: Some("Diffuse texture bind group"),
//             layout: &texture_bind_group_layout,
//             entries: &[
//                 BindGroupEntry {
//                     binding: 0,
//                     resource: BindingResource::TextureView(&diffuse_texture.view),
//                 },
//                 BindGroupEntry {
//                     binding: 1,
//                     resource: BindingResource::Sampler(&diffuse_texture.sampler),
//                 },
//             ],
//         });

//         // let camera = Camera {
//         //     eye: (0.0, 1.0, 2.0).into(),
//         //     target: (0.0, 0.0, 0.0).into(),
//         //     up: Vector3::unit_y(),
//         //     aspect: system.surface_config().width as f32 / system.surface_config().height as f32,
//         //     fovy: 45.0,
//         //     znear: 0.1,
//         //     zfar: 100.0,
//         // };

//         let mut camera_uniform = CameraUniform::new();
//         camera_uniform.update_view_proj(&camera);

//         let camera_buffer = device.create_buffer_init(&BufferInitDescriptor {
//             label: Some("Camera uniform buffer"),
//             contents: bytemuck::cast_slice(&[camera_uniform]),
//             usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
//         });

//         let camera_bind_group_layout =
//             device.create_bind_group_layout(&BindGroupLayoutDescriptor {
//                 label: Some("Camera bind group layout"),
//                 entries: &[BindGroupLayoutEntry {
//                     binding: 0,
//                     visibility: ShaderStages::VERTEX,
//                     ty: BindingType::Buffer {
//                         ty: wgpu::BufferBindingType::Uniform,
//                         has_dynamic_offset: false,
//                         min_binding_size: None,
//                     },
//                     count: None,
//                 }],
//             });

//         let camera_bind_group = device.create_bind_group(&BindGroupDescriptor {
//             label: Some("Camera bind group"),
//             layout: &camera_bind_group_layout,
//             entries: &[BindGroupEntry {
//                 binding: 0,
//                 resource: camera_buffer.as_entire_binding(),
//             }],
//         });

//         let shader = device.create_shader_module(ShaderModuleDescriptor {
//             label: Some("shader"),
//             source: ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
//         });

//         let num_indices = INDICES.len() as u32;
//         let vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
//             label: Some("Vertex buffer"),
//             contents: bytemuck::cast_slice(VERTICES),
//             usage: BufferUsages::VERTEX,
//         });
//         let index_buffer = device.create_buffer_init(&BufferInitDescriptor {
//             label: Some("Index buffer"),
//             contents: bytemuck::cast_slice(INDICES),
//             usage: BufferUsages::INDEX,
//         });

//         let render_pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
//             label: Some("Render pipeline layout"),
//             bind_group_layouts: &[
//                 Some(&texture_bind_group_layout),
//                 Some(&camera_bind_group_layout),
//             ],
//             immediate_size: 0,
//         });

//         let render_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
//             label: Some("Render pipeline"),
//             layout: Some(&render_pipeline_layout),
//             vertex: VertexState {
//                 module: &shader,
//                 entry_point: Some("vs_main"),
//                 compilation_options: PipelineCompilationOptions::default(),
//                 buffers: &[Vertex::desc()],
//             },
//             primitive: PrimitiveState {
//                 topology: PrimitiveTopology::TriangleList,
//                 strip_index_format: None,
//                 front_face: FrontFace::Ccw,
//                 cull_mode: Some(Face::Back),
//                 unclipped_depth: false,
//                 polygon_mode: PolygonMode::Fill,
//                 conservative: false,
//             },
//             depth_stencil: None,
//             multisample: MultisampleState {
//                 count: 1,
//                 mask: !0,
//                 alpha_to_coverage_enabled: false,
//             },
//             fragment: Some(FragmentState {
//                 module: &shader,
//                 entry_point: Some("fs_main"),
//                 compilation_options: PipelineCompilationOptions::default(),
//                 targets: &[Some(ColorTargetState {
//                     format: system.surface_config().format,
//                     blend: Some(BlendState::REPLACE),
//                     write_mask: ColorWrites::ALL,
//                 })],
//             }),
//             multiview_mask: None,
//             cache: None,
//         });

//         Ok(Self {
//             camera_bind_group,
//             camera_buffer,
//             camera_uniform,
//             camera,
//             diffuse_bind_group,
//             diffuse_texture,
//             index_buffer,
//             num_indices,
//             render_pipeline,
//             system,
//             vertex_buffer,
//         })
//     }
// }

fn main() {
    cfg_select! {
        target_arch = "wasm32" => {
            use tracing_subscriber::fmt::format::Pretty;
            use tracing_web::{MakeWebConsoleWriter, performance_layer};

            let fmt_layer = tracing_subscriber::fmt::layer()
                .with_ansi(false) // Only partially supported across browsers
                .without_time()   // std::time is not available in browsers, see note below
                .with_writer(MakeWebConsoleWriter::new()); // write events to the console
            let perf_layer = performance_layer()
                .with_details_from_fields(Pretty::default());

            tracing_subscriber::registry()
                .with(fmt_layer)
                .with(perf_layer)
                .init();
        }
        _ => {
            tracing_subscriber::registry()
                .with(tracing_subscriber::fmt::layer())
                .with(EnvFilter::from_default_env())
                .init();
        }
    }

    let event_loop = EventLoop::with_user_event()
        .build()
        .expect("Failed to create event loop");

    cfg_select! {
        target_arch = "wasm32" =>  {
            use winit::platform::web::EventLoopExtWebSys;
            let mut app = Application::new(&event_loop);
            event_loop.spawn_app(app);
        },
        _ => {
            let mut app = Application::new();
            event_loop.run_app(&mut app).expect("Event loop broken");
        }
    }
}
