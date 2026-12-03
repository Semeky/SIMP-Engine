
pub struct Editor {
    selected_object: Option<usize>,
    is_playing: bool,
    is_paused: bool,
    show_console: bool,
    console_messages: Vec<String>,
    viewport_texture_id: Option<egui::TextureId>,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            selected_object: None,
            is_playing: false,
            is_paused: false,
            show_console: true,
            console_messages: vec![
                "SIMP Engine Editor initialized".to_string(),
                "Ready".to_string(),
                "3D Viewport initialized".to_string(),
            ],
            viewport_texture_id: None,
        }
    }

    pub fn set_viewport_texture(&mut self, texture_id: egui::TextureId) {
        self.viewport_texture_id = Some(texture_id);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, object_names: &[String]) {
        // MAIN MENU
        egui::Panel::top("main_menu").show_inside(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New Scene").clicked() {
                        self.console_messages.push("New Scene selected".to_string());
                        ui.close();
                    }

                    if ui.button("Save Scene").clicked() {
                        self.console_messages.push("Save Scene selected".to_string());
                        ui.close();
                    }

                    ui.separator();

                    if ui.button("Exit").clicked() {
                        self.console_messages.push("Exit selected".to_string());
                        ui.close();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    ui.label("Undo");
                    ui.label("Redo");
                });

                ui.menu_button("Object", |ui| {
                    ui.label("Create Object");
                    ui.label("Create Cube");
                });

                ui.menu_button("Window", |ui| {
                    ui.label("Hierarchy");
                    ui.label("Inspector");
                    ui.label("Project");
                    ui.label("Console");
                });

                ui.menu_button("Help", |ui| {
                    ui.label("SIMP Engine");
                    ui.label("Version 0.1.0");
                });
            });
        });

        // TOOLBAR
        egui::Panel::top("toolbar").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("▶ Play").clicked() {
                    self.is_playing = true;
                    self.is_paused = false;
                    self.console_messages.push("Play mode started".to_string());
                }

                if ui.button("Ⅱ Pause").clicked() && self.is_playing {
                    self.is_paused = !self.is_paused;
                    self.console_messages.push(
                        if self.is_paused {
                            "Game paused".to_string()
                        } else {
                            "Game resumed".to_string()
                        },
                    );
                }

                if ui.button("■ Stop").clicked() {
                    self.is_playing = false;
                    self.is_paused = false;
                    self.console_messages.push("Play mode stopped".to_string());
                }

                ui.separator();

                if self.is_playing {
                    if self.is_paused {
                        ui.colored_label(egui::Color32::YELLOW, "PAUSED");
                    } else {
                        ui.colored_label(egui::Color32::LIGHT_GREEN, "PLAYING");
                    }
                } else {
                    ui.label("EDITOR");
                }

                ui.separator();
                ui.label("SIMP Engine");
            });
        });

        // BOTTOM PANEL
        egui::Panel::bottom("bottom_panel")
            .resizable(true)
            .default_size(150.0)
            .show_inside(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.selectable_label(!self.show_console, "Project").clicked() {
                        self.show_console = false;
                    }

                    if ui.selectable_label(self.show_console, "Console").clicked() {
                        self.show_console = true;
                    }
                });

                ui.separator();

                if self.show_console {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for message in &self.console_messages {
                                ui.label(message);
                            }
                        });
                } else {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Assets");
                        ui.separator();
                        ui.label("models/");
                        ui.label("textures/");
                        ui.label("materials/");
                        ui.label("audio/");
                        ui.label("fonts/");
                    });
                }
            });

        // HIERARCHY
        egui::Panel::left("hierarchy")
            .resizable(true)
            .default_size(210.0)
            .show_inside(ui, |ui| {
                ui.heading("Hierarchy");
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Scene");

                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            if ui.small_button("+").clicked() {
                                self.console_messages.push(
                                    "Create Object requested".to_string(),
                                );
                            }
                        },
                    );
                });

                ui.separator();

                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (index, name) in object_names.iter().enumerate() {
                        let selected = self.selected_object == Some(index);

                        if ui.selectable_label(selected, format!("◈ {}", name)).clicked() {
                            self.selected_object = Some(index);
                        }
                    }
                });
            });

        // INSPECTOR
        egui::Panel::right("inspector")
            .resizable(true)
            .default_size(250.0)
            .show_inside(ui, |ui| {
                ui.heading("Inspector");
                ui.separator();

                if let Some(index) = self.selected_object {
                    if let Some(name) = object_names.get(index) {
                        ui.label(format!("Object: {}", name));
                        ui.separator();

                        egui::CollapsingHeader::new("Transform")
                            .default_open(true)
                            .show(ui, |ui| {
                                ui.label("Position");
                                ui.horizontal(|ui| {
                                    ui.label("X 0.0");
                                    ui.label("Y 0.0");
                                    ui.label("Z 0.0");
                                });

                                ui.separator();
                                ui.label("Rotation");
                                ui.horizontal(|ui| {
                                    ui.label("X 0.0");
                                    ui.label("Y 0.0");
                                    ui.label("Z 0.0");
                                });

                                ui.separator();
                                ui.label("Scale");
                                ui.horizontal(|ui| {
                                    ui.label("X 1.0");
                                    ui.label("Y 1.0");
                                    ui.label("Z 1.0");
                                });
                            });

                        ui.separator();

                        egui::CollapsingHeader::new("Mesh Renderer")
                            .default_open(true)
                            .show(ui, |ui| {
                                ui.label("Mesh: Cube");
                                ui.label("Material: Default");
                            });
                    }
                } else {
                    ui.label("No object selected");
                    ui.label("Select an object in Hierarchy.");
                }
            });

        // VIEWPORT
        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Viewport");
                ui.separator();
                ui.label("3D Scene");
            });

            ui.separator();

            let available_size = ui.available_size();

            if let Some(texture_id) = self.viewport_texture_id {
                ui.add(
                    egui::Image::new((texture_id, available_size))
                        .fit_to_exact_size(available_size),
                );
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label("Initializing 3D Viewport...");
                });
            }
        });
    }
}
