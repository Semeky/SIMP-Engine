
struct CameraUniform {
    view_projection: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;


struct ModelUniform {
    model: mat4x4<f32>,
    normal_matrix: mat4x4<f32>,
};

@group(1) @binding(0)
var<uniform> object_model: ModelUniform;


struct LightUniform {
    direction: vec4<f32>,
    color: vec4<f32>,
    camera_position: vec4<f32>,
    parameters: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> lighting: LightUniform;


struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
};


@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;

    let world_position =
        object_model.model * vec4<f32>(input.position, 1.0);

    let world_normal =
        object_model.normal_matrix * vec4<f32>(input.normal, 0.0);

    output.clip_position =
        camera.view_projection * world_position;

    output.world_position = world_position.xyz;
    output.normal = normalize(world_normal.xyz);

    return output;
}


@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let normal = normalize(input.normal);

    // Направление от поверхности к источнику света
    let light_direction = normalize(-lighting.direction.xyz);

    // Направление от поверхности к камере
    let view_direction = normalize(
        lighting.camera_position.xyz - input.world_position
    );

    // Направление отражённого света
    let reflect_direction = reflect(-light_direction, normal);

    // Базовый цвет материала
    let albedo = vec3<f32>(0.2, 0.7, 1.0);

    // Ambient
    let ambient = albedo
        * lighting.color.rgb
        * lighting.parameters.x;

    // Diffuse
    let diffuse_factor = max(
        dot(normal, light_direction),
        0.0
    );

    let diffuse = albedo
        * lighting.color.rgb
        * diffuse_factor
        * lighting.parameters.w;

    // Specular
    let specular_factor = pow(
        max(dot(view_direction, reflect_direction), 0.0),
        lighting.parameters.z
    );

    let specular = lighting.color.rgb
        * specular_factor
        * lighting.parameters.y
        * lighting.parameters.w;

    let final_color = ambient + diffuse + specular;

    return vec4<f32>(final_color, 1.0);
}
