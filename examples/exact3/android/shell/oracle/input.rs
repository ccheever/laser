use exact_android_shell::{
    strays_farther, Input, PadAxisSample, PadButtonSample, PadReservations, Phase, PointerSample,
};
mod portable {
    include!(concat!(env!("ASH_ABI"), "/distance.rs"));
}

pub fn emit() {
    println!("pub fn test_ash_distance() -> bool:");
    let mut delta = 0;
    let mut max_ulp = 0;
    let mut total = 0;
    let mut check = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        let expected = portable::strays_farther(o, a, b);
        assert_eq!(expected, strays_farther(o, a, b));
        for p in [a, b] {
            let x = p[0] as f64 - o[0] as f64;
            let y = p[1] as f64 - o[1] as f64;
            let (system, k) = (x.hypot(y), libm::hypot(x, y));
            if system.is_nan()!=k.is_nan() || (!system.is_nan() && system.to_bits()!=k.to_bits()) {
                delta += 1;
                max_ulp = max_ulp.max(system.to_bits().abs_diff(k.to_bits()));
            }
            total += 1;
            let kb = k.to_bits();
            if k.is_nan() {
                println!("\tif (base_hypot(x: {}, y: {})&0x7fffffffffffffff)<=0x7ff0000000000000: return false",x.to_bits(),y.to_bits());
            } else {
                println!(
                    "\tif base_hypot(x: {}, y: {})!={kb}: return false",
                    x.to_bits(),
                    y.to_bits()
                );
            }
        }
        let words = [o[0], o[1], a[0], a[1], b[0], b[1]].map(|v| (v as f64).to_bits());
        print!("\tif ash_farther(");
        for (i, word) in words.iter().enumerate() {
            if i != 0 {
                print!(", ");
            }
            print!(
                "{}: f64_from_bits({word})",
                ["ox", "oy", "ax", "ay", "bx", "by"][i]
            );
        }
        println!(")!={expected}: return false");
    };
    for (o, a, b) in [
        ([0., 0.], [12., 1. / 64.], [12.005, 0.]),
        ([0., 0.], [2e20, 0.], [1e20, 0.]),
        ([0., 0.], [0., -4e7], [4e7, 0.]),
        ([0., 0.], [31.820703 / 2.65, 0.], [31.8 / 2.65, 0.]),
        ([0., 0.], [-0.5 / 64., 0.], [0., 0.]),
        ([0., 0.], [0.5 / 64., 0.], [0., 0.]),
        ([0., 0.], [-0.51 / 64., 0.], [0., 0.]),
        ([-33554432.; 2], [33554430.; 2], [33554430., -33554432.]),
        ([33554430.; 2], [-33554432.; 2], [33554430., -33554432.]),
        ([0., 1.], [f32::NAN, 2.], [1., 1.]),
        ([f32::MAX, 0.], [-f32::MAX, 3.], [0., 0.]),
        ([0., 0.], [f32::INFINITY, 0.], [0., 0.]),
    ] {
        check(o, a, b);
        check(o, b, a);
    }
    let mut seed = 1234567u32;
    for _ in 0..16 {
        let mut p = || {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            (seed as i32) as f32 / 128.
        };
        check([p(), p()], [p(), p()], [p(), p()]);
    }
    eprintln!("hypot comparison {total} pairs, {delta} different, max {max_ulp} ULP");
    std::fs::write(
        std::path::Path::new(env!("ASH_ABI")).join("math.txt"),
        format!("{total} pairs, {delta} different, max {max_ulp} ULP"),
    )
    .unwrap();
    for (x, d) in [
        (31.820703, 2.65),
        (31.8, 2.65),
        (100., 2.),
        (-10., 4.),
        (f32::MAX, 0.5),
        (-0., 1.),
        (0., 0.),
        (f32::INFINITY, f32::INFINITY),
    ] {
        let point = PointerSample {
            id: 0,
            phase: Phase::Move,
            at_ns: 0,
            x_px: x,
            y_px: x,
            density: d,
            primary: false,
        };
        if point.points()[0].is_nan() {
            println!("\tif (ash_points(px: {}, density: {})&0x7fffffff)<=0x7f800000: return false",x.to_bits(),d.to_bits());
            continue;
        }
        println!(
            "\tif ash_points(px: {}, density: {})!={}: return false",
            x.to_bits(),
            d.to_bits(),
            point.points()[0].to_bits()
        );
    }
    println!("\treturn true");
    let mut pads = PadReservations::default();
    println!("pub fn test_ash_pad() -> bool:\n\tvar t: FixedArray[u64, 16]=fixed_new()");
    for (op, device, index, v, spare) in [
        (0, -1, 0, 1, 5),
        (0, 0, 32, 1, 4),
        (0, 19, 0, 1, 2),
        (0, 19, 0, 1, 3),
        (0, 19, 0, 1, 0),
        (0, 19, 0, 1, 1),
        (0, 19, 0, 0, 0),
        (0, 19, 0, 0, 0),
        (1, 19, 31, 1f32.to_bits(), 2),
        (0, 7, 31, 1, 3),
        (0, 2, 1, 0, 2),
        (1, 19, 31, (-0f32).to_bits(), 0),
        (1, 2, 32, 0, 2),
        (1, 7, 0, f32::NAN.to_bits(), 2),
        (1, 7, 2, f32::INFINITY.to_bits(), 2),
        (1, 7, 0, 1f32.to_bits(), 2),
        (1, 7, 5, (-0.7f32).to_bits(), 2),
        (2, 7, 0, 0, 0),
        (2, 7, 0, 0, 0),
        (2, 19, 0, 0, 0),
        (2, 2, 0, 0, 0),
    ] {
        let yes = match op {
            0 => pads.admit(
                Input::PadButton(PadButtonSample {
                    device,
                    button: index,
                    down: v != 0,
                    at_ns: 8,
                }),
                spare,
            ),
            1 => pads.admit(
                Input::PadAxis(PadAxisSample {
                    device,
                    axis: index,
                    value: f32::from_bits(v),
                    at_ns: 8,
                }),
                spare,
            ),
            _ => pads.remove(device),
        };
        println!("\tif ash_pad(edit t: t.as_mut_slice(), op: {op}, device: {device}, index: {index}, value: {v}, spare: {spare})!={}: return false",yes as u8);
        println!(
            "\tif t[0]!={} or t[1]!={}: return false",
            pads.devices().count(),
            pads.count()
        );
        for (j, d) in pads.devices().enumerate() {
            println!("\tif t[{}]!={d}: return false", 2 + j * 2);
        }
    }
    println!("\treturn true");
}
