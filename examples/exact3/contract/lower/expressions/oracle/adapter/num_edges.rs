// num_debug's Shortest32 uses num_float mode 6. No live expression
// invokes that layout, so exercise its two f32 literals independently.
fn main() {
    let mut count = 0;
    for threshold in [0.0001_f32, 1e16_f32] {
        for bits in threshold.to_bits() - 1..=threshold.to_bits() + 1 {
            for sign in [0, 1 << 31] {
                let value = f32::from_bits(bits | sign);
                let expected = format!("Shortest32({value:?})");
                let mut dst = [0; 64];
                let out = cl_ffi::num_debug(&mut dst, u64::from(value.to_bits()), 1, 0, false).unwrap();
                assert_eq!(out.status, 0);
                assert_eq!(&dst[..out.end as usize], expected.as_bytes(), "{value:?}");
                count += 1;
            }
        }
    }
    println!("{count}");
}
