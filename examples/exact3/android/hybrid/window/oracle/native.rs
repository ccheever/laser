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
        let mut out = String::new();
        let urls = ["\tHtTpS:private", "1error:/", "test-3.4+ab:path", "ß:"];
        for i in 0..10 {
            for j in 0..3 {
                let arm = ["rust", "abi", "adapter"][(i + j) % 3];
                let t = std::time::Instant::now();
                let mut count = 0;
                for u in urls.iter().cycle().take(200000) {
                    let s = black_box(*u);
                    if arm == "rust" {
                        count += black_box(original_url_named(s)).len();
                        continue;
                    }
                    let n = (k::ah_window_url_named(s.as_bytes(), 0, true, &mut dst).unwrap() - 256)
                        as usize;
                    count += if arm == "abi" {
                        black_box(&dst[..n]).len()
                    } else {
                        black_box(String::from_utf8(dst[..n].to_vec()).unwrap()).len()
                    };
                }
                let ns = t.elapsed().as_nanos();
                assert_eq!(
                    count,
                    urls.iter()
                        .map(|u| original_url_named(u).len())
                        .sum::<usize>()
                        * 50000
                );
                if i > 0 {
                    out += &format!("{i} {arm} {ns} {count}\n");
                }
            }
        }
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
    for i in 0..1000000 {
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
        format!("scheme 1000000 {} {} {}\n", counts[0], counts[1], counts[2]),
    )
    .unwrap();
}
