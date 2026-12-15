// Every angle used by the bounded state layout. Emit exact libm words,
// keeping the independent host comparison out of the portable vectors.
fn main() {
    let mut differences = [0u32; 2];
    let mut max_ulp = [0u64; 2];
    let mut rounded = [0u32; 2];
    let mut cases = 0;
    let mut rows = String::new();
    for n in 1..=64 {
        let mut data = String::new();
        for i in 0..n {
            let angle =
                -std::f64::consts::FRAC_PI_2 + (i as f64 / n as f64) * std::f64::consts::TAU;
            let reference = [libm::sin(angle), libm::cos(angle)];
            let platform = [angle.sin(), angle.cos()];
            for j in 0..2 {
                let diff = reference[j].to_bits().abs_diff(platform[j].to_bits());
                differences[j] += (diff != 0) as u32;
                max_ulp[j] = max_ulp[j].max(diff);
                rounded[j] +=
                    ((reference[j] as f32).to_bits() != (platform[j] as f32).to_bits()) as u32;
                for byte in reference[j].to_bits().to_le_bytes() {
                    data.push_str(&format!("\\x{byte:02x}"))
                }
            }
            cases += 1;
        }
        rows.push_str(&format!("pub fn test_ss_angle_{n}() -> bool:\n\treturn ss_check_angle(n: {n},expected: b\"{data}\")\n"));
    }
    // Include large internal operands where f32 rounding changes a sum.
    for (i, (w, n)) in [
        (168.0f32, 1u32),
        (10248., 64),
        (536870912., 1),
        (536870912., 1_048_577),
        (4_294_967_296., 3_355_445),
    ]
    .into_iter()
    .enumerate()
    {
        let width = 8.0f32 + (n as f32) * 160.0f32;
        let x = (w + 32.0f32 - (n as f32) * 160.0f32) * 0.5f32;
        rows.push_str(&format!("pub fn test_ss_scale_{i}() -> bool:\n\treturn f32_to_bits(ss_grid_left(w: f32_from_bits({}),count: {n}))=={} and f32_to_bits(ss_grid_width({n}))=={}\n",w.to_bits(),x.to_bits(),width.to_bits()));
    }
    std::fs::write(std::env::args().nth(1).unwrap(), rows).unwrap();
    println!("{{\"function_order\":[\"sin\",\"cos\"],\"cases_each\":{cases},\"differing\":{differences:?},\"max_ulp\":{max_ulp:?},\"after_f32\":{rounded:?}}}");
}
