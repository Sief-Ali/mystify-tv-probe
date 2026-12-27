struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0)
    );
    var uvs = array<vec2<f32>, 3>(
        vec2<f32>(0.0, 1.0),
        vec2<f32>(2.0, 1.0),
        vec2<f32>(0.0, -1.0)
    );
    var output: VertexOutput;
    output.position = vec4<f32>(positions[index], 0.0, 1.0);
    output.uv = uvs[index];
    return output;
}

fn rounded_box(point: vec2<f32>, center: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let q = abs(point - center) - half_size + vec2<f32>(radius);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let uv = input.uv;
    let base = mix(vec3<f32>(0.012, 0.020, 0.045), vec3<f32>(0.035, 0.060, 0.105), uv.y);
    let glow_a = exp(-distance(uv, vec2<f32>(0.16, 0.13)) * 3.1);
    let glow_b = exp(-distance(uv, vec2<f32>(0.84, 0.88)) * 3.7);
    var color = base + vec3<f32>(0.15, 0.12, 0.43) * glow_a * 0.62;
    color += vec3<f32>(0.02, 0.38, 0.43) * glow_b * 0.34;

    let panel = 1.0 - smoothstep(-0.004, 0.004, rounded_box(
        uv, vec2<f32>(0.5, 0.58), vec2<f32>(0.455, 0.355), 0.035
    ));
    color = mix(color, vec3<f32>(0.055, 0.083, 0.135), panel * 0.92);

    let edge_distance = abs(rounded_box(
        uv, vec2<f32>(0.5, 0.58), vec2<f32>(0.455, 0.355), 0.035
    ));
    let edge = 1.0 - smoothstep(0.001, 0.006, edge_distance);
    color += vec3<f32>(0.29, 0.38, 0.62) * edge * 0.34;

    let left_button = 1.0 - smoothstep(0.002, 0.009, rounded_box(
        uv, vec2<f32>(0.265, 0.83), vec2<f32>(0.17, 0.052), 0.018
    ));
    let right_button = 1.0 - smoothstep(0.002, 0.009, rounded_box(
        uv, vec2<f32>(0.735, 0.83), vec2<f32>(0.17, 0.052), 0.018
    ));
    color = mix(color, vec3<f32>(0.16, 0.22, 0.36), left_button * 0.96);
    color = mix(color, vec3<f32>(0.16, 0.22, 0.36), right_button * 0.96);
    return vec4<f32>(color, 1.0);
}
