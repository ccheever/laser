// The driver prepends the actual Pool producer from tests/mips.rs.
fn pool() -> Renderer {
    let mut renderer = Renderer::new(Capabilities::default(), 1, 1);
    renderer.add(Pool { pixels: [vec![0; 84], vec![0; 84]] });
    renderer
}

fn main() {
    let mut r = pool();
    r.layer_bound(16);
    r.write_layer_mip("model-pool", 1, 1, [0, 0, 2, 2], &[17; 16]);
    r.layer_bound(8);
    assert!(r.writing());
    let first = r.upload();
    assert!(first.bytes.ends_with(&[17; 8]));
    assert!(r.writing());
    let second = r.upload();
    assert_eq!(second.bytes, [17; 8]);
    assert!(!r.writing());
    r.layer_bound(16);
    let start = std::time::Instant::now();
    let mut digest = 0u64;
    for i in 0..2048 {
        let bytes = std::hint::black_box([i as u8; 16]);
        r.write_layer_mip("model-pool", 1, 1, [0, 0, 2, 2], &bytes);
        let frame = r.upload();
        assert_eq!(frame.bytes, bytes);
        assert_eq!(frame.commands.len(), 1);
        assert!(!r.writing());
        digest = digest.wrapping_mul(31).wrapping_add(u64::from(frame.bytes[15]));
    }
    let ns = start.elapsed().as_nanos();
    println!("{ns},{digest},{},{}", r.layer_bound_now(), r.layer_queue_capacity());
}
