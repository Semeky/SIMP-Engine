use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

use crate::engine::renderer::gpu::GpuRenderer;

// ------------------------------------------------------------
// ENGINE APP
// ------------------------------------------------------------

struct EngineApp {
    window: Option<Arc<Window>>,
    renderer: Option<GpuRenderer>,
}

impl EngineApp {
    fn new() -> Self {
        Self {
            window: None,
            renderer: None,
        }
    }
}

// ------------------------------------------------------------
// APPLICATION HANDLER
// ------------------------------------------------------------

impl ApplicationHandler for EngineApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window_attributes = Window::default_attributes()
            .with_title("SIMP Engine")
            .with_inner_size(PhysicalSize::new(1280, 720))
            .with_min_inner_size(PhysicalSize::new(800, 600));

        let window = Arc::new(
            event_loop
                .create_window(window_attributes)
                .expect("Failed to create window"),
        );

        let renderer = pollster::block_on(
            GpuRenderer::new(window.clone()),
        );

        self.window = Some(window);
        self.renderer = Some(renderer);

        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = &self.window else {
            return;
        };

        if window.id() != window_id {
            return;
        }

        // Передаём событие интерфейсу egui.
        if let Some(renderer) = &mut self.renderer {
            renderer.handle_window_event(window, &event);
        }

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::Resized(new_size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(new_size);
                }

                window.request_redraw();
            }

            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.render(window);
                }
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

// ------------------------------------------------------------
// RUN ENGINE
// ------------------------------------------------------------

pub fn run() {
    let event_loop = EventLoop::new()
        .expect("Failed to create event loop");

    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = EngineApp::new();

    event_loop
        .run_app(&mut app)
        .expect("Failed to run SIMP Engine");
}