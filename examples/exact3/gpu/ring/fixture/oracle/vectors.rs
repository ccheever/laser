use exact_gpu_device::*;
use exact_gpu_ring_fixture::*;
fn bytes(b: &[u8]) -> String {
    b.iter().map(|v| format!("\\x{v:02x}")).collect()
}
fn main() {
    let mut g = 19u32;
    for (i, (kind, k)) in [(2, 0), (3, 0), (3, 17), (7, 0)].into_iter().enumerate() {
        g = g.wrapping_mul(1664525).wrapping_add(1013904223);
        let b = encode(&case(g, kind, k));
        println!(
            "pub fn test_case_{i}() -> bool:\n\tvar d: FixedArray[u8, {}]=fixed_new()\n\tlet n=rf_case(g: {g}, kind: {kind}, k: {k}, edit dst: d.as_mut_slice())\n\treturn n=={} and d.as_slice().eq_at(0, b\"{}\")",
            b.len(),
            b.len(),
            bytes(&b)
        );
    }
}
