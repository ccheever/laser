use exact_game_core::data::{self, Replaced};
include!("shader_body.rs");
pub fn harvest() {
    let mut src = crate::text::shader!("lit.wgsl").to_owned();
    material_text(&mut src);
    text(&mut src);
    let mut dst=src.clone();
    socket_text::<true>(&mut dst);
    let mut out=Vec::new();
    for s in [src.as_str(),crate::text::shader!("sockets.wgsl"),dst.as_str()] {
        out.extend((s.len() as u32).to_le_bytes());
        out.extend(s.as_bytes());
    }
    std::fs::write("shader.bin",out).unwrap();
    let mut output = vec![0; 4];
    for bytes in [vec![1, 3, 4, 5], vec![8, 41, 99], vec![0, 199, 255, 11, 0, 1]] {
        let frame = exact_gpu_device::encode(&exact_gpu_device::Frame {
            commands: vec![],
            bytes,
        });
        output.extend((frame.len() as u32).to_le_bytes());
        output.extend(frame);
    }
    let size = output.len() as u32 - 4;
    output[..4].copy_from_slice(&size.to_le_bytes());
    std::fs::write("frames.bin",output).unwrap();
}
