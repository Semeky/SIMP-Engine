
use std::time::Instant;

use crate::engine::resources::{
    mesh_manager::MeshManager,
    texture_manager::TextureManager,
};

pub struct Engine {
    pub name: String,
    pub version: String,
    pub is_running: bool,

    /// Менеджер ресурсов текстур.
    pub texture_manager: TextureManager,

    /// Менеджер ресурсов мешей.
    pub mesh_manager: MeshManager,

    last_frame: Instant,
    delta_time: f32,
    elapsed_time: f64,
    frame_count: u64,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            name: String::from("SIMP Engine"),
            version: String::from("0.1.0"),
            is_running: false,

            texture_manager: TextureManager::new(),
            mesh_manager: MeshManager::new(),

            last_frame: Instant::now(),
            delta_time: 0.0,
            elapsed_time: 0.0,
            frame_count: 0,
        }
    }

    pub fn initialize(&mut self) {
        println!("Initializing {}...", self.name);
        println!("Engine version: {}", self.version);

        self.last_frame = Instant::now();
        self.delta_time = 0.0;
        self.elapsed_time = 0.0;
        self.frame_count = 0;

        self.is_running = true;

        println!("Engine initialized successfully!");
    }

    // Вызывается один раз за игровой кадр.
    // Возвращает время, прошедшее с предыдущего кадра, в секундах.
    pub fn update(&mut self) -> f32 {
        if !self.is_running {
            return 0.0;
        }

        let now = Instant::now();

        self.delta_time = now
            .duration_since(self.last_frame)
            .as_secs_f32();

        self.last_frame = now;
        self.elapsed_time += self.delta_time as f64;
        self.frame_count += 1;

        self.delta_time
    }

    pub fn delta_time(&self) -> f32 {
        self.delta_time
    }

    pub fn elapsed_time(&self) -> f64 {
        self.elapsed_time
    }

    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    pub fn shutdown(&mut self) {
        if !self.is_running {
            return;
        }

        println!("Shutting down {}...", self.name);

        self.is_running = false;

        println!("Engine stopped.");
    }
}
