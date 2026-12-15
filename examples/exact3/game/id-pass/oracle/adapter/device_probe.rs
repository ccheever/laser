// Run only when the original test reports success without reaching K.
fn main() {
    let device = pollster::block_on(exact_gpu_wgpu::WgpuDevice::new(
        exact_gpu_device::Capabilities::default(),
    ));
    match device {
        Ok(_) => println!("DEVICE_AVAILABLE"),
        Err(_) => println!("DEVICE_UNAVAILABLE"),
    }
}
