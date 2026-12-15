fn words(m: FrameMetrics) -> [u32; 8] {
    [m.mean_luma,m.p5,m.p50,m.p95,m.p99,m.clipped_pct,m.left_mean_luma,m.right_mean_luma]
        .map(f32::to_bits)
}

fn sample(rgba: &[u8], w: u32, h: u32) -> FrameMetrics {
    let m = frame_metrics(rgba,w,h);
    print!("metrics {w} {h} ");
    for b in rgba { print!("{b:02x}"); }
    for v in words(m) { print!(" {v}"); }
    println!();
    m
}

fn random(n: usize) -> Vec<u8> {
    let mut state = 0x74913u32;
    (0..n).map(|_| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 24) as u8
    }).collect()
}

fn main() {
    fixture();
    for c in [[0;4],[255;4],[255,0,0,0],[255,255,254,255],[254,255,255,1],
              [255,254,255,255],[0,14,76,255],[0,41,44,255]] {
        sample(&c,1,1);
    }
    for (w,h) in [(3,1),(1,2),(2,3),(5,4),(4,5),(7,3),(10,10),(11,9)] {
        sample(&random((w*h*4) as usize),w,h);
    }
    sample(&random(13),3,1);
    for (w,h) in [(0,2),(1,0),(1,1),(u32::MAX,u32::MAX)] {
        assert!(std::panic::catch_unwind(||frame_metrics(&[1,2,3],w,h)).is_err());
        println!("invalid {w} {h}");
    }
}
