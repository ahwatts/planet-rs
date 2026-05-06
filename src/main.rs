use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};
use winit::event_loop::EventLoop;

use crate::application::Application;

mod application;
mod camera;
mod gfx;
mod models;
mod terrain;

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
