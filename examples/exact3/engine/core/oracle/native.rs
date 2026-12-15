// Check the emitted Rust bindings independently of the embedded K tests.
mod k {
    include!(env!("CORE_BINDINGS"));
}
fn main() {
    let text = std::fs::read_to_string("bounds.txt").unwrap();
    for row in text.lines() {
        let v: Vec<u32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
        assert_eq!(
            k::core_window_bounds(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]),
            Ok(v[8])
        );
    }
    let bytes = std::fs::read("traces.bin").unwrap();
    let mut parts = bytes
        .chunks_exact(4)
        .map(|p| u32::from_le_bytes(p.try_into().unwrap()));
    let mut steps = 0;
    let mut words = 0;
    while let Some(n) = parts.next() {
        let size = parts.next().unwrap() as usize;
        let ops: Vec<_> = parts.by_ref().take(n as usize).collect();
        let mut got = vec![u64::MAX; size + 1];
        assert_eq!(k::core_window_trace(&ops, &mut got), Ok(size as u32));
        assert_eq!(got[size], u64::MAX);
        for x in &got[..size] {
            let lo = u64::from(parts.next().unwrap());
            let hi = u64::from(parts.next().unwrap());
            assert_eq!(*x, lo | (hi << 32));
        }
        steps += (n - 4) / 6;
        words += size;
    }
    println!(
        "native bounds {}\nnative viewport {steps} steps, {words} words",
        text.lines().count()
    );
    let held = std::fs::read("held.bin").unwrap();
    for v in held.chunks_exact(16) {
        let bits = u64::from_le_bytes(v[..8].try_into().unwrap());
        assert_eq!(k::core_held_bits(bits).unwrap().to_le_bytes(), v[8..]);
    }
    println!("native held {}", held.len() / 16);
}
