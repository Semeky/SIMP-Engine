
use std::collections::{HashMap, HashSet};
use std::mem::size_of;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};
use wgpu::util::DeviceExt;
use winit::{dpi::PhysicalSize, window::Window};

use crate::engine::resources::texture_manager::TextureManager;
use crate::engine::scene::mesh::{Mesh, MeshVertex};
use crate::engine::scene::{
    Camera,
    DirectionalLight,
    GameObject,
    Material,
    MeshRenderer,
    Scene,
    Transform,
};

// ------------------------------------------------------------
// VERTEX
// ------------------------------------------------------------

impl MeshVertex {
    const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
        wgpu::vertex_attr_array![
            0 => Float32x3,
            1 => Float32x3,
            2 => Float32x2
        ];

    fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: size_of::<MeshVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

// ------------------------------------------------------------
// UNIFORMS
// ------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CameraUniform {
    view_projection: [[f32; 4]; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ModelUniform {
    model: [[f32; 4]; 4],
    normal_matrix: [[f32; 4]; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LightUniform {
    direction: [f32; 4],
    color: [f32; 4],
    camera_position: [f32; 4],
    parameters: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MaterialUniform {
    albedo: [f32; 4],
    parameters: [f32; 4],
}

// ------------------------------------------------------------
// MATERIAL GPU RESOURCES
// ------------------------------------------------------------

struct MaterialGpuResources {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    bind_group: wgpu::BindGroup,
    texture_path: Option<String>,
}

// ------------------------------------------------------------
// GPU MESH
// ------------------------------------------------------------

struct GpuMesh {
    // Удерживаем Arc, чтобы ресурс меша оставался жив,
    // пока соответствующая запись находится в GPU-кэше.
    _mesh: Arc<Mesh>,

    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
}

// ------------------------------------------------------------
// GPU OBJECT
// ------------------------------------------------------------

struct GpuObject {
    // Ключ общего меша в GPU-кэше.
    mesh_key: usize,

    // Индивидуальные ресурсы объекта.
    model_buffer: wgpu::Buffer,
    model_bind_group: wgpu::BindGroup,

    material_buffer: wgpu::Buffer,
    material_bind_group: wgpu::BindGroup,

    _material_texture: wgpu::Texture,
    _material_texture_view: wgpu::TextureView,
    _material_sampler: wgpu::Sampler,

    material_texture_path: Option<String>,
}

// ------------------------------------------------------------
// GPU RENDERER
// ------------------------------------------------------------

pub struct GpuRenderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,

    config: wgpu::SurfaceConfiguration,
    render_pipeline: wgpu::RenderPipeline,

    model_layout: wgpu::BindGroupLayout,
    material_layout: wgpu::BindGroupLayout,

    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,

    light_buffer: wgpu::Buffer,
    light_bind_group: wgpu::BindGroup,

    // GPU-представления отдельных объектов.
    objects: HashMap<u64, GpuObject>,
    object_order: Vec<u64>,

    // Общие GPU-буферы геометрии.
    mesh_cache: HashMap<usize, GpuMesh>,

    _depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
}

impl GpuRenderer {
    // --------------------------------------------------------
    // CAMERA STATE
    // --------------------------------------------------------

    fn camera_state(
        scene: &Scene,
        aspect_ratio: f32,
    ) -> (CameraUniform, Vec3) {
        if let Some((object, camera)) = scene.active_camera() {
            let uniform = CameraUniform {
                view_projection: camera
                    .view_projection_matrix(
                        &object.transform,
                        aspect_ratio,
                    )
                    .to_cols_array_2d(),
            };

            return (uniform, object.transform.position);
        }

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

        let (rx, ry, rz) =
            rotation.to_euler(glam::EulerRot::XYZ);

        let mut transform =
            Transform::new(Vec3::new(3.0, 2.0, 4.0));

        transform.rotation = Vec3::new(rx, ry, rz);

        let camera = Camera::new();

        let uniform = CameraUniform {
            view_projection: camera
                .view_projection_matrix(
                    &transform,
                    aspect_ratio,
                )
                .to_cols_array_2d(),
        };

        (uniform, transform.position)
    }

    // --------------------------------------------------------
    // LIGHT STATE
    // --------------------------------------------------------

    fn light_uniform(
        scene: &Scene,
        camera_position: Vec3,
    ) -> LightUniform {
        let default_light = DirectionalLight::default();

        let light = scene
            .iter()
            .find_map(|object| {
                object.get_component::<DirectionalLight>()
            })
            .unwrap_or(&default_light);

        LightUniform {
            direction: [
                light.direction.x,
                light.direction.y,
                light.direction.z,
                0.0,
            ],

            color: [
                light.color.x,
                light.color.y,
                light.color.z,
                1.0,
            ],

            camera_position: [
                camera_position.x,
                camera_position.y,
                camera_position.z,
                1.0,
            ],

            parameters: [
                light.ambient_strength,
                light.specular_strength,
                light.shininess,
                light.diffuse_strength,
            ],
        }
    }

    // --------------------------------------------------------
    // MATERIAL STATE
    // --------------------------------------------------------

    fn material_uniform(
        object: &GameObject,
    ) -> MaterialUniform {
        let default_material = Material::default();

        let material = object
            .get_component::<Material>()
            .unwrap_or(&default_material);

        MaterialUniform {
            albedo: [
                material.albedo.x,
                material.albedo.y,
                material.albedo.z,
                1.0,
            ],

            parameters: [
                material.specular_strength,
                material.shininess,
                0.0,
                0.0,
            ],
        }
    }

    fn material_texture_path(
        object: &GameObject,
    ) -> Option<String> {
        let default_material = Material::default();

        let material = object
            .get_component::<Material>()
            .unwrap_or(&default_material);

        material.texture_path.clone()
    }

    // --------------------------------------------------------
    // CREATE MATERIAL TEXTURE
    // --------------------------------------------------------

    fn create_material_resources(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        material_layout: &wgpu::BindGroupLayout,
        material_buffer: &wgpu::Buffer,
        texture_path: Option<String>,
        texture_manager: &mut TextureManager,
    ) -> MaterialGpuResources {
        // Получаем пиксели из TextureManager.
        // Менеджер загрузит изображение только один раз.
        let (width, height, pixels) =
            if let Some(path) = texture_path.as_deref() {
                let texture = texture_manager
                    .load(path)
                    .unwrap_or_else(|error| {
                        panic!(
                            "Failed to load material texture '{}': {}",
                            path,
                            error
                        );
                    });

                (
                    texture.width(),
                    texture.height(),
                    texture.pixels().to_vec(),
                )
            } else {
                (
                    1,
                    1,
                    vec![255, 255, 255, 255],
                )
            };

        let texture = device.create_texture(
            &wgpu::TextureDescriptor {
                label: Some("Material Texture"),

                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },

                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,

                format: wgpu::TextureFormat::Rgba8UnormSrgb,

                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_DST,

                view_formats: &[],
            },
        );

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },

            &pixels,

            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: Some(height),
            },

            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(
            &wgpu::TextureViewDescriptor::default(),
        );

        let sampler = device.create_sampler(
            &wgpu::SamplerDescriptor {
                label: Some("Material Texture Sampler"),

                address_mode_u: wgpu::AddressMode::Repeat,
                address_mode_v: wgpu::AddressMode::Repeat,
                address_mode_w: wgpu::AddressMode::Repeat,

                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,

                ..Default::default()
            },
        );

        let bind_group = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Material Bind Group"),
                layout: material_layout,

                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: material_buffer.as_entire_binding(),
                    },

                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(
                            &view,
                        ),
                    },

                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(
                            &sampler,
                        ),
                    },
                ],
            },
        );

        MaterialGpuResources {
            texture,
            view,
            sampler,
            bind_group,
            texture_path,
        }
    }

    // --------------------------------------------------------
    // GPU MESH CACHE
    // --------------------------------------------------------

    fn get_or_upload_mesh(
        device: &wgpu::Device,
        mesh_cache: &mut HashMap<usize, GpuMesh>,
        mesh: Arc<Mesh>,
    ) -> usize {
        // Адрес общего Arc<Mesh> служит ключом кэша.
        let mesh_key = Arc::as_ptr(&mesh) as usize;

        if !mesh_cache.contains_key(&mesh_key) {
            let vertex_buffer = device.create_buffer_init(
                &wgpu::util::BufferInitDescriptor {
                    label: Some("Shared Mesh Vertex Buffer"),
                    contents: bytemuck::cast_slice(&mesh.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                },
            );

            let index_buffer = device.create_buffer_init(
                &wgpu::util::BufferInitDescriptor {
                    label: Some("Shared Mesh Index Buffer"),
                    contents: bytemuck::cast_slice(&mesh.indices),
                    usage: wgpu::BufferUsages::INDEX,
                },
            );

            let gpu_mesh = GpuMesh {
                index_count: mesh.indices.len() as u32,
                _mesh: mesh,
                vertex_buffer,
                index_buffer,
            };

            mesh_cache.insert(mesh_key, gpu_mesh);
        }

        mesh_key
    }

    // --------------------------------------------------------
    // INITIALIZATION
    // --------------------------------------------------------

    pub async fn new(
        window: Arc<Window>,
        scene: &Scene,
        texture_manager: &mut TextureManager,
    ) -> Self {
        let instance = wgpu::Instance::new(
            wgpu::InstanceDescriptor::new_without_display_handle(),
        );

        let surface = instance
            .create_surface(window.clone())
            .expect("Failed to create surface");

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                ..Default::default()
            })
            .await
            .expect("Failed to find a suitable GPU adapter");

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("SIMP Engine Device"),
                ..Default::default()
            })
            .await
            .expect("Failed to create GPU device");

        let size = window.inner_size();
        let capabilities = surface.get_capabilities(&adapter);

        let surface_format = capabilities
            .formats
            .iter()
            .copied()
            .find(|format| format.is_srgb())
            .unwrap_or(capabilities.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: capabilities.alpha_modes[0],
            view_formats: vec![],
            color_space: wgpu::SurfaceColorSpace::Auto,
        };

        surface.configure(&device, &config);

        // ----------------------------------------------------
        // CAMERA
        // ----------------------------------------------------

        let aspect_ratio =
            config.width as f32 / config.height as f32;

        let (camera_uniform, camera_position) =
            Self::camera_state(scene, aspect_ratio);

        let camera_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Camera Uniform Buffer"),
                contents: bytemuck::bytes_of(&camera_uniform),
                usage: wgpu::BufferUsages::UNIFORM
                    | wgpu::BufferUsages::COPY_DST,
            },
        );

        let camera_layout = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: Some("Camera Bind Group Layout"),

                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX,

                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },

                        count: None,
                    },
                ],
            },
        );

        let camera_bind_group = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Camera Bind Group"),
                layout: &camera_layout,

                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: camera_buffer.as_entire_binding(),
                    },
                ],
            },
        );

        // ----------------------------------------------------
        // MODEL LAYOUT
        // ----------------------------------------------------

        let model_layout = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: Some("Model Bind Group Layout"),

                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX,

                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },

                        count: None,
                    },
                ],
            },
        );

        // ----------------------------------------------------
        // MATERIAL LAYOUT
        // ----------------------------------------------------

        let material_layout = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: Some("Material Bind Group Layout"),

                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,

                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },

                        count: None,
                    },

                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,

                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float {
                                filterable: true,
                            },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },

                        count: None,
                    },

                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,

                        ty: wgpu::BindingType::Sampler(
                            wgpu::SamplerBindingType::Filtering,
                        ),

                        count: None,
                    },
                ],
            },
        );

        // ----------------------------------------------------
        // LIGHT
        // ----------------------------------------------------

        let light_uniform = Self::light_uniform(
            scene,
            camera_position,
        );

        let light_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Directional Light Uniform Buffer"),
                contents: bytemuck::bytes_of(&light_uniform),
                usage: wgpu::BufferUsages::UNIFORM
                    | wgpu::BufferUsages::COPY_DST,
            },
        );

        let light_layout = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: Some("Light Bind Group Layout"),

                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,

                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },

                        count: None,
                    },
                ],
            },
        );

        let light_bind_group = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Light Bind Group"),
                layout: &light_layout,

                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: light_buffer.as_entire_binding(),
                    },
                ],
            },
        );

        // ----------------------------------------------------
        // SHADER
        // ----------------------------------------------------

        let shader = device.create_shader_module(
            wgpu::ShaderModuleDescriptor {
                label: Some("SIMP Engine Material Shader"),

                source: wgpu::ShaderSource::Wgsl(
                    include_str!("shaders/triangle.wgsl").into(),
                ),
            },
        );

        // ----------------------------------------------------
        // PIPELINE LAYOUT
        // ----------------------------------------------------

        let pipeline_layout = device.create_pipeline_layout(
            &wgpu::PipelineLayoutDescriptor {
                label: Some("SIMP Engine Pipeline Layout"),

                bind_group_layouts: &[
                    Some(&camera_layout),
                    Some(&model_layout),
                    Some(&light_layout),
                    Some(&material_layout),
                ],

                immediate_size: 0,
            },
        );

        // ----------------------------------------------------
        // RENDER PIPELINE
        // ----------------------------------------------------

        let render_pipeline = device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: Some("SIMP Engine Material Pipeline"),
                layout: Some(&pipeline_layout),

                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(MeshVertex::layout())],
                },

                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),

                    targets: &[
                        Some(wgpu::ColorTargetState {
                            format: config.format,
                            blend: Some(wgpu::BlendState::REPLACE),
                            write_mask: wgpu::ColorWrites::ALL,
                        }),
                    ],
                }),

                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: None,
                    unclipped_depth: false,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    conservative: false,
                },

                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),

                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            },
        );

        // ----------------------------------------------------
        // UPLOAD SCENE
        // ----------------------------------------------------

        let (objects, object_order, mesh_cache) = Self::upload_scene(
            &device,
            &queue,
            &model_layout,
            &material_layout,
            scene,
            texture_manager,
        );

        let (depth_texture, depth_view) =
            Self::create_depth_texture(&device, &config);

        println!("Scene loaded: {} objects", scene.object_count());
        println!("Phong lighting initialized!");
        println!("Material system initialized!");
        println!("Texture system initialized!");
        println!("SIMP Engine Runtime initialized!");

        Self {
            surface,
            device,
            queue,
            config,
            render_pipeline,
            model_layout,
            material_layout,
            camera_buffer,
            camera_bind_group,
            light_buffer,
            light_bind_group,
            objects,
            object_order,
            mesh_cache,
            _depth_texture: depth_texture,
            depth_view,
        }
    }

    // --------------------------------------------------------
    // SCENE UPLOAD
    // --------------------------------------------------------

    fn upload_scene(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        model_layout: &wgpu::BindGroupLayout,
        material_layout: &wgpu::BindGroupLayout,
        scene: &Scene,
        texture_manager: &mut TextureManager,
    ) -> (
        HashMap<u64, GpuObject>,
        Vec<u64>,
        HashMap<usize, GpuMesh>,
    ) {
        let mut objects = HashMap::new();
        let mut object_order = Vec::new();
        let mut mesh_cache = HashMap::new();

        for object in scene.iter() {
            let Some(mesh_renderer) =
                object.get_component::<MeshRenderer>()
            else {
                continue;
            };

            let id = object.id();

            let gpu_object = Self::upload_object(
                device,
                queue,
                model_layout,
                material_layout,
                object,
                mesh_renderer,
                texture_manager,
                &mut mesh_cache,
            );

            objects.insert(id, gpu_object);
            object_order.push(id);
        }

        (objects, object_order, mesh_cache)
    }

    // --------------------------------------------------------
    // UPLOAD OBJECT
    // --------------------------------------------------------

    fn upload_object(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        model_layout: &wgpu::BindGroupLayout,
        material_layout: &wgpu::BindGroupLayout,
        object: &GameObject,
        mesh_renderer: &MeshRenderer,
        texture_manager: &mut TextureManager,
        mesh_cache: &mut HashMap<usize, GpuMesh>,
    ) -> GpuObject {
        let mesh_key = Self::get_or_upload_mesh(
            device,
            mesh_cache,
            mesh_renderer.shared_mesh(),
        );

        let model_matrix = object.transform.model_matrix();

        let model_uniform = ModelUniform {
            model: model_matrix.to_cols_array_2d(),

            normal_matrix: model_matrix
                .inverse()
                .transpose()
                .to_cols_array_2d(),
        };

        let model_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Object Model Uniform Buffer"),
                contents: bytemuck::bytes_of(&model_uniform),
                usage: wgpu::BufferUsages::UNIFORM
                    | wgpu::BufferUsages::COPY_DST,
            },
        );

        let model_bind_group = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Object Model Bind Group"),
                layout: model_layout,

                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: model_buffer.as_entire_binding(),
                    },
                ],
            },
        );

        let material_uniform = Self::material_uniform(object);

        let material_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Object Material Uniform Buffer"),
                contents: bytemuck::bytes_of(&material_uniform),
                usage: wgpu::BufferUsages::UNIFORM
                    | wgpu::BufferUsages::COPY_DST,
            },
        );

        let texture_path = Self::material_texture_path(object);

        let material_resources = Self::create_material_resources(
            device,
            queue,
            material_layout,
            &material_buffer,
            texture_path,
            texture_manager,
        );

        GpuObject {
            mesh_key,

            model_buffer,
            model_bind_group,

            material_buffer,
            material_bind_group: material_resources.bind_group,

            _material_texture: material_resources.texture,
            _material_texture_view: material_resources.view,
            _material_sampler: material_resources.sampler,

            material_texture_path: material_resources.texture_path,
        }
    }

    // --------------------------------------------------------
    // DEPTH TEXTURE
    // --------------------------------------------------------

    fn create_depth_texture(
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(
            &wgpu::TextureDescriptor {
                label: Some("Depth Texture"),

                size: wgpu::Extent3d {
                    width: config.width,
                    height: config.height,
                    depth_or_array_layers: 1,
                },

                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,

                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,

                view_formats: &[],
            },
        );

        let view = texture.create_view(
            &wgpu::TextureViewDescriptor::default(),
        );

        (texture, view)
    }

    // --------------------------------------------------------
    // SCENE SYNCHRONIZATION
    // --------------------------------------------------------

    pub fn sync_scene(
        &mut self,
        scene: &Scene,
        texture_manager: &mut TextureManager,
    ) {
        let aspect_ratio =
            self.config.width as f32 / self.config.height as f32;

        let (camera_uniform, camera_position) =
            Self::camera_state(scene, aspect_ratio);

        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&camera_uniform),
        );

        let light_uniform = Self::light_uniform(
            scene,
            camera_position,
        );

        self.queue.write_buffer(
            &self.light_buffer,
            0,
            bytemuck::bytes_of(&light_uniform),
        );

        let renderable_ids: HashSet<u64> = scene
            .iter()
            .filter(|object| {
                object.has_component::<MeshRenderer>()
            })
            .map(|object| object.id())
            .collect();

        // Удаляем GPU-объекты, которых больше нет в сцене.
        self.objects
            .retain(|id, _| renderable_ids.contains(id));

        self.object_order.clear();

        // Собираем ключи мешей, используемых текущей сценой.
        let active_mesh_keys: HashSet<usize> = scene
            .iter()
            .filter_map(|object| {
                let mesh_renderer =
                    object.get_component::<MeshRenderer>()?;

                let mesh = mesh_renderer.shared_mesh();

                Some(Arc::as_ptr(&mesh) as usize)
            })
            .collect();

        for object in scene.iter() {
            let Some(mesh_renderer) =
                object.get_component::<MeshRenderer>()
            else {
                continue;
            };

            let id = object.id();

            let mesh_key = Self::get_or_upload_mesh(
                &self.device,
                &mut self.mesh_cache,
                mesh_renderer.shared_mesh(),
            );

            // Если объект новый или его меш изменился,
            // обновляем GPU-представление объекта.
            let needs_upload = self
                .objects
                .get(&id)
                .map(|gpu_object| gpu_object.mesh_key != mesh_key)
                .unwrap_or(true);

            if needs_upload {
                let gpu_object = Self::upload_object(
                    &self.device,
                    &self.queue,
                    &self.model_layout,
                    &self.material_layout,
                    object,
                    mesh_renderer,
                    texture_manager,
                    &mut self.mesh_cache,
                );

                self.objects.insert(id, gpu_object);
            }

            let model_matrix = object.transform.model_matrix();

            let model_uniform = ModelUniform {
                model: model_matrix.to_cols_array_2d(),

                normal_matrix: model_matrix
                    .inverse()
                    .transpose()
                    .to_cols_array_2d(),
            };

            let material_uniform = Self::material_uniform(object);
            let texture_path = Self::material_texture_path(object);

            if let Some(gpu_object) = self.objects.get_mut(&id) {
                self.queue.write_buffer(
                    &gpu_object.model_buffer,
                    0,
                    bytemuck::bytes_of(&model_uniform),
                );

                self.queue.write_buffer(
                    &gpu_object.material_buffer,
                    0,
                    bytemuck::bytes_of(&material_uniform),
                );

                if gpu_object.material_texture_path != texture_path {
                    let resources = Self::create_material_resources(
                        &self.device,
                        &self.queue,
                        &self.material_layout,
                        &gpu_object.material_buffer,
                        texture_path,
                        texture_manager,
                    );

                    gpu_object.material_bind_group = resources.bind_group;
                    gpu_object._material_texture = resources.texture;
                    gpu_object._material_texture_view = resources.view;
                    gpu_object._material_sampler = resources.sampler;
                    gpu_object.material_texture_path = resources.texture_path;
                }
            }

            self.object_order.push(id);
        }

        // Удаляем GPU-меши, которые больше не используются сценой.
        self.mesh_cache
            .retain(|mesh_key, _| active_mesh_keys.contains(mesh_key));
    }

    // --------------------------------------------------------
    // RESIZE
    // --------------------------------------------------------

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width == 0 || new_size.height == 0 {
            return;
        }

        self.config.width = new_size.width;
        self.config.height = new_size.height;

        self.surface.configure(&self.device, &self.config);

        let (depth_texture, depth_view) =
            Self::create_depth_texture(
                &self.device,
                &self.config,
            );

        self._depth_texture = depth_texture;
        self.depth_view = depth_view;
    }

    // --------------------------------------------------------
    // RENDER
    // --------------------------------------------------------

    pub fn render(&mut self, _window: &Window) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,

            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
                drop(frame);

                self.surface.configure(
                    &self.device,
                    &self.config,
                );

                return;
            }

            wgpu::CurrentSurfaceTexture::Outdated
            | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(
                    &self.device,
                    &self.config,
                );

                return;
            }

            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded => {
                return;
            }

            wgpu::CurrentSurfaceTexture::Validation => {
                eprintln!("Surface validation error");
                return;
            }
        };

        let view = frame.texture.create_view(
            &wgpu::TextureViewDescriptor::default(),
        );

        let mut encoder = self.device.create_command_encoder(
            &wgpu::CommandEncoderDescriptor {
                label: Some("SIMP Engine Render Encoder"),
            },
        );

        {
            let mut render_pass = encoder.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("SIMP Engine 3D Render Pass"),

                    color_attachments: &[
                        Some(wgpu::RenderPassColorAttachment {
                            view: &view,
                            depth_slice: None,
                            resolve_target: None,

                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(
                                    wgpu::Color {
                                        r: 0.04,
                                        g: 0.04,
                                        b: 0.06,
                                        a: 1.0,
                                    },
                                ),

                                store: wgpu::StoreOp::Store,
                            },
                        }),
                    ],

                    depth_stencil_attachment: Some(
                        wgpu::RenderPassDepthStencilAttachment {
                            view: &self.depth_view,

                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Clear(1.0),
                                store: wgpu::StoreOp::Store,
                            }),

                            stencil_ops: None,
                        },
                    ),

                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                },
            );

            render_pass.set_pipeline(&self.render_pipeline);

            render_pass.set_bind_group(
                0,
                &self.camera_bind_group,
                &[],
            );

            render_pass.set_bind_group(
                2,
                &self.light_bind_group,
                &[],
            );

            for id in &self.object_order {
                let Some(object) = self.objects.get(id) else {
                    continue;
                };

                let Some(mesh) = self.mesh_cache.get(&object.mesh_key) else {
                    continue;
                };

                render_pass.set_bind_group(
                    1,
                    &object.model_bind_group,
                    &[],
                );

                render_pass.set_bind_group(
                    3,
                    &object.material_bind_group,
                    &[],
                );

                render_pass.set_vertex_buffer(
                    0,
                    mesh.vertex_buffer.slice(..),
                );

                render_pass.set_index_buffer(
                    mesh.index_buffer.slice(..),
                    wgpu::IndexFormat::Uint16,
                );

                render_pass.draw_indexed(
                    0..mesh.index_count,
                    0,
                    0..1,
                );
            }
        }

        self.queue.submit(
            std::iter::once(encoder.finish()),
        );

        self.queue.present(frame);
    }
}
