#[allow(unused)]
use tracing_subscriber::{
    filter::{EnvFilter, LevelFilter},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};
use winit::event_loop::EventLoop;

use crate::{application::Application, noise::PerlinNoise};

mod application;
mod camera;
mod gfx;
mod models;
mod noise;
mod terrain;

fn main() {
    let p = PerlinNoise::new();

    for i in 0..5 {
        let x = (i as f32) * 0.2 + 500.1;
        let y = 4.3;
        // dbg!(p.noise2d(x, y));
    }
    // dbg!(p.noise2d(255.4, 8.2));
    // dbg!(p.noise2d(-3.25, 260.75));
    // #[cfg(target_arch = "wasm32")]
    // console_error_panic_hook::set_once();

    // cfg_select! {
    //     target_arch = "wasm32" => {
    //         use tracing_subscriber::fmt::format::Pretty;
    //         use tracing_web::{MakeWebConsoleWriter, performance_layer};

    //         let fmt_layer = tracing_subscriber::fmt::layer()
    //             .with_ansi(false) // Only partially supported across browsers
    //             .without_time()   // std::time is not available in browsers, see note below
    //             .with_writer(MakeWebConsoleWriter::new()); // write events to the console
    //         let perf_layer = performance_layer()
    //             .with_details_from_fields(Pretty::default());
    //         let filter = EnvFilter::new("debug,naga=warn");

    //         tracing_subscriber::registry()
    //             .with(fmt_layer)
    //             .with(perf_layer)
    //             .with(filter)
    //             .init();
    //     }
    //     _ => {
    //         tracing_subscriber::registry()
    //             .with(tracing_subscriber::fmt::layer())
    //             .with(EnvFilter::from_default_env())
    //             .init();
    //     }
    // }

    // let event_loop = EventLoop::with_user_event()
    //     .build()
    //     .expect("Failed to create event loop");

    // cfg_select! {
    //     target_arch = "wasm32" =>  {
    //         use winit::platform::web::EventLoopExtWebSys;
    //         let app = Application::new(&event_loop);
    //         event_loop.spawn_app(app);
    //     },
    //     _ => {
    //         let mut app = Application::new();
    //         event_loop.run_app(&mut app).expect("Event loop broken");
    //     }
    // }
}
