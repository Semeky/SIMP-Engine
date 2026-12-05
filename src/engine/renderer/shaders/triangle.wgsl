
struct CameraUniform {
    view_projection: mat4x4<f32>,
};

struct ModelUniform {
    model: mat4x4<f32>,
    normal_matrix: mat4x4<f32>,
};

struct LightUniform {
    direction: vec4<f32>,
    color: vec4<f32>,
    camera_position: vec4<f32>,
    parameters: vec4<f32>,
};

struct MaterialUniform {
    albedo: vec4<f32>,
    parameters: vec4<f32>,
};

// ------------------------------------------------------------
// BIND GROUPS
// ------------------------------------------------------------

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(1) @binding(0)
var<uniform> model: ModelUniform;

@group(2) @binding(0)
var<uniform> light: LightUniform;

@group(3) @binding(0)
var<uniform> material: MaterialUniform;

@group(3) @binding(1)
var material_texture: texture_2d<f32>;

@group(3) @binding(2)
var material_sampler: sampler;

// ------------------------------------------------------------
// VERTEX INPUT
// ------------------------------------------------------------

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

// ------------------------------------------------------------
// VERTEX OUTPUT
// ------------------------------------------------------------

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,

    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

// ------------------------------------------------------------
// VERTEX SHADER
// ------------------------------------------------------------

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;

    let world_position =
        model.model * vec4<f32>(input.position, 1.0);

    let world_normal =
        model.normal_matrix * vec4<f32>(input.normal, 0.0);

    output.clip_position =
        camera.view_projection * world_position;

    output.world_position = world_position.xyz;

    output.world_normal = normalize(world_normal.xyz);

    output.uv = input.uv;

    return output;
}

// ------------------------------------------------------------
// FRAGMENT SHADER
// ------------------------------------------------------------

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // --------------------------------------------------------
    // TEXTURE
    // --------------------------------------------------------

    let texture_color = textureSample(
        material_texture,
        material_sampler,
        input.uv
    ).rgb;

    let albedo = texture_color * material.albedo.rgb;

    // --------------------------------------------------------
    // NORMAL
    // --------------------------------------------------------

    let normal = normalize(input.world_normal);

    // --------------------------------------------------------
    // LIGHT DIRECTION
    // --------------------------------------------------------

    let light_direction = normalize(-light.direction.xyz);

    // --------------------------------------------------------
    // VIEW DIRECTION
    // --------------------------------------------------------

    let view_direction = normalize(
        light.camera_position.xyz - input.world_position
    );

    // --------------------------------------------------------
    // DIFFUSE LIGHTING
    // --------------------------------------------------------

    let diffuse_factor = max(
        dot(normal, light_direction),
        0.0
    );

    let ambient_strength = light.parameters.x;

    let specular_strength = material.parameters.x;

    let shininess = max(material.parameters.y, 1.0);

    let diffuse_strength = light.parameters.w;

    let ambient = albedo * ambient_strength;

    let diffuse =
        albedo
        * light.color.rgb
        * diffuse_factor
        * diffuse_strength;

    // --------------------------------------------------------
    // BLINN-PHONG SPECULAR
    // --------------------------------------------------------

    let halfway_direction = normalize(
        light_direction + view_direction
    );

    let specular_factor = pow(
        max(dot(normal, halfway_direction), 0.0),
        shininess
    );

    let specular =
        light.color.rgb
        * specular_factor
        * specular_strength
        * light.parameters.y;

    // --------------------------------------------------------
    // FINAL COLOR
    // --------------------------------------------------------

    let final_color = ambient + diffuse + specular;

    return vec4<f32>(final_color, material.albedo.a);
}
