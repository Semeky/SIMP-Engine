use std::mem::size_of;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;
use winit::{
    dpi::PhysicalSize,
    event::WindowEvent,
    window::Window,
};

use crate::engine::{
    editor::Editor,
    renderer::camera::Camera,
    scene::{GameObject, Scene},
};

use crate::engine::scene::mesh::MeshVertex;

// ------------------------------------------------------------
// VERTEX
// ------------------------------------------------------------

impl MeshVertex {
    const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];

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

// ------------------------------------------------------------
// GPU OBJECT
// ------------------------------------------------------------

struct GpuObject {
    name: String,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
    _model_buffer: wgpu::Buffer,
    model_bind_group: wgpu::BindGroup,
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

    camera: Camera,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,

    _light_buffer: wgpu::Buffer,
    light_bind_group: wgpu::BindGroup,

    objects: Vec<GpuObject>,

    _depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,

    // Separate texture for the editor viewport.
    _viewport_texture: wgpu::Texture,
    viewport_view: wgpu::TextureView,
    viewport_texture_id: egui::TextureId,

    // EGUI
    egui_context: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
    editor: Editor,
}

impl GpuRenderer {
    // --------------------------------------------------------
    // INITIALIZATION
    // --------------------------------------------------------

    pub async fn new(window: Arc<Window>) -> Self {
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

        // Camera
        let camera = Camera::new(
            config.width as f32 / config.height as f32,
        );

        let camera_uniform = CameraUniform {
            view_projection: camera
                .view_projection_matrix()
                .to_cols_array_2d(),
        };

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

        // Model layout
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

        // Directional light
        let light_uniform = LightUniform {
            direction: [-0.5, -1.0, -0.4, 0.0],
            color: [1.0, 1.0, 1.0, 1.0],
            camera_position: [
                camera.position.x,
                camera.position.y,
                camera.position.z,
                1.0,
            ],
            parameters: [0.18, 0.45, 32.0, 1.0],
        };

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

        // Shader
        let shader = device.create_shader_module(
            wgpu::ShaderModuleDescriptor {
                label: Some("SIMP Engine Lighting Shader"),
                source: wgpu::ShaderSource::Wgsl(
                    include_str!("shaders/triangle.wgsl").into(),
                ),
            },
        );

        // Pipeline layout
        let pipeline_layout = device.create_pipeline_layout(
            &wgpu::PipelineLayoutDescriptor {
                label: Some("SIMP Engine Pipeline Layout"),
                bind_group_layouts: &[
                    Some(&camera_layout),
                    Some(&model_layout),
                    Some(&light_layout),
                ],
                immediate_size: 0,
            },
        );

        // Render pipeline.
        // This pipeline renders into the offscreen viewport texture.
        let render_pipeline = device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: Some("SIMP Engine Lighting Pipeline"),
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
                            format: wgpu::TextureFormat::Rgba8Unorm,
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

        // Scene
        let scene = Scene::demo_scene();

        let objects = Self::upload_scene(
            &device,
            &model_layout,
            &scene,
        );

        let (depth_texture, depth_view) =
            Self::create_depth_texture(&device, &config);

        // Create viewport render target.
        let (viewport_texture, viewport_view) =
            Self::create_viewport_texture(
                &device,
                config.width,
                config.height,
            );

        // Egui initialization
        let egui_context = egui::Context::default();

        // Load a font with Cyrillic support.
        let mut fonts = egui::FontDefinitions::default();

        fonts.font_data.insert(
            "arial".to_owned(),
            Arc::new(egui::FontData::from_static(
                include_bytes!("../../../assets/fonts/arial.ttf"),
            )),
        );

        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "arial".to_owned());

        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "arial".to_owned());

        egui_context.set_fonts(fonts);

        let egui_state = egui_winit::State::new(
            egui_context.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            None,
            Some(device.limits().max_texture_dimension_2d as usize),
        );

        let mut egui_renderer = egui_wgpu::Renderer::new(
            &device,
            config.format,
            egui_wgpu::RendererOptions::default(),
        );

        // Register the viewport texture so egui can display it.
        let viewport_texture_id = egui_renderer.register_native_texture(
            &device,
            &viewport_view,
            wgpu::FilterMode::Linear,
        );

        let mut editor = Editor::new();
        editor.set_viewport_texture(viewport_texture_id);

        println!("Scene loaded: {} objects", scene.objects.len());
        println!("Phong lighting initialized!");
        println!("SIMP Engine Editor initialized!");

        Self {
            surface,
            device,
            queue,
            config,
            render_pipeline,
            camera,
            camera_buffer,
            camera_bind_group,
            _light_buffer: light_buffer,
            light_bind_group,
            objects,
            _depth_texture: depth_texture,
            depth_view,
            _viewport_texture: viewport_texture,
            viewport_view,
            viewport_texture_id,
            egui_context,
            egui_state,
            egui_renderer,
            editor,
        }
    }

    // --------------------------------------------------------
    // SCENE UPLOAD
    // --------------------------------------------------------

    fn upload_scene(
        device: &wgpu::Device,
        model_layout: &wgpu::BindGroupLayout,
        scene: &Scene,
    ) -> Vec<GpuObject> {
        scene.objects
            .iter()
            .map(|object| {
                Self::upload_object(device, model_layout, object)
            })
            .collect()
    }

    fn upload_object(
        device: &wgpu::Device,
        model_layout: &wgpu::BindGroupLayout,
        object: &GameObject,
    ) -> GpuObject {
        let vertex_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Object Vertex Buffer"),
                contents: bytemuck::cast_slice(&object.mesh.vertices),
                usage: wgpu::BufferUsages::VERTEX,
            },
        );

        let index_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Object Index Buffer"),
                contents: bytemuck::cast_slice(&object.mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            },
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

        GpuObject {
            name: object.name.clone(),
            vertex_buffer,
            index_buffer,
            index_count: object.mesh.indices.len() as u32,
            _model_buffer: model_buffer,
            model_bind_group,
        }
    }

    // --------------------------------------------------------
    // VIEWPORT TEXTURE
    // --------------------------------------------------------

    fn create_viewport_texture(
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(
            &wgpu::TextureDescriptor {
                label: Some("SIMP Viewport Texture"),
                size: wgpu::Extent3d {
                    width: width.max(1),
                    height: height.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
        );

        let view = texture.create_view(
            &wgpu::TextureViewDescriptor::default(),
        );

        (texture, view)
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
    // WINDOW EVENTS
    // --------------------------------------------------------

    pub fn handle_window_event(
        &mut self,
        window: &Window,
        event: &WindowEvent,
    ) {
        let response = self.egui_state.on_window_event(window, event);

        if response.repaint {
            window.request_redraw();
        }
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

        self.camera.resize(
            new_size.width,
            new_size.height,
        );

        let camera_uniform = CameraUniform {
            view_projection: self.camera
                .view_projection_matrix()
                .to_cols_array_2d(),
        };

        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&camera_uniform),
        );

        let (depth_texture, depth_view) =
            Self::create_depth_texture(&self.device, &self.config);

        self._depth_texture = depth_texture;
        self.depth_view = depth_view;

        // Recreate viewport texture after window resize.
        let (viewport_texture, viewport_view) =
            Self::create_viewport_texture(
                &self.device,
                self.config.width,
                self.config.height,
            );

        self.egui_renderer.update_egui_texture_from_wgpu_texture(
            &self.device,
            &viewport_view,
            wgpu::FilterMode::Linear,
            self.viewport_texture_id,
        );

        self._viewport_texture = viewport_texture;
        self.viewport_view = viewport_view;
    }

    // --------------------------------------------------------
    // RENDER
    // --------------------------------------------------------

    pub fn render(&mut self, window: &Window) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,

            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
                self.surface.configure(&self.device, &self.config);
                frame
            }

            wgpu::CurrentSurfaceTexture::Outdated
            | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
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

        // Egui input
        let raw_input = self.egui_state.take_egui_input(window);

        let object_names: Vec<String> = self.objects
            .iter()
            .map(|object| object.name.clone())
            .collect();

        let mut output = self.egui_context.run_ui(
            raw_input,
            |ui| {
                self.editor.ui(ui, &object_names);
            },
        );

        self.egui_state.handle_platform_output(
            window,
            output.platform_output,
        );

        // Upload egui textures.
        for (id, deltas) in output.textures_delta.set.drain() {
            for delta in &deltas {
                self.egui_renderer.update_texture(
                    &self.device,
                    &self.queue,
                    id,
                    delta,
                );
            }
        }

        let paint_jobs = self.egui_context.tessellate(
            output.shapes,
            output.pixels_per_point,
        );

        let screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [
                self.config.width,
                self.config.height,
            ],
            pixels_per_point: output.pixels_per_point,
        };

        let mut encoder = self.device.create_command_encoder(
            &wgpu::CommandEncoderDescriptor {
                label: Some("SIMP Engine Render Encoder"),
            },
        );

        let user_command_buffers = self.egui_renderer.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &paint_jobs,
            &screen_descriptor,
        );

        // 3D scene pass: render into the separate viewport texture.
        {
            let mut render_pass = encoder.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("3D Scene Render Pass"),

                    color_attachments: &[
                        Some(wgpu::RenderPassColorAttachment {
                            view: &self.viewport_view,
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

            for object in &self.objects {
                render_pass.set_bind_group(
                    1,
                    &object.model_bind_group,
                    &[],
                );

                render_pass.set_vertex_buffer(
                    0,
                    object.vertex_buffer.slice(..),
                );

                render_pass.set_index_buffer(
                    object.index_buffer.slice(..),
                    wgpu::IndexFormat::Uint16,
                );

                render_pass.draw_indexed(
                    0..object.index_count,
                    0,
                    0..1,
                );
            }
        }

        // Egui interface pass: render the editor onto the window surface.
        {
            let render_pass = encoder.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("Egui Render Pass"),

                    color_attachments: &[
                        Some(wgpu::RenderPassColorAttachment {
                            view: &view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(
                                    wgpu::Color {
                                        r: 0.025,
                                        g: 0.025,
                                        b: 0.035,
                                        a: 1.0,
                                    },
                                ),
                                store: wgpu::StoreOp::Store,
                            },
                        }),
                    ],

                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                },
            );

            self.egui_renderer.render(
                &mut render_pass.forget_lifetime(),
                &paint_jobs,
                &screen_descriptor,
            );
        }

        // Submit GPU commands.
        let command_buffer = encoder.finish();

        self.queue.submit(
            user_command_buffers
                .into_iter()
                .chain(std::iter::once(command_buffer)),
        );

        // Free egui textures after painting.
        for id in output.textures_delta.free.drain() {
            self.egui_renderer.free_texture(&id);
        }

        self.queue.present(frame);
    }
}