use std::sync::Arc;

use cgmath::Vector3;
#[cfg(target_arch = "wasm32")]
use winit::event_loop::{EventLoop, EventLoopProxy};
use winit::{
    application::ApplicationHandler,
    event::{KeyEvent, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::Window,
};

use crate::{
    camera::Camera,
    gfx::{self, System},
};

pub struct Application {
    camera: Camera,
    gfx: Option<gfx::System>,

    #[cfg(target_arch = "wasm32")]
    proxy: Option<EventLoopProxy<Self>>,
}

impl Application {
    pub fn new(#[cfg(target_arch = "wasm32")] event_loop: &EventLoop<Self>) -> Self {
        Self {
            camera: Camera {
                eye: (0.0, 1.0, 2.0).into(),
                target: (0.0, 0.0, 0.0).into(),
                up: Vector3::unit_y(),
                aspect: 4.0 / 3.0,
                fovy: 45.0,
                znear: 0.1,
                zfar: 100.0,
            },
            gfx: None,

            #[cfg(target_arch = "wasm32")]
            proxy: Some(event_loop.create_proxy()),
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.camera.aspect = width as f32 / height as f32;
        if let Some(gfx) = &mut self.gfx {
            gfx.resize(width, height);
        }
    }

    pub fn handle_key(&self, event_loop: &ActiveEventLoop, code: KeyCode, is_pressed: bool) {
        match (code, is_pressed) {
            (KeyCode::Escape, true) => event_loop.exit(),
            _ => {}
        }
    }

    pub fn update(&mut self) {
        // todo
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        if let Some(gfx) = &mut self.gfx {
            gfx.render()?;
        }
        Ok(())
    }
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attributes = Window::default_attributes();

        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            const CANVAS_ID: &str = "canvas";

            let window = wgpu::web_sys::window().unwrap_throw();
            let document = window.document().unwrap_throw();
            let canvas = document.get_element_by_id(CANVAS_ID).unwrap_throw();
            let html_canvas_element = canvas.unchecked_into();
            window_attributes = window_attributes.with_canvas(Some(html_canvas_element));
        }

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        cfg_select! {
            target_arch = "wasm32" => {
                if let Some(proxy) = self.proxy.take() {
                    wasm_bindgen_futures::spawn_local(async move {
                        self.gfx = Some(System::new(window).expect("Unable to create canvas")).await;
                        proxy.send_event(()).expect("Unable to send event");
                    });
                }
            }
            _ => {
                self.gfx = Some(pollster::block_on(System::new(window)).unwrap());
            }
        }

    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        if self.gfx.is_none() {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => self.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                self.update();
                match self.render() {
                    Ok(_) => {}
                    Err(e) => {
                        tracing::error!("{e}");
                        event_loop.exit();
                    }
                };
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: key_state,
                        ..
                    },
                ..
            } => self.handle_key(event_loop, code, key_state.is_pressed()),
            _ => {}
        }
    }

    #[allow(unused_mut)]
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, mut _event: ()) {
        // This is where proxy.send_event() ends up
        #[cfg(target_arch = "wasm32")]
        {
            let window = self.gfx.window();
            window.request_redraw();
            self.resize(
                window.inner_size().width,
                window.inner_size().height,
            );
        }
    }
}
