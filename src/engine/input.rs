
use std::collections::HashSet;

use winit::{
    event::{ElementState, MouseButton, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};

#[derive(Default)]
pub struct InputSystem {
    pressed_keys: HashSet<KeyCode>,
    pressed_mouse_buttons: HashSet<MouseButton>,

    mouse_position: Option<(f64, f64)>,
    last_mouse_position: Option<(f64, f64)>,

    // Перемещение мыши за текущий кадр.
    mouse_delta: (f64, f64),
}

impl InputSystem {
    /// Обрабатывает события от окна.
    pub fn process_event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            self.pressed_keys.insert(key);
                        }

                        ElementState::Released => {
                            self.pressed_keys.remove(&key);
                        }
                    }
                }
            }

            WindowEvent::MouseInput {
                state,
                button,
                ..
            } => {
                match state {
                    ElementState::Pressed => {
                        self.pressed_mouse_buttons.insert(*button);
                    }

                    ElementState::Released => {
                        self.pressed_mouse_buttons.remove(button);
                    }
                }
            }

            WindowEvent::CursorMoved { position, .. } => {
                let current_position = (
                    position.x,
                    position.y,
                );

                // Вычисляем изменение позиции курсора.
                if let Some(last_position) = self.last_mouse_position {
                    self.mouse_delta.0 +=
                        current_position.0 - last_position.0;

                    self.mouse_delta.1 +=
                        current_position.1 - last_position.1;
                }

                self.mouse_position = Some(current_position);
                self.last_mouse_position = Some(current_position);
            }

            WindowEvent::CursorLeft { .. } => {
                self.last_mouse_position = None;
            }

            WindowEvent::Focused(false) => {
                self.pressed_keys.clear();
                self.pressed_mouse_buttons.clear();

                self.last_mouse_position = None;
                self.mouse_delta = (0.0, 0.0);
            }

            _ => {}
        }
    }

    /// Проверяет, удерживается ли клавиша.
    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.pressed_keys.contains(&key)
    }

    /// Проверяет, удерживается ли кнопка мыши.
    pub fn is_mouse_button_down(&self, button: MouseButton) -> bool {
        self.pressed_mouse_buttons.contains(&button)
    }

    /// Возвращает текущую позицию курсора.
    pub fn mouse_position(&self) -> Option<(f64, f64)> {
        self.mouse_position
    }

    /// Возвращает перемещение мыши за текущий кадр.
    pub fn mouse_delta(&self) -> (f64, f64) {
        self.mouse_delta
    }

    /// Сбрасывает перемещение мыши после обработки кадра.
    pub fn reset_mouse_delta(&mut self) {
        self.mouse_delta = (0.0, 0.0);
    }
}
