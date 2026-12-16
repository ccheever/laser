fn part_cases() {
    // Stream one logical input through the real ABI without materializing
    // a multi-gigabyte String. The final byte lies outside the u32 range.
    let block = vec![b'x'; PART];
    let total = (1u64 << 32) + 1;
    let mut at = 0;
    while at < total {
        let len = (total - at).min(PART as u64);
        let next = ffi::cli_fe_part(at, total, &block[..len as usize]).unwrap();
        assert_eq!(next as u64, at + len);
        at = next as u64;
    }
    println!("{at} bytes streamed in bounded loans");
    let mut seed = 0x881221u32;
    let mut draw = |max: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 8) as usize) % max
    };
    let keys = ["", "b", "a", "\0", "x", "Ω", "x\0", "x☃", "same", "\n"];
    let mut bytes = [0; 24];
    const CASES: usize = 1_000_000;
    for i in 0..CASES {
        let n = draw(10);
        let mut expected = (0..n)
            .map(|_| (keys[draw(keys.len())], keys[draw(keys.len())]))
            .collect::<Vec<_>>();
        let reverse = draw(2) != 0;
        let actual = ordered(expected.clone(), reverse, |(x, y)| {
            (x.as_bytes(), y.as_bytes())
        });
        expected.sort();
        if reverse {
            expected.reverse();
        }
        assert_eq!(expected, actual, "case {i} descending={reverse}");
        let rank = draw(20) as u64;
        let name = keys[draw(keys.len())];
        let pin = keys[draw(keys.len())];
        let action = if name == pin {
            0
        } else if rank < 15 {
            1
        } else {
            2
        };
        assert_eq!(
            ffi::cli_fe_prune(rank, name.as_bytes(), pin.as_bytes()).unwrap(),
            action,
            "{rank} {name:?} {pin:?}"
        );
        let at = [
            0,
            1,
            u32::MAX as u64 - 1,
            1 << 32,
            (1 << 32) + 4,
            i64::MAX as u64 - 8,
        ][draw(6)];
        let total = at + draw(20) as u64;
        let size = draw(25);
        for b in &mut bytes[..size] {
            *b = draw(256) as u8;
        }
        let text = if draw(2) == 0 {
            keys[draw(keys.len())].as_bytes()
        } else {
            &bytes[..size]
        };
        let end = at + text.len() as u64;
        let want = if end <= total && total <= i64::MAX as u64 && std::str::from_utf8(text).is_ok()
        {
            end as i64
        } else {
            -2
        };
        assert_eq!(
            ffi::cli_fe_part(at, total, text).unwrap(),
            want,
            "{at} {total} {text:?}"
        );
    }
    println!(
        "{CASES} orders, retention decisions and UTF-8 windows including offsets crossing 2^32"
    );
}

fn parts_bench() {
    use std::{hint::black_box, time::Instant};
    let dir = std::env::temp_dir().join(format!("chunk-bench-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    let prefix = "é".repeat(PART + 1);
    for name in ["sub/x.json", "sub\\x.json", "large.json", "a.JSON"] {
        std::fs::write(dir.join(name), prefix.clone() + name).unwrap();
    }
    let a = reference_source(&dir).unwrap();
    let b = read_source(&dir).unwrap();
    assert!(a == b);
    let capacity = |v: &Vec<(String, String)>| {
        v.capacity() * size_of::<(String, String)>()
            + v.iter()
                .map(|(x, y)| x.capacity() + y.capacity())
                .sum::<usize>()
    };
    let (a, b) = (capacity(&a), capacity(&b));
    println!("capacity parts {a} {b} {a} {b}");
    for round in 0..15 {
        for arm in [round % 2, 1 - round % 2, 2] {
            let read = if arm == 1 {
                read_source
            } else {
                reference_source
            };
            let start = Instant::now();
            let rows = black_box(read(black_box(&dir)).unwrap());
            println!(
                "parts {round} {} {} {}",
                ["rust", "k", "control"][arm],
                start.elapsed().as_nanos(),
                rows.len()
            );
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}
