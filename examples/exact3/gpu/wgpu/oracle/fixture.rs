#[path = "../../measurements/quad_recording.rs"]
mod recording;
fn main() {
    let dir = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    std::fs::write(
        dir.join("wgpu.frame"),
        exact_gpu_device::encode(&recording::quad_frame()),
    )
    .unwrap();
}
