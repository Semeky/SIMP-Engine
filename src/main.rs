
mod engine;

use glam::{EulerRot, Quat, Vec3};
use winit::{
    event::MouseButton,
    keyboard::KeyCode,
};

use engine::{
    application::Application,
    input::InputSystem,
    resources::{
        mesh_manager::MeshManager,
        texture_manager::TextureManager,
    },
    scene::{
        Camera,
        DirectionalLight,
        GameObject,
        Material,
        Scene,
        Transform,
    },
    window,
};

const CAMERA_SPEED: f32 = 5.0;
const CAMERA_FAST_SPEED: f32 = 12.0;
const MOUSE_SENSITIVITY: f32 = 0.002;
const CAMERA_PITCH_LIMIT: f32 = 1.55;

struct MyGame {
    scene: Scene,

    camera_id: Option<u64>,
    camera_yaw: f32,
    camera_pitch: f32,

    rotating_cube_id: Option<u64>,
    rotating_model_id: Option<u64>,

    dynamic_cube_ids: Vec<u64>,
    spawn_counter: u32,

    spawn_key_was_down: bool,
    remove_key_was_down: bool,
}

impl MyGame {
    fn new() -> Self {
        Self {
            scene: Scene::new(),

            camera_id: None,
            camera_yaw: -126.87_f32.to_radians(),
            camera_pitch: -21.8_f32.to_radians(),

            rotating_cube_id: None,
            rotating_model_id: None,

            dynamic_cube_ids: Vec::new(),
            spawn_counter: 0,

            spawn_key_was_down: false,
            remove_key_was_down: false,
        }
    }

    /// Создаёт игровую сцену.
    fn initialize_scene(
        &mut self,
        mesh_manager: &MeshManager,
    ) -> Result<(), String> {
        let mut scene = Scene::new();

        // CAMERA
        let mut camera_transform =
            Transform::new(Vec3::new(3.0, 2.0, 4.0));

        camera_transform.rotation = Vec3::new(
            self.camera_pitch,
            self.camera_yaw,
            0.0,
        );

        let mut camera_object =
            GameObject::new_empty("Main Camera", camera_transform);

        camera_object.add_component(Camera::new());

        let camera_id = scene.add(camera_object);
        scene.set_active_camera(camera_id);

        // DIRECTIONAL LIGHT
        let mut light_object = GameObject::new_empty(
            "Directional Light",
            Transform::new(Vec3::ZERO),
        );

        light_object.add_component(DirectionalLight::default());
        scene.add(light_object);

        // LEFT CUBE - RED GLOSSY
        let mut left_transform =
            Transform::new(Vec3::new(-1.6, 0.0, 1.2));

        left_transform.scale = Vec3::ONE;

        let mut left_cube = GameObject::from_mesh_manager(
            "Red Glossy Cube",
            mesh_manager,
            "cube",
            left_transform,
        )?;

        left_cube.set_material(Material::with_properties(
            Vec3::new(0.9, 0.1, 0.1),
            2.0,
            8.0,
        ));

        scene.add(left_cube);

        // CENTER CUBE - TEXTURED
        let mut center_transform = Transform::new(Vec3::ZERO);
        center_transform.scale = Vec3::ONE;

        let mut center_cube = GameObject::from_mesh_manager(
            "Textured Cube",
            mesh_manager,
            "cube",
            center_transform,
        )?;

        center_cube.set_material(
            Material::with_properties(
                Vec3::ONE,
                0.5,
                32.0,
            )
            .with_texture("assets/textures/checkerboard.png"),
        );

        let rotating_cube_id = scene.add(center_cube);

        // RIGHT CUBE - BLUE GLOSSY
        let mut right_transform =
            Transform::new(Vec3::new(1.6, 0.0, -1.2));

        right_transform.scale = Vec3::ONE;

        let mut right_cube = GameObject::from_mesh_manager(
            "Blue Glossy Cube",
            mesh_manager,
            "cube",
            right_transform,
        )?;

        right_cube.set_material(Material::with_properties(
            Vec3::new(0.1, 0.3, 0.95),
            2.0,
            8.0,
        ));

        scene.add(right_cube);

        // SPHERE - GOLD GLOSSY
        let mut sphere_transform =
            Transform::new(Vec3::new(0.0, 0.0, 2.0));

        sphere_transform.scale = Vec3::splat(1.2);

        let mut sphere = GameObject::from_mesh_manager(
            "Glossy Test Sphere",
            mesh_manager,
            "sphere",
            sphere_transform,
        )?;

        sphere.set_material(Material::with_properties(
            Vec3::new(0.95, 0.65, 0.1),
            1.5,
            32.0,
        ));

        scene.add(sphere);

        // IMPORTED GLB MODEL
        let model_mesh_name = "my_model::Mesh_0_Primitive_0";

        let mut model_transform =
            Transform::new(Vec3::new(0.0, 0.0, -1.0));

        model_transform.scale = Vec3::splat(1.0);

        let mut model = GameObject::from_mesh_manager(
            "Imported AI Model",
            mesh_manager,
            model_mesh_name,
            model_transform,
        )?;

        if let Some(material) =
            mesh_manager.create_material_for_mesh(model_mesh_name)
        {
            model.set_material(material);
            println!("GLB material assigned successfully!");
        } else {
            println!(
                "Warning: GLB material not found for '{}'",
                model_mesh_name
            );
        }

        let rotating_model_id = scene.add(model);

        self.scene = scene;
        self.camera_id = Some(camera_id);
        self.rotating_cube_id = Some(rotating_cube_id);
        self.rotating_model_id = Some(rotating_model_id);

        Ok(())
    }

