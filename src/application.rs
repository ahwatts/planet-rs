use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

use cgmath::{Deg, InnerSpace, Quaternion, Rotation3, Vector3};
use tracing::{debug, error};
#[cfg(target_arch = "wasm32")]
use web_time::Instant;
#[cfg(target_arch = "wasm32")]
use winit::event_loop::{EventLoop, EventLoopProxy};
use winit::{
    application::ApplicationHandler,
    event::{KeyEvent, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::Window,
};
#[cfg(not(target_arch = "wasm32"))]
use winit::{
    dpi::{LogicalSize, Size},
    event::ElementState,
};

use crate::{
    camera::Camera,
    curves::CubicSpline,
    gfx::{CurveDisplayParams, System},
    noise::{CurvedNoise, PerlinNoise, Turbulence},
    ocean::Ocean,
    terrain::Terrain,
    transform::Transform,
};

pub struct SceneState {
    camera: Camera,
    terrain: Terrain,
    ocean: Ocean,
    planet_xform: Transform,
    curve: CubicSpline<f32>,
    curve_bounds: CurveDisplayParams,
    last_frame: Instant,
    rotating: bool,
}

impl SceneState {
    pub fn new(width: u32, height: u32) -> Self {
        let curve = CubicSpline::new()
            .add_control_point(-1.0, -1.0)
            .add_control_point(-0.5, -0.5)
            .add_control_point(0.0, -0.1)
            .add_control_point(0.6, 0.6)
            .add_control_point(0.9, 0.9)
            .add_control_point(1.0, 0.9);

        let noise = PerlinNoise::<_, 256>::new();
        let noise = Turbulence::new(noise, 4);
        let noise = CurvedNoise::new(noise, curve.clone());

        Self {
            camera: Camera {
                eye: (0.0, 0.0, 7.0).into(),
                target: (0.0, 0.0, 0.0).into(),
                up: Vector3::unit_y(),
                aspect: width as f32 / height as f32,
                fovy: 45.0,
                znear: 0.1,
                zfar: 100.0,
            },
            terrain: Terrain::new(2.0, 6, &noise),
            ocean: Ocean::new(1.97, 5),
            planet_xform: Transform::new(),
            last_frame: Instant::now(),
            rotating: true,
            curve,
            curve_bounds: CurveDisplayParams {
                min_x: -1.0,
                max_x: 1.0,
                min_y: -1.0,
                max_y: 1.0,
                num_points: 1000,
                thickness: 0.01,
            },
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.camera.aspect = width as f32 / height as f32;
    }

    pub fn update(&mut self) {
        let now = Instant::now();
        let elapsed = (now - self.last_frame).as_secs_f32();
        self.last_frame = now;

        if self.rotating {
            let drot = Quaternion::from_axis_angle(Vector3::unit_y(), Deg(elapsed * 30.0));
            self.planet_xform.orientation = (drot * self.planet_xform.orientation).normalize();
        }
    }

    pub fn toggle_rotation(&mut self) {
        self.rotating = !self.rotating;
    }

    pub fn move_camera_azimuth(&mut self, dir: i8) {
        self.camera.rotate(Deg(dir as f32), Deg(0.0));
    }

    pub fn move_camera_latitude(&mut self, dir: i8) {
        self.camera.rotate(Deg(0.0), Deg(dir as f32));
    }

    pub fn reset_camera(&mut self) {
        self.camera.eye = (0.0, 0.0, 7.0).into();
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    pub fn terrain(&self) -> &Terrain {
        &self.terrain
    }

    pub fn ocean(&self) -> &Ocean {
        &self.ocean
    }

    pub fn planet_xform(&self) -> &Transform {
        &self.planet_xform
    }

    pub fn curve(&self) -> &CubicSpline<f32> {
        &self.curve
    }

    pub fn curve_bounds(&self) -> &CurveDisplayParams {
        &self.curve_bounds
    }
}

pub struct ApplicationState {
    scene: SceneState,
    gfx: System,
}

impl ApplicationState {
    pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
        let size = window.inner_size();
        let scene = SceneState::new(size.width, size.height);
        let gfx = System::new(window, &scene).await?;
        Ok(Self { scene, gfx })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        debug!("resizing to {}x{}", width, height);
        self.scene.resize(width, height);
        self.gfx.resize(width, height);
    }

    pub fn handle_event(&mut self, event: WindowEvent) {
        #[allow(clippy::single_match)]
        match event {
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        ..
                    },
                ..
            } => self.handle_key(code, state.is_pressed()),
            _ => {}
        }
    }

    pub fn handle_key(&mut self, code: KeyCode, is_pressed: bool) {
        match (code, is_pressed) {
            (KeyCode::Space, true) => self.scene.toggle_rotation(),
            (KeyCode::ArrowLeft, true) => self.scene.move_camera_azimuth(-1),
            (KeyCode::ArrowRight, true) => self.scene.move_camera_azimuth(1),
            (KeyCode::ArrowDown, true) => self.scene.move_camera_latitude(1),
            (KeyCode::ArrowUp, true) => self.scene.move_camera_latitude(-1),
            (KeyCode::Home, true) => self.scene.reset_camera(),
            (KeyCode::KeyH, true) => self.scene.reset_camera(),
            (KeyCode::KeyC, true) => self.gfx.toggle_curve_display(),
            _ => {
                debug!("Key pressed: {:?} is_pressed: {}", code, is_pressed);
            }
        }
    }

    pub fn update(&mut self) {
        self.scene.update();
        self.gfx.update(&self.scene);
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        self.gfx.render()?;
        Ok(())
    }
}

