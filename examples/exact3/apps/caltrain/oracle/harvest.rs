include!("inputs.rs");
fn main() {
    let bytes = caltrain::SOURCE.as_bytes();
    let hash = bytes
        .iter()
        .fold(0u32, |a, &b| a.wrapping_mul(16777619) ^ u32::from(b));
    println!("pub fn test_source() -> bool:\n\tvar b: FixedArray[u8, {}]=fixed_new()\n\tlet n=cal_source(which: 2, edit dst: b.as_mut_slice())\n\tvar h: u32=0\n\tfor i in 0..<n: h=(h*%16777619)^as_u32(b[i])\n\treturn n=={} and h=={}",bytes.len(),bytes.len(),hash);
    let h = caltrain::host_inputs();
    let v = h.viewport;
    assert_eq!(h.column, exact_core_plan::StyleColumn::Web);
    println!("pub fn test_inputs() -> bool:\n\treturn cal_input(0)=={} and cal_input(1)=={} and cal_input(2)=={} and cal_input(4)==1",v.width,v.height,v.font);
    let mut seed = 1902u32;
    for (i, (s, size, width)) in [
        ("", 16., 0.),
        ("é東京🌐\ne\u{301}\n", 16., 16.),
        ("Mountain View", 14., 28.),
        ("\n\n", 8., 1.),
        ("a\rb", 16., -8.),
        (" ", 0., 0.),
        ("abc", 8., f32::INFINITY),
        ("abcdef", 9.5, 19.01),
        ("no runs", 0., 20.),
        ("x", 17., f32::NAN),
        (
            "abc\ndef\n",
            f32::from_bits(0x41188889),
            f32::from_bits(0x41188888),
        ),
        ("x", f32::from_bits(1), -0.),
        ("x", -0., 0.),
        ("", f32::INFINITY, f32::NAN),
        ("x", f32::NAN, -1.0),
    ]
    .into_iter()
    .chain((0..12).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (
            "San Francisco\nSan José",
            1. + (seed % 32) as f32,
            (seed % 94) as f32,
        )
    }))
    .enumerate()
    {
        for (tag, offer) in [
            AxisOffer::Definite(width),
            AxisOffer::MinContent,
            AxisOffer::MaxContent,
        ]
        .into_iter()
        .enumerate()
        {
            let m = measure(s, size, offer, i != 8, |r| {
                caltrain::MonospacePlatform.measure(r)
            });
            let b = if i == 8 { "" } else { s }
                .bytes()
                .map(|n| format!("\\x{n:02x}"))
                .collect::<String>();
            println!("pub fn test_measure_{i}_{tag}() -> bool:\n\tvar a: FixedArray[u32, 3]=fixed_new()\n\tif not cal_measure(text: b\"{b}\", offer: {tag}, width_bits: {}, size_bits: {}, has_run: {}, edit metrics: a.as_mut_slice()): return false\n\treturn cal_equal(x: a[0],y: {}) and cal_equal(x: a[1],y: {}) and cal_equal(x: a[2],y: {})",width.to_bits(),size.to_bits(),i!=8,m.width.to_bits(),m.height.to_bits(),m.baseline.to_bits());
        }
    }
}