    /// Управляет перемещением и вращением камеры.
    fn update_camera(
        &mut self,
        delta_time: f32,
        input: &InputSystem,
    ) {
        let Some(camera_id) = self.camera_id else {
            return;
        };

        let Some(camera_object) = self.scene.get_mut(camera_id) else {
            return;
        };

        // Вращение мышью при удержании правой кнопки.
        if input.is_mouse_button_down(MouseButton::Right) {
            let (mouse_dx, mouse_dy) = input.mouse_delta();

            self.camera_yaw -= mouse_dx as f32 * MOUSE_SENSITIVITY;
            self.camera_pitch -= mouse_dy as f32 * MOUSE_SENSITIVITY;

            self.camera_pitch = self.camera_pitch.clamp(
                -CAMERA_PITCH_LIMIT,
                CAMERA_PITCH_LIMIT,
            );

            camera_object.transform.rotation = Vec3::new(
                self.camera_pitch,
                self.camera_yaw,
                0.0,
            );
        }

        // Направление движения по горизонтали.
        let forward = Vec3::new(
            -self.camera_yaw.sin(),
            0.0,
            -self.camera_yaw.cos(),
        )
        .normalize();

        let right = Vec3::new(
            self.camera_yaw.cos(),
            0.0,
            -self.camera_yaw.sin(),
        )
        .normalize();

        let mut movement = Vec3::ZERO;

        if input.is_key_down(KeyCode::KeyW) {
            movement += forward;
        }

        if input.is_key_down(KeyCode::KeyS) {
            movement -= forward;
        }

        if input.is_key_down(KeyCode::KeyD) {
            movement += right;
        }

        if input.is_key_down(KeyCode::KeyA) {
            movement -= right;
        }

        if input.is_key_down(KeyCode::Space) {
            movement += Vec3::Y;
        }

        if input.is_key_down(KeyCode::ControlLeft)
            || input.is_key_down(KeyCode::ControlRight)
        {
            movement -= Vec3::Y;
        }

        // Ускорение при удержании Shift.
        let speed = if input.is_key_down(KeyCode::ShiftLeft)
            || input.is_key_down(KeyCode::ShiftRight)
        {
            CAMERA_FAST_SPEED
        } else {
            CAMERA_SPEED
        };

        if movement.length_squared() > 0.0 {
            movement = movement.normalize();

            camera_object.transform.position +=
                movement * speed * delta_time;
        }
    }

