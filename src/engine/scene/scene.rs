use glam::Vec3;

use super::{Camera, GameObject, Mesh, Transform};

#[derive(Default)]
pub struct Scene {
    // Объекты сцены доступны внутренним системам Engine.
    pub(super) objects: Vec<GameObject>,

    // ID объекта с активной камерой.
    active_camera_id: Option<u64>,
}

impl Scene {
    // --------------------------------------------------------
    // CREATE
    // --------------------------------------------------------

    pub fn new() -> Self {
        Self::default()
    }

    // --------------------------------------------------------
    // ADD OBJECT
    // --------------------------------------------------------

    /// Добавляет объект и возвращает его ID.
    ///
    /// Если это первая камера в сцене, она становится активной.
    pub fn add(&mut self, object: GameObject) -> u64 {
        let id = object.id();
        let has_camera = object.has_component::<Camera>();

        self.objects.push(object);

        if has_camera && self.active_camera_id.is_none() {
            self.active_camera_id = Some(id);
        }

        id
    }

    // --------------------------------------------------------
    // GET OBJECT
    // --------------------------------------------------------

    pub fn get(&self, id: u64) -> Option<&GameObject> {
        self.objects
            .iter()
            .find(|object| object.id() == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut GameObject> {
        self.objects
            .iter_mut()
            .find(|object| object.id() == id)
    }

    // --------------------------------------------------------
    // REMOVE OBJECT
    // --------------------------------------------------------

    pub fn remove(&mut self, id: u64) -> Option<GameObject> {
        let index = self.objects
            .iter()
            .position(|object| object.id() == id)?;

        let removed = self.objects.remove(index);

        if self.active_camera_id == Some(id) {
            self.active_camera_id = None;
        }

        Some(removed)
    }

    // --------------------------------------------------------
    // QUERY
    // --------------------------------------------------------

    pub fn contains(&self, id: u64) -> bool {
        self.get(id).is_some()
    }

    pub fn object_count(&self) -> usize {
        self.objects.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &GameObject> {
        self.objects.iter()
    }

    // --------------------------------------------------------
    // ACTIVE CAMERA
    // --------------------------------------------------------

    /// Назначает активную камеру по ID объекта.
    ///
    /// Возвращает false, если объект не существует
    /// или у него нет компонента Camera.
    pub fn set_active_camera(&mut self, id: u64) -> bool {
        let has_camera = self
            .get(id)
            .map(|object| object.has_component::<Camera>())
            .unwrap_or(false);

        if !has_camera {
            return false;
        }

        self.active_camera_id = Some(id);
        true
    }

    /// Возвращает ID активной камеры.
    pub fn active_camera_id(&self) -> Option<u64> {
        self.active_camera_id
    }

    /// Возвращает объект активной камеры и её компонент.
    pub fn active_camera(&self) -> Option<(&GameObject, &Camera)> {
        let id = self.active_camera_id?;
        let object = self.get(id)?;
        let camera = object.get_component::<Camera>()?;

        Some((object, camera))
    }

    // --------------------------------------------------------
    // DEMO SCENE
    // --------------------------------------------------------

    pub fn demo_scene() -> Self {
        let mut scene = Self::new();

        let mut left = Transform::new(
            Vec3::new(-1.6, 0.0, 1.2),
        );

        let mut center = Transform::new(Vec3::ZERO);

        let mut right = Transform::new(
            Vec3::new(1.6, 0.0, -1.2),
        );

        left.scale = Vec3::splat(0.75);
        center.scale = Vec3::splat(0.75);
        right.scale = Vec3::splat(0.75);

        left.rotation = Vec3::ZERO;
        center.rotation = Vec3::ZERO;
        right.rotation = Vec3::ZERO;

        scene.add(
            GameObject::new("Left Cube", Mesh::cube(), left),
        );

        scene.add(
            GameObject::new("Center Cube", Mesh::cube(), center),
        );

        scene.add(
            GameObject::new("Right Cube", Mesh::cube(), right),
        );

        scene
    }
}