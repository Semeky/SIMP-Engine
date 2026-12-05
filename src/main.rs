
mod engine;

use glam::{EulerRot, Quat, Vec3};
use winit::keyboard::KeyCode;

use engine::{
    application::Application,
    input::InputSystem,
    scene::{
        Camera,
        DirectionalLight,
        GameObject,
        Material,
        Mesh,
        Scene,
        Transform,
    },
    window,
};

struct MyGame {
    scene: Scene,
    rotating_cube_id: u64,
    dynamic_cube_ids: Vec<u64>,
    spawn_counter: u32,
    spawn_key_was_down: bool,
    remove_key_was_down: bool,
}

impl MyGame {
    fn new() -> Self {
        let mut scene = Scene::new();

        // CAMERA
        let yaw = -126.87_f32.to_radians();
        let pitch = -21.8_f32.to_radians();

        let forward = Vec3::new(
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        )
        .normalize();

        let rotation = Quat::from_rotation_arc(
            Vec3::NEG_Z,
            forward,
        );

        let (rx, ry, rz) = rotation.to_euler(EulerRot::XYZ);

        let mut camera_transform =
            Transform::new(Vec3::new(3.0, 2.0, 4.0));

        camera_transform.rotation = Vec3::new(rx, ry, rz);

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

        let mut left_cube = GameObject::new(
            "Red Glossy Cube",
            Mesh::cube(),
            left_transform,
        );

        left_cube.set_material(Material::with_properties(
            Vec3::new(0.9, 0.1, 0.1),
            2.0,
            8.0,
        ));

        scene.add(left_cube);

        // CENTER CUBE - TEXTURED
        let mut center_transform =
            Transform::new(Vec3::ZERO);

        center_transform.scale = Vec3::ONE;

        let mut center_cube = GameObject::new(
            "Textured Cube",
            Mesh::cube(),
            center_transform,
        );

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

        let mut right_cube = GameObject::new(
            "Blue Glossy Cube",
            Mesh::cube(),
            right_transform,
        );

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

        let mut sphere = GameObject::new(
            "Glossy Test Sphere",
            Mesh::sphere(),
            sphere_transform,
        );

        sphere.set_material(Material::with_properties(
            Vec3::new(0.95, 0.65, 0.1),
            1.5,
            32.0,
        ));

        scene.add(sphere);

        Self {
            scene,
            rotating_cube_id,
            dynamic_cube_ids: Vec::new(),
            spawn_counter: 0,
            spawn_key_was_down: false,
            remove_key_was_down: false,
        }
    }

    fn spawn_cube(&mut self) {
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

        let cube_id = self.scene.add(
            GameObject::cube(name, position),
        );

        self.dynamic_cube_ids.push(cube_id);

        println!(
            "Created cube: ID = {}, total objects = {}",
            cube_id,
            self.scene.object_count()
        );
    }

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
}

impl Application for MyGame {
    fn scene(&self) -> &Scene {
        &self.scene
    }

    fn on_start(&mut self) {
        println!(
            "MyGame started with {} objects!",
            self.scene.object_count()
        );

        println!("Rotating cube ID: {}", self.rotating_cube_id);

        println!("Controls:");
        println!("N - Create cube");
        println!("M - Remove last created cube");

        println!("Material test:");
        println!("Left   - Red Glossy");
        println!("Center - Textured Cube");
        println!("Right  - Blue Glossy");
        println!("Sphere - Gold Glossy");
    }

    fn on_update(
        &mut self,
        delta_time: f32,
        input: &InputSystem,
    ) {
        // Rotate the center cube.
        if let Some(cube) =
            self.scene.get_mut(self.rotating_cube_id)
        {
            cube.transform.rotation.y += delta_time;
        }

        // Spawn cube with N.
        let spawn_key_down =
            input.is_key_down(KeyCode::KeyN);

        if spawn_key_down && !self.spawn_key_was_down {
            self.spawn_cube();
        }

        self.spawn_key_was_down = spawn_key_down;

        // Remove last spawned cube with M.
        let remove_key_down =
            input.is_key_down(KeyCode::KeyM);

        if remove_key_down && !self.remove_key_was_down {
            self.remove_last_cube();
        }

        self.remove_key_was_down = remove_key_down;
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
