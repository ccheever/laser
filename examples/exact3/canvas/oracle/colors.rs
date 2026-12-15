fn colors() {
    use exact_canvas::{
        color::{self, Parsed},
        ColorSpace,
    };
    let cases = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases.txt"));
    let mut inputs = vec![
        "",
        "none",
        "currentColor",
        "#08090a",
        "transparent",
        "rebeccapurple",
        "#0000",
        "white",
        "#a45c",
        "rgb(50% 25% 99%)",
        "rgba(10,20,30,0.45)",
        "hwb(30 10% 40%)",
        "lab(50 40 -20 / .5)",
        "oklch(80% .14 45)",
        "color(display-p3 1 0 0)",
        "color(display-p3-linear 1 0 0)",
        "color(rec2100-pq 1 0 0)",
        "π",
    ];
    for line in cases.lines() {
        if line.contains("Style") || line.contains("Color") || line.contains("addColorStop") {
            inputs.extend(line.split('"').skip(1).step_by(2));
        }
    }
    for linked in [false, true] {
        if linked {
            color::link_wide();
        }
        for &s in &inputs {
            for exact in [false, true] {
                let mut answer = vec![];
                let value = if exact {
                    color::parse_exact(s)
                } else {
                    color::parse(s)
                };
                match value {
                    None => answer.push(0),
                    Some(Parsed::Current) => answer.push(3),
                    Some(Parsed::Color(c)) => {
                        answer.push(1);
                        answer.extend(doubles(&c.operands()));
                        answer.extend(c.serialize().as_bytes());
                    }
                    Some(Parsed::Wide(c, t)) => {
                        answer.push(2);
                        answer.extend(doubles(&c.operands()));
                        answer.extend(t.as_bytes());
                    }
                }
                emit(
                    "color",
                    &[vec![linked as u8, exact as u8], s.as_bytes().to_vec()].concat(),
                    &answer,
                );
            }
        }
    }
    for n in 0..=255u8 {
        let c = color::Rgba {
            r: n,
            g: 255 - n,
            b: n.wrapping_mul(17),
            a: n as f64 / 255.,
        };
        emit(
            "serialize",
            &doubles(&c.operands()),
            c.serialize().as_bytes(),
        );
    }
    for (from, to) in [(false, true), (true, false)] {
        let ctx = Context2d::new();
        ctx.set_env(exact_canvas::Env {
            p3: to,
            ..Default::default()
        });
        let mut seed = 143u32;
        for _ in 0..12 {
            let mut input = vec![if from { 2 } else { 1 }];
            for _ in 0..6 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                input.extend(seed.to_le_bytes());
            }
            let im = ImageData::new_with_u8_clamped_array_and_sh(input[1..].to_vec(), 3, None)
                .unwrap()
                .with_color_space(if from {
                    ColorSpace::DisplayP3
                } else {
                    ColorSpace::Srgb
                });
            ctx.put_image_data(&im, 0., 0.).unwrap();
            emit("convert", &input, &operands(&ctx, Op::PutImageData, 0, 10));
        }
    }
}
