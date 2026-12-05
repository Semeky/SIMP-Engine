
use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

use crate::engine::{
    application::Application,
    core::Engine,
    input::InputSystem,
    renderer::gpu::GpuRenderer,
    scene::Scene,
};

// Запасное приложение по умолчанию.
struct DefaultApplication {
    scene: Scene,
}

impl DefaultApplication {
    fn new() -> Self {
        Self {
            scene: Scene::demo_scene(),
        }
    }
}

impl Application for DefaultApplication {
    fn scene(&self) -> &Scene {
        &self.scene
    }
}

// Управление окном, движком и игровой сценой.
struct EngineApp {
    window: Option<Arc<Window>>,
    renderer: Option<GpuRenderer>,

    engine: Engine,
    input: InputSystem,
    application: Box<dyn Application>,
}

impl EngineApp {
    fn new(application: Box<dyn Application>) -> Self {
        Self {
            window: None,
            renderer: None,
            engine: Engine::new(),
            input: InputSystem::default(),
            application,
        }
    }
}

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

        // Получаем сцену непосредственно из игрового приложения.
        let scene = self.application.scene();

        // Передаём игровую сцену GPU-рендереру.
        let renderer = pollster::block_on(
            GpuRenderer::new(window.clone(), scene),
        );

        self.window = Some(window);
        self.renderer = Some(renderer);

        // Инициализируем движок.
        self.engine.initialize();

        // Загружаем текстуру через TextureManager.
        match self.engine.texture_manager.load(
            "assets/textures/checkerboard.png",
        ) {
            Ok(texture) => {
                println!(
                    "TextureManager: loaded {}x{} texture",
                    texture.width(),
                    texture.height()
                );

                println!(
                    "TextureManager: {} texture(s) cached",
                    self.engine.texture_manager.count()
                );
            }

            Err(error) => {
                eprintln!("TextureManager error: {}", error);
            }
        }

        // Запускаем игровое приложение.
        self.application.on_start();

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
        let Some(window) = self.window.as_ref().cloned() else {
            return;
        };

        if window.id() != window_id {
            return;
        }

        self.input.process_event(&event);

        match event {
            WindowEvent::CloseRequested => {
                self.application.on_shutdown();
                self.engine.shutdown();
                event_loop.exit();
            }

            WindowEvent::Resized(new_size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(new_size);
                }

                window.request_redraw();
            }

            WindowEvent::RedrawRequested => {
                if self.engine.is_running {
                    let delta_time = self.engine.update();

                    self.application.on_update(
                        delta_time,
                        &self.input,
                    );

                    // Обновляем данные сцены на GPU перед рендерингом.
                    let scene = self.application.scene();

                    if let Some(renderer) = &mut self.renderer {
                        renderer.sync_scene(scene);
                        renderer.render(&window);
                    }
                }
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if self.engine.is_running {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }
}

pub fn run_with_application<A: Application + 'static>(
    application: A,
) {
    let event_loop = EventLoop::new()
        .expect("Failed to create event loop");

    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = EngineApp::new(Box::new(application));

    event_loop
        .run_app(&mut app)
        .expect("Failed to run SIMP Engine");
}

// Запуск приложения по умолчанию.
pub fn run() {
    run_with_application(DefaultApplication::new());
}