pub struct Application {
    state: Option<ApplicationState>,

    #[cfg(target_arch = "wasm32")]
    proxy: Option<EventLoopProxy<ApplicationState>>,
}

impl Application {
    #[allow(clippy::new_without_default)]
    pub fn new(#[cfg(target_arch = "wasm32")] event_loop: &EventLoop<ApplicationState>) -> Self {
        Self {
            state: None,

            #[cfg(target_arch = "wasm32")]
            proxy: Some(event_loop.create_proxy()),
        }
    }
}

impl ApplicationHandler<ApplicationState> for Application {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attributes = Window::default_attributes();

        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::{JsCast, UnwrapThrowExt};
            use winit::platform::web::WindowAttributesExtWebSys;

            const CANVAS_ID: &str = "canvas";

            let window = wgpu::web_sys::window().unwrap_throw();
            let document = window.document().unwrap_throw();
            let canvas = document.get_element_by_id(CANVAS_ID).unwrap_throw();
            let html_canvas_element = canvas.unchecked_into();
            window_attributes = window_attributes.with_canvas(Some(html_canvas_element));
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            window_attributes = window_attributes.with_inner_size(Size::Logical(LogicalSize {
                width: 1024.0,
                height: 768.0,
            }));
        }

        debug!("window_attributes = {:#?}", &window_attributes);
        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        #[cfg(target_arch = "wasm32")]
        {
            if let Some(proxy) = self.proxy.take() {
                wasm_bindgen_futures::spawn_local(async move {
                    assert!(
                        proxy
                            .send_event(
                                ApplicationState::new(window)
                                    .await
                                    .expect("Unable to create canvas")
                            )
                            .is_ok()
                    );
                });
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            self.state = Some(pollster::block_on(ApplicationState::new(window)).unwrap());
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let state = match &mut self.state {
            Some(x) => x,
            None => return,
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                state.resize(size.width, size.height);
            }
            WindowEvent::RedrawRequested => {
                state.update();
                match state.render() {
                    Ok(_) => {}
                    Err(e) => {
                        error!("{e}");
                        event_loop.exit();
                    }
                };
            }
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(KeyCode::Escape),
                        state: ElementState::Pressed,
                        ..
                    },
                ..
            } => event_loop.exit(),
            _ => state.handle_event(event),
        }
    }

    #[allow(unused_mut)]
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, mut event: ApplicationState) {
        // This is where proxy.send_event() ends up
        #[cfg(target_arch = "wasm32")]
        {
            let window = event.gfx.window();
            window.request_redraw();
            event.resize(window.inner_size().width, window.inner_size().height);
        }
        self.state = Some(event);
    }
}
