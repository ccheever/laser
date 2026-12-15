
fn exact_road_center_x(z: f32, r1: vec4f) -> f32 {
    return r1.w * sin(z * 0.015);
}

fn exact_road_elevation(x: f32, z: f32, r0: vec4f, r1: vec4f) -> f32 {
    let half_w = r0.x;
    let verge_w = r0.y;
    let rut_off = r0.z;
    let rw = max(r0.w, 0.05);
    let rut_depth = r1.x;
    let hill_amp = r1.y;
    let hf = r1.z;

    let dx = abs(x - exact_road_center_x(z, r1));
    let road_blend = smoothstep(half_w * 0.85, half_w + verge_w + 3.5, dx);
    let hills = hill_amp
        * (sin(x * hf + 0.4) * cos(z * hf * 0.85 - 0.3)
            + 0.45 * sin((x * 0.7 - z * 0.6) * hf * 1.9))
        * road_blend;
    let in_road = 1.0 - smoothstep(half_w * 0.88, half_w + 0.45, dx);
    let crown = 0.045 * (1.0 - smoothstep(0.0, half_w, dx));
    let rut_d = abs(dx - rut_off);
    let rut = -rut_depth * exp(-(rut_d * rut_d) / (rw * rw)) * in_road;
    return hills + crown + rut;
}
