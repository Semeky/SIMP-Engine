use std::collections::HashSet;

use winit::{
    dpi::PhysicalPosition,
    event::{ElementState, MouseButton, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};

#[derive(Default)]
pub struct InputSystem {
    pressed_keys: HashSet<KeyCode>,
    pressed_mouse_buttons: HashSet<MouseButton>,
    mouse_position: Option<(f64, f64)>,
}

impl InputSystem {
    // Обрабатываем события от окна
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
                self.mouse_position = Some((
                    position.x,
                    position.y,
                ));
            }

            _ => {}
        }
    }

    // Проверяем, удерживается ли клавиша
    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.pressed_keys.contains(&key)
    }

    // Проверяем, удерживается ли кнопка мыши
    pub fn is_mouse_button_down(&self, button: MouseButton) -> bool {
        self.pressed_mouse_buttons.contains(&button)
    }

    // Получаем позицию курсора
    pub fn mouse_position(&self) -> Option<(f64, f64)> {
        self.mouse_position
    }
}