use crate::window::original_url_named;
use std::hint::black_box;

mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

#[test]
fn ah_generated() {
    let path = std::env::var("AH_RESULTS").unwrap();
    let mut dst = [0; 65];
    if std::env::var("AH_MODE").unwrap() == "bench" {
        let out = crate::window::timing::measure();
        std::fs::write(path, out).unwrap();
        return;
    }
    let mut seed = 0x5da38af3u32;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut counts = [0usize; 3];
    let alphabet = b"ABCDEFHZabxyz0129+.-";
    let mut s = String::new();
    let trials=1000000;
    for i in 0..trials {
        s.clear();
        for _ in 0..random() % 8 {
            s.push((random() % 33) as u8 as char);
        }
        let n = match random() % 8 {
            0 => 0,
            1 => 1,
            2 => 63,
            3 => 64,
            4 => 65,
            _ => random() % 150,
        };
        for _ in 0..n {
            s.push(alphabet[random() % alphabet.len()] as char);
        }
        match random() % 10 {
            0 => s.push(char::from_u32((random() % 0x110000) as u32).unwrap_or('𐀀')),
            1 => s.push((random() % 128) as u8 as char),
            2 => s.push_str("/?x"),
            3 => s.push(' '),
            _ => {}
        }
        if random() % 6 != 0 {
            s.push_str(":private");
        }
        let want = original_url_named(&s);
        let b = s.as_bytes();
        let split = random() % (b.len() + 1);
        let state = k::ah_window_url_named(&b[..split], 0, false, &mut dst).unwrap();
        let got = k::ah_window_url_named(&b[split..], state, true, &mut dst).unwrap();
        assert_eq!(
            &dst[..(got - 256) as usize],
            want.as_bytes(),
            "{i} {split} {s:?}"
        );
        let single = k::ah_window_url_named(b, 0, true, &mut dst).unwrap();
        assert_eq!(
            &dst[..(single - 256) as usize],
            want.as_bytes(),
            "{i} {s:?}"
        );
        counts[if want.ends_with(':') {
            0
        } else if want.contains("longer") {
            1
        } else {
            2
        }] += 1;
    }
    assert!(counts.iter().all(|n| *n > 0));
    std::fs::write(
        path,
        format!("scheme {} {} {} {}\n{}", counts.iter().sum::<usize>(), counts[0], counts[1], counts[2], crate::window::float_probe::generated(trials)),
    )
    .unwrap();
}

#[test]
fn ah_target_max() {
    for a in [0.0_f32, -0.] {
        for b in [0.0_f32, -0.] {
            let mut y = [0; 9];
            let mut x = [0; 10];
            x[0] = 1.0f32.to_bits();
            x[1] = x[0];
            x[5] = a.to_bits();
            x[7] = b.to_bits();
            x[9] = (cfg!(target_arch = "aarch64") as u32) << 1;
            assert_eq!(k::ah_window_resize_window(&x, &mut y).unwrap(), 1);
            assert_eq!(y[7], black_box(a).max(black_box(b)).to_bits());
        }
    }
}
