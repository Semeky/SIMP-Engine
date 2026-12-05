
use crate::engine::{
    input::InputSystem,
    scene::Scene,
};

/// Интерфейс игрового приложения.
pub trait Application {
    /// Возвращает сцену игрового приложения.
    fn scene(&self) -> &Scene;

    /// Вызывается после запуска игры.
    fn on_start(&mut self) {}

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
