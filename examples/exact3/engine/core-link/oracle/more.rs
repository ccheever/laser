pub fn cases() {
    for id in (0..=90).chain([255, 65535]) {
        println!(
            "{}",
            serde_json::json!(["box_supports", id, probes::box_supports(id)])
        );
    }
    for sample in [
        vec![],
        vec![None],
        vec![Some(0.), Some(0.)],
        vec![Some(1.), None],
        vec![Some(-0.)],
        vec![Some(0.)],
        vec![Some(64.)],
        vec![Some(64.00001)],
        vec![Some(-0.05)],
        vec![Some(f32::INFINITY)],
        vec![Some(f32::NAN)],
        vec![Some(f32::from_bits(1))],
        vec![Some(f32::from_bits(0x42800001))],
    ] {
        let first = sample.first().copied().flatten();
        println!(
            "{}",
            serde_json::json!([
                "blur",
                sample.len(),
                first.is_some(),
                first.unwrap_or(0.).to_bits(),
                probes::blur(&sample).map(f32::to_bits)
            ])
        );
    }
    for code in [
        vec![],
        vec![40],
        vec![39, 40],
        vec![39, 39, 40],
        vec![39],
        vec![29],
        vec![29, 5, 0, 0, 0, 40],
        vec![29, 0, 0, 0, 0, 40],
        vec![29, 7, 0, 0, 0, 3, 40, 39, 40],
        vec![255, 40],
        vec![1, 40],
    ] {
        for i in 0..=code.len() + 1 {
            println!(
                "{}",
                serde_json::json!(["returns", code, i, probes::returns(&code, i)])
            );
        }
    }
}
