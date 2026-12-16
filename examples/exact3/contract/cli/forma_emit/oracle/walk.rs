// Compare a million generated event streams at the ABI. File effects
// themselves are compared to the original read_source in the route test.
fn walk_cases() {
    let mut seed = 4331u32;
    let mut draw = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % n
    };
    let filenames = [
        "a.json",
        "a.JsOn",
        ".json",
        "x.",
        "x",
        "é.JSON",
        "x.data",
        "b\\c.json",
        "k.jsoN",
        "..json",
        "x.json.",
        "foo..json",
    ];
    let texts = ["", "{}", "\n☃", "a", "1", "false", "\0"];
    let mut state = [0u32; 32];
    let mut dirs = [0u32; 8];
    let mut data = [0u8; 512];
    for _ in 0..1_000_000 {
        let mut expected = Vec::new();
        let mut step = |k, p, name: &str, text: &str| {
            let code = ffi::cli_fe_walk(
                k,
                p,
                name.as_bytes(),
                text.as_bytes(),
                &mut state,
                &mut dirs,
                &mut data,
            )
            .unwrap();
            (code, state[1])
        };
        if draw(4) == 0 {
            let name = filenames[draw(filenames.len())];
            let text = texts[draw(texts.len())];
            let path = format!("x/y/{name}");
            assert_eq!(step(4, 0, "", ""), (2, 0));
            assert_eq!(step(6, 0, &path, text).0, 0);
            expected.push((
                Path::new(&path)
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .to_owned(),
                text.to_owned(),
            ));
        } else {
            let mut pending = vec![];
            assert_eq!(step(5, 0, "", ""), (1, 0));
            for id in 1..=draw(9) as u32 {
                let kind = draw(4) as u32;
                let name = filenames[draw(filenames.len())];
                let result = step(kind, id, name, "");
                if kind == 1 {
                    pending.push(id);
                }
                if kind >= 2
                    && Path::new(name)
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
                {
                    assert_eq!(result, (2, id));
                    let text = texts[draw(texts.len())];
                    expected.push((name.replace('\\', "/"), text.to_owned()));
                    assert_eq!(step(6, id, name, text).0, 4);
                } else {
                    assert_eq!(result.0, 4);
                }
            }
            while let Some(id) = pending.pop() {
                assert_eq!(step(0, u32::MAX, "", ""), (1, id));
                let text = texts[draw(texts.len())];
                assert_eq!(step(2, 10 + id, "b.json", ""), (2, 10 + id));
                let relative = format!("d{id}/b.json");
                assert_eq!(step(6, 10 + id, &relative, text).0, 4);
                expected.push((relative, text.to_owned()));
            }
            assert_eq!(step(0, u32::MAX, "", "").0, 0);
            expected.sort();
        }
        let out = call(ffi::cli_fe_sources, &data[..state[5] as usize]);
        assert!(pairs(&out).map(|(_, n, t)| (n, t)).eq(expected));
    }
    // Resume after 9,999 equivalent empty pairs to hit the exact transition.
    let mut rows = vec![0; 20006];
    rows[..6].copy_from_slice(&[4, 1, 1, 0, 9999, 0]);
    for (kind, id, name, op) in [
        (2, 2, "x.json", 2),
        (6, 2, "x.json", 4),
        (2, 3, ".json", 4),
        (3, 4, "y.json", 3),
    ] {
        assert_eq!(
            ffi::cli_fe_walk(
                kind,
                id,
                name.as_bytes(),
                b"",
                &mut rows,
                &mut dirs,
                &mut data
            )
            .unwrap(),
            op
        );
    }
    assert_eq!(&data[..rows[5] as usize], b"more than 10,000 JSON files");
    println!("1000000 single or directory walks and the 9999/10000/10001 file boundary");
}

fn walk_bench() {
    use std::{hint::black_box, time::Instant};
    let dir = std::env::temp_dir().join(format!("walk-bench-{}", std::process::id()));
    let nested = dir.join("nested");
    std::fs::create_dir_all(&nested).unwrap();
    for i in 0..16 {
        let base = if i % 2 == 0 { &dir } else { &nested };
        std::fs::write(base.join(format!("file-{i}.JsOn")), "x".repeat(32 + i)).unwrap();
    }
    let stock = reference_source(&dir).unwrap();
    let adapted = read_source(&dir).unwrap();
    assert_eq!(stock, adapted);
    let capacity = |a: &Vec<(String, String)>| {
        a.capacity() * size_of::<(String, String)>()
            + a.iter()
                .map(|(n, t)| n.capacity() + t.capacity())
                .sum::<usize>()
    };
    let (a, b) = (capacity(&stock), capacity(&adapted));
    println!("capacity walk {a} {b} {a} {b}");
    for round in 0..15 {
        for arm in [round % 2, 1 - round % 2, 2] {
            let mut rows = 0;
            let read = if arm == 1 {
                read_source
            } else {
                reference_source
            };
            let start = Instant::now();
            for _ in 0..20 {
                rows += black_box(read(black_box(&dir)).unwrap()).len();
            }
            println!(
                "walk {round} {} {} {rows}",
                ["rust", "k", "control"][arm],
                start.elapsed().as_nanos()
            );
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}
