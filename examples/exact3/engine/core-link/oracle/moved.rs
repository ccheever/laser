mod configure;
mod values;
fn main() {
    configure::polls();
    for side in 0..4 {
        let s = side * 4u32;
        for edits in [
            vec![],
            vec![s],
            vec![s, s | 16],
            vec![s | 16, s],
            vec![s, s | 17],
            vec![s, s | 17, s | 1],
            vec![s, 19],
            vec![s, 19, 3],
            vec![s, s | 50],
            vec![s, s | 34],
            vec![s, s | 18],
            vec![s | 32],
            vec![s | 32, s | 2],
            vec![s | 32, s | 130],
            vec![s, s | 66, 19],
            vec![s, s | 66],
            vec![s, 19, s | 2],
            vec![s, s | 50, s | 2],
            vec![s, (s ^ 4) | 17],
            vec![s | 17, s, (s ^ 4)],
            vec![s | 32, s | 2, s | 16],
            vec![s, s | 50, (s ^ 4)],
        ] {
            println!(
                "{}",
                serde_json::json!(["border", edits, probes::border_test(&edits)])
            );
        }
    }
    let ease = |tag, points| {
        println!(
            "{}",
            serde_json::json!(["easing", tag, points, probes::ease_test(tag, points)])
        )
    };
    for tag in 0..8 {
        ease(tag, [0; 4]);
    }
    for i in 0..4 {
        for v in [
            0.,
            -0.,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            f64::from_bits(1),
            f32::from_bits(1) as f64,
            -(f32::from_bits(1) as f64),
            1.,
            1.00000001,
            1.0000001,
            -1.,
            2.,
            f32::MAX as f64,
            f64::MAX,
        ] {
            let mut p = [0.2f64, 1.5, 0.9, -1.0];
            p[i] = v;
            ease(5, p.map(f64::to_bits));
        }
    }
    let mut sequences: Vec<Vec<u8>> = vec![
        vec![],
        vec![40],
        vec![2],
        vec![2, 1, 0, 0, 0],
        vec![2, 1, 0, 0, 0, 29],
        vec![2, 1, 0, 0, 0, 40, 255],
        vec![2, 1, 0, 0, 0, 3, 40],
        vec![2, 1, 0, 0, 0, 2, 2, 0, 0, 0, 40],
    ];
    for j in [9, 10, 11] {
        sequences.push(vec![2, 1, 0, 0, 0, 29, j, 0, 0, 0, 40]);
    }
    for i in 0..4 {
        sequences.push(vec![2, i, 0, 0, 0, 40, 2, 1, 0, 0, 0, 40]);
    }
    for (i, code) in sequences.iter().enumerate() {
        for &id in if i + 1 == sequences.len() {
            &[5u16, 6, 7, 8, 9, 10][..]
        } else {
            &[6][..]
        } {
            for refuse in [false, true] {
                let result = probes::padding_test(id, code, refuse);
                println!(
                    "{}",
                    serde_json::json!(["padding", id, code, refuse, result])
                );
            }
        }
    }
    for ids in [
        &[][..],
        &[0],
        &[1, 1],
        &[9, 10, 11, 0, 1, 10, 100, 2, 20, 19],
        &[
            u32::MAX,
            429496729,
            429496728,
            4294967290,
            999999999,
            1000000000,
        ],
    ] {
        for mask in 0..8 {
            let (empty, failures, pages) = (mask & 1 != 0, mask & 2 != 0, mask & 4 != 0);
            let expected = probes::fetch_test(empty, failures, pages, ids);
            println!(
                "{}",
                serde_json::json!(["fetch_link", empty, failures, pages, ids, expected])
            );
        }
    }
}
