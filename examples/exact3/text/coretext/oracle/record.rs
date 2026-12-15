use exact_text_coretext::ffi::Utf16;
use laser_ct::ffi::*;
use std::{env, fs, hint::black_box, time::Instant};

fn corpus() -> Vec<String> {
    let root = std::path::PathBuf::from(env::var_os("RUST_TREE").unwrap()).join("text");
    let mut rows = vec![
        "".into(),
        "\0".into(),
        "😀".into(),
        "a😀b".into(),
        "\u{7f}\u{80}\u{7ff}\u{800}\u{ffff}\u{10000}\u{10ffff}".into(),
    ];
    for s in fs::read_to_string(root.join("engine/tests/breaks.txt"))
        .unwrap()
        .lines()
    {
        if !s.is_empty() && !s.starts_with(['#', '=', '@']) {
            rows.push(s.into());
        }
    }
    for file in ["paragraphs", "glyphs"] {
        let data =
            fs::read_to_string(root.join(format!("coretext/tests/corpus/{file}.tsv"))).unwrap();
        for line in data
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let f: Vec<_> = line.split('\t').collect();
            let i = match f[0] {
                "face" => continue,
                "fixture" => 5,
                "paragraph" => 4,
                _ => 6,
            };
            rows.push(f[i].replace("\\n", "\n"));
        }
    }
    rows
}
fn push(buf: &mut Vec<u8>, n: usize) {
    buf.extend(u32::try_from(n).unwrap().to_le_bytes());
}

fn main() {
    let rows = corpus();
    let size = rows.iter().map(String::len).max().unwrap();
    let mut units = vec![0; size];
    let mut map = vec![0; size + 1];
    let mut r = Utf16::default();
    let mut v = vec![];
    for s in &rows {
        r.fill(s);
        let n = r.units.len();
        let m = r.bytes.len();
        let p = s.len() / 2;
        let q = n / 2;
        for x in [
            s.len(),
            n,
            m,
            r.byte(q as isize),
            r.unit(p) as usize,
            r.unit(usize::MAX) as usize,
        ] {
            push(&mut v, x);
        }
        v.extend(s.as_bytes());
        for &x in &r.units {
            v.extend(x.to_le_bytes());
        }
        for &x in &r.bytes {
            v.extend(x.to_le_bytes());
        }
        assert_eq!(
            ct_fill(s.as_bytes(), &mut units, &mut map).unwrap(),
            ((m as u64) << 32) | n as u64
        );
        assert!(r
            .units
            .iter()
            .map(|&x| u32::from(x))
            .eq(units[..n].iter().copied()));
        assert_eq!(&map[..m], r.bytes);
        for i in -1..=n as isize + 1 {
            assert_eq!(
                ct_byte(&map[..m], n as u32, i as i64).unwrap() as usize,
                r.byte(i)
            );
        }
        for i in 0..=s.len() + 1 {
            assert_eq!(
                ct_unit(&map[..m], n as u32, i as u64).unwrap() as isize,
                r.unit(i)
            );
        }
    }
    fs::write("utf.bin", v).unwrap();
    println!("utf {} maximum_bytes {}", rows.len(), size);
    if env::args().nth(1).as_deref() != Some("bench") {
        generated();
    }
    if env::args().nth(1).as_deref() == Some("bench") {
        println!(
            "utf16-refill storage_capacity_bytes rust={} k={}",
            2 * r.units.capacity() + 4 * r.bytes.capacity(),
            4 * (units.capacity() + map.capacity())
        );
        for j in 0..12 {
            let mut samples = [0; 2];
            let mut sums = [0u64; 2];
            for a in 0..2 {
                let k = (a + j) % 2;
                let start = Instant::now();
                for _ in 0..32 {
                    for s in &rows {
                        sums[k] += if k == 0 {
                            r.fill(black_box(s));
                            black_box(&r);
                            r.units.len() as u64
                        } else {
                            let n = ct_fill(black_box(s.as_bytes()), &mut units, &mut map).unwrap();
                            black_box((&units, &map));
                            n & 0xffffffff
                        }
                    }
                }
                samples[k] = start.elapsed().as_nanos();
            }
            assert_eq!(sums[0], sums[1]);
            if j != 0 {
                println!(
                    "pair {} rust_ns={} k_ns={} units={}",
                    j, samples[0], samples[1], sums[0]
                );
            }
        }
    }
}

fn generated() {
    let mut u = [0; 97];
    let mut b = [0; 98];
    let mut oracle = Utf16::default();
    let (mut valid, mut rejected) = (0, 0);
    let mut seed = 0x79de773bu32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut data = Vec::new();
    let grammar = [
        "a",
        "\0",
        " ",
        "\r\n",
        "\u{7f}",
        "\u{80}",
        "\u{fff}",
        "\u{d7ff}",
        "\u{e000}",
        "\u{ffff}",
        "\u{10000}",
        "\u{10ffff}",
        "\u{0300}",
        "😀",
        "\u{200d}",
    ];
    for i in 0..1_000_000 {
        data.clear();
        for _ in 0..next() % 24 {
            data.extend(grammar[next() % grammar.len()].as_bytes());
        }
        match i % 4 {
            0 => data.push((i / 4) as u8),
            1 if !data.is_empty() => {
                let j = next() % data.len();
                data[j] = next() as u8;
            }
            2 => data.truncate(next() % (data.len() + 1)),
            _ => (),
        }
        let n = ct_fill(&data, &mut u, &mut b).unwrap();
        if let Ok(s) = std::str::from_utf8(&data) {
            oracle.fill(s);
            let l = oracle.units.len();
            let m = oracle.bytes.len();
            assert_eq!(n, (m as u64) << 32 | l as u64, "{data:?}");
            assert_eq!(oracle.bytes, &b[..m], "{data:?}");
            assert!(
                oracle
                    .units
                    .iter()
                    .map(|&c| u32::from(c))
                    .eq(u[..l].iter().copied()),
                "{data:?}"
            );
            let at = next() % (data.len() + 2);
            assert_eq!(
                ct_byte(&b[..m], l as u32, at as i64).unwrap() as usize,
                oracle.byte(at as isize),
                "{data:?}"
            );
            assert_eq!(
                ct_unit(&b[..m], l as u32, at as u64).unwrap() as isize,
                oracle.unit(at),
                "{data:?}"
            );
            valid += 1;
        } else {
            assert_eq!(n, u64::MAX, "{data:?}");
            rejected += 1;
        }
    }
    println!("valid {valid} rejected {rejected}");
}
