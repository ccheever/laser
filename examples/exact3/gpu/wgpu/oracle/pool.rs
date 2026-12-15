// Replay the Rust harvest's oversized free-vector branch. Native unit
// tests normally stay within the pool cap, even on a large byte spike.
#[test]
fn wg_pool_spike() {
    let d = pollster::block_on(crate::WgpuDevice::new(Default::default())).unwrap();
    let target = d.raw.create_buffer(&wgpu::BufferDescriptor {
        size: 8,
        usage: wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
        label: None,
    });
    let mut buffers = crate::store::Store::new();
    buffers.insert(0, target.clone());
    let mut belt = UploadBelt::new();
    belt.free = Vec::with_capacity(9);
    belt.write(&d.queue, 0, &target, 0, &[0; 4]);
    belt.flush(&d.raw, &d.queue, &buffers);
    println!("POOL {}", belt.free.capacity());
}
