// Round 2 F1. Use overlapping views so that the fixture is small. Validate
// every returned item against its input before dropping each large result.
use exact_module_receipts as port;
use rust_ref as stock;
use serde_json::json;
use std::time::Instant;

fn main() {
    let full = std::env::var("EXACT3_LARGE_SCAN").as_deref() == Ok("1");
    let count = 1450;
    let width = if full { 1 << 20 } else { 4096 };
    let mut seed = 0xd97c184b_u64;
    let mut buf = (0..width + count)
        .map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            b'a' + ((seed >> 32) % 26) as u8
        })
        .collect::<Vec<_>>();
    let pattern = b"L0InterpreterFixtureEdgeAdapterAgentClip";
    for i in (2048..width).step_by(65536) {
        buf[i..i + pattern.len()].copy_from_slice(pattern);
    }
    let backing = std::str::from_utf8(&buf).unwrap();
    let symbols: Vec<_> = (0..count).map(|i| &backing[i..i + width]).collect();
    macro_rules! trial {
        ($m:ident) => {{
            let start = Instant::now();
            let leaks = $m::scan_release_artifacts(&symbols, &[]).unwrap_err();
            let elapsed = start.elapsed().as_millis();
            assert_eq!(leaks.len(), count * 3);
            let mut bytes = 0u64;
            let mut labels = Vec::new();
            for (i, leak) in leaks.into_iter().enumerate() {
                assert!(leak.item == symbols[i / 3], "wrong item at leak {i}");
                bytes += (leak.kind.len() + leak.item.len() + leak.fix.len()) as u64;
                labels.push((leak.kind, leak.fix));
            }
            eprintln!("{}: {bytes} bytes in {elapsed} ms", stringify!($m));
            (labels, bytes, elapsed)
        }};
    }
    let (expected, size, rust_ms) = trial!(stock);
    let (actual, n, adapter_ms) = trial!(port);
    assert_eq!(expected, actual);
    assert_eq!(n, size);
    assert_eq!(n > u64::from(u32::MAX), full);
    println!(
        "{}",
        json!({"symbols":symbols.len(),"item_bytes":width,"leaks":actual.len(),
        "answer_bytes":n,"rust_ms":rust_ms,"adapter_ms":adapter_ms,"full":full})
    );
}
