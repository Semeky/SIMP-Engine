
use crate::engine::{
    input::InputSystem,
    resources::{
        mesh_manager::MeshManager,
        texture_manager::TextureManager,
    },
    scene::Scene,
};

/// Интерфейс игрового приложения.
pub trait Application {
    /// Вызывается до создания GPU-ресурсов.
    fn on_initialize(
        &mut self,
        mesh_manager: &mut MeshManager,
        texture_manager: &mut TextureManager,
    ) {
        let _ = (mesh_manager, texture_manager);
    }

    /// Возвращает сцену игрового приложения.
    fn scene(&self) -> &Scene;

    /// Вызывается после запуска игры.
    fn on_start(&mut self) {}

    /// Обновление приложения с доступом к ресурсам.
    fn on_update_with_resources(
        &mut self,
        delta_time: f32,
        input: &InputSystem,
        mesh_manager: &MeshManager,
        texture_manager: &TextureManager,
    ) {
        let _ = (mesh_manager, texture_manager);

        self.on_update(delta_time, input);
    }

    /// Вызывается каждый игровой кадр.
    fn on_update(
        &mut self,
        delta_time: f32,
        input: &InputSystem,
    ) {
        let _ = (delta_time, input);
    }

    /// Вызывается перед завершением игры.
    fn on_shutdown(&mut self) {}
}
