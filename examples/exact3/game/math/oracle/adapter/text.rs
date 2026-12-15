// Materialize static shader strings before rustc needs the constants.
include!(concat!(env!("O"), "/native/math.rs"));
fn main() {
    let mut pool = Vec::new();
    let mut spans = Vec::new();
    for (name, write) in [
        ("mix", ffi::gm_mix_text as fn(&mut [u8]) -> _),
        ("sampling", ffi::gm_sampling_text),
        ("ramp", ffi::gm_ramp_text),
        ("pose", ffi::gm_pose_text),
    ] {
        let mut b = [0; 16384];
        let r = write(&mut b).unwrap();
        assert_eq!(r.status, 0);
        std::fs::write(format!("{name}.wgsl"), &b[..r.size as usize]).unwrap();
        spans.push(pool.len() as u32);
        pool.extend_from_slice(&b[..r.size as usize]);
        spans.push(pool.len() as u32);
    }
    let mut text = vec![0; pool.len()];
    let result = ffi::gm_shader_text(&pool, &spans[..4], &mut text).unwrap();
    assert_eq!(result.status, 0);
    std::fs::write("track.wgsl", &text[..result.size as usize]).unwrap();
}