    /// Создаёт динамический куб.
    fn spawn_cube(&mut self, mesh_manager: &MeshManager) {
        self.spawn_counter += 1;

        let position = Vec3::new(
            (self.spawn_counter as f32 - 1.0) * 1.5 - 2.25,
            0.0,
            -3.5,
        );

        let name = format!(
            "Dynamic Cube {}",
            self.spawn_counter
        );

        let transform = Transform::new(position);

        match GameObject::from_mesh_manager(
            name,
            mesh_manager,
            "cube",
            transform,
        ) {
            Ok(cube) => {
                let cube_id = self.scene.add(cube);

                self.dynamic_cube_ids.push(cube_id);

                println!(
                    "Created cube: ID = {}, total objects = {}",
                    cube_id,
                    self.scene.object_count()
                );
            }

            Err(error) => {
                eprintln!("Failed to create cube: {}", error);
            }
        }
    }

    /// Удаляет последний динамический куб.
    fn remove_last_cube(&mut self) {
        if let Some(cube_id) = self.dynamic_cube_ids.pop() {
            self.scene.remove(cube_id);

            println!(
                "Removed cube: ID = {}, total objects = {}",
                cube_id,
                self.scene.object_count()
            );
        } else {
            println!("No dynamic cubes to remove!");
        }
    }

    /// Обновляет игровую логику.
    fn update_game(
        &mut self,
        delta_time: f32,
        input: &InputSystem,
        mesh_manager: &MeshManager,
    ) {
        // Камера.
        self.update_camera(delta_time, input);

        // Вращаем центральный куб.
        if let Some(cube_id) = self.rotating_cube_id {
            if let Some(cube) = self.scene.get_mut(cube_id) {
                cube.transform.rotation.y += delta_time;
            }
        }

        // Вращаем GLB-модель.
        if let Some(model_id) = self.rotating_model_id {
            if let Some(model) = self.scene.get_mut(model_id) {
                model.transform.rotation.y += delta_time;
            }
        }

        // Создание куба клавишей N.
        let spawn_key_down =
            input.is_key_down(KeyCode::KeyN);

        if spawn_key_down && !self.spawn_key_was_down {
            self.spawn_cube(mesh_manager);
        }

        self.spawn_key_was_down = spawn_key_down;

        // Удаление куба клавишей M.
        let remove_key_down =
            input.is_key_down(KeyCode::KeyM);

        if remove_key_down && !self.remove_key_was_down {
            self.remove_last_cube();
        }

        self.remove_key_was_down = remove_key_down;
    }
}

impl Application for MyGame {
    fn on_initialize(
        &mut self,
        mesh_manager: &mut MeshManager,
        texture_manager: &mut TextureManager,
    ) {
        println!("Loading 3D model...");

        match mesh_manager.load_model(
            "my_model",
            "assets/models/my_model.glb",
            texture_manager,
        ) {
            Ok(mesh_names) => {
                println!("Model loaded successfully!");
                println!("Loaded meshes: {}", mesh_names.len());

                for name in &mesh_names {
                    if let Some(mesh) = mesh_manager.get(name) {
                        println!(
                            "Mesh: {} | Vertices: {} | Indices: {}",
                            name,
                            mesh.vertices.len(),
                            mesh.indices.len()
                        );
                    }
                }
            }

            Err(error) => {
                panic!("Failed to load 3D model: {}", error);
            }
        }

        if let Err(error) = self.initialize_scene(mesh_manager) {
            panic!("Failed to initialize MyGame scene: {}", error);
        }
    }

    fn scene(&self) -> &Scene {
        &self.scene
    }

    fn on_start(&mut self) {
        println!(
            "MyGame started with {} objects!",
            self.scene.object_count()
        );

        println!("Camera controls:");
        println!("WASD - Move");
        println!("Space / Ctrl - Up / Down");
        println!("Shift - Move faster");
        println!("Hold Right Mouse Button + Move Mouse - Look around");

        println!("N - Create cube");
        println!("M - Remove last created cube");

        if let Some(id) = self.rotating_cube_id {
            println!("Rotating cube ID: {}", id);
        }

        if let Some(id) = self.rotating_model_id {
            println!("Rotating model ID: {}", id);
        }
    }

    fn on_update_with_resources(
        &mut self,
        delta_time: f32,
        input: &InputSystem,
        mesh_manager: &MeshManager,
        _texture_manager: &TextureManager,
    ) {
        self.update_game(delta_time, input, mesh_manager);
    }

    fn on_shutdown(&mut self) {
        println!("MyGame shutting down...");
    }
}

fn main() {
    println!("Starting SIMP Engine...");

    let game = MyGame::new();

    window::run_with_application(game);
}
