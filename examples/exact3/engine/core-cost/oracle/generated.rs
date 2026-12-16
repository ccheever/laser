#[path = "source.inc"]
mod source;
include!(concat!(env!("CC_WORK"), "/abi/library.rs"));
mod windows {
    mod k {
        pub use crate::*;
    }
    include!(concat!(env!("CC_WORK"), "/windows.rs"));
}
fn rewrite(mode: u32, src: &[u8]) -> Option<Vec<u8>> {
    let mut s = src.to_vec();
    let mut d = Vec::with_capacity(s.len() + 384);
    for j in 0..cc_steps(mode).unwrap() {
        d.resize(s.len() + 128, 0);
        let n = cc_source(mode, j, &s, &mut d).unwrap();
        if n == u32::MAX {
            return None;
        }
        d.truncate(n as usize);
        std::mem::swap(&mut d, &mut s);
    }
    Some(s)
}
fn main() {
    unicode_fields();
    text_inputs();
    options();
    std::panic::set_hook(Box::new(|_| {}));
    let fs: [fn(&str) -> String; 8] = [
        source::press,
        source::scroll,
        source::parent,
        |s| source::list(s, false),
        |s| source::list(s, true),
        source::repeated,
        source::signed_nan,
        source::keyed,
    ];
    let row = "      for item in list key=item.id:\n        Counter(item=item)\n";
    let key = "for item in list key=item.id:\n";
    let button = "    button press=increment testId=`row-${item.id}`:\n";
    let refresh = "  action refresh:\n";
    let anchors = [
        vec!["component Hello:\n", "    text \"Hello world\"\n"],
        vec![row],
        vec![
            refresh,
            "    column:\n",
            "      button press=refresh testId=\"refresh\":\n",
        ],
        vec![row, button],
        vec![row, button],
        vec![key],
        vec!["  title: string,\n}\nsource rows()", key, refresh],
        vec!["type Row = {\n  id", button],
    ];
    let mut seed = 0x5da53u64;
    let mut total = 0;
    for (i, f) in fs.iter().enumerate() {
        let mut parts = anchors[i].clone();
        let mut errors = 0;
        for case in 0..1_000_000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut s = format!(
                "{seed:x}{}",
                ["", "猫", "\n", "\0", "\r\n", "\u{7f}", "😀", "  "][(seed >> 61) as usize]
            );
            let j = seed as usize % parts.len();
            parts.swap(0, j);
            for (p, &anchor) in parts.iter().enumerate() {
                if case % 64 == 0 && p == j {
                    continue;
                }
                s.push_str(anchor);
                if (case % 64 == 1 || i == 0 && case % 9 == 0) && p == j {
                    s.push_str(anchor);
                }
            }
            if case % 256 == 2 {
                s.push_str(&" ".repeat(512));
            }
            let mut b = s.into_bytes();
            if case % 128 == 3 {
                b.push(0xff);
            }
            let want = std::str::from_utf8(&b)
                .ok()
                .and_then(|s| std::panic::catch_unwind(|| f(s)).ok())
                .map(String::into_bytes);
            let got = rewrite(i as u32 + 1, &b);
            let streamed = std::str::from_utf8(&b)
                .ok()
                .and_then(|s| windows::edit_windows(s, i as u32 + 1, 64 + case % 32))
                .map(String::into_bytes);
            assert_eq!(streamed, want, "chunked mode {} case {case}", i + 1);
            if got != want {
                eprintln!(
                    "mode {} case {case} input {b:?} want {want:?} got {got:?}",
                    i + 1
                );
                std::process::exit(1);
            }
            errors += usize::from(want.is_none());
            total += 1;
        }
        println!("mode {} refusals {errors}", i + 1);
    }
    println!("generated {total}, chunked {total}");
}
fn text_inputs() {
    let mut seed = 0x9d37ce551u64;
    let mut count = 0;
    for _ in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let id = (seed >> 32) as u32;
        let s = format!(
            "C {{ a : {seed}, skip: {:?}, x: +{id} }}",
            ["x", "", "\r\n", "💡"][(id % 4) as usize]
        );
        let mut d = [0u64; 6];
        assert_eq!(cc_counter(s.as_bytes(), &mut d).unwrap(), 2, "{s}");
        assert_eq!((d[2], d[5]), (seed, id as u64), "{s}");
        assert_eq!(&s[d[3] as usize..(d[3] + d[4]) as usize], "x", "{s}");
        let mut slots = [0; 4];
        let ord = id / 3 + 1;
        base_map64(&mut slots, id as u64, 1, ord).unwrap();
        let field = ["node", "scroll", "header", "outlet"][(seed % 4) as usize];
        let source = format!("α {field}: {id}, node: 0");
        let mut dst = [0; 70];
        let n = cc_renumber(source.as_bytes(), &mut slots, &mut dst).unwrap();
        let want = format!("α {field}: {}, node: 0", if id == 0 { 0 } else { ord });
        assert_eq!(&dst[..n as usize], want.as_bytes(), "{source}");
        let vals = [
            source.as_str(),
            s.as_str(),
            field,
            "",
            if seed & 1 == 0 { field } else { "猫" },
        ];
        let mut offsets = vec![0];
        let mut combined = String::new();
        for v in vals {
            combined.push_str(v);
            offsets.push(combined.len() as u32);
        }
        let mut order = [0; 5];
        let bytes = combined.as_bytes();
        assert!(
            cc_sort(bytes, &offsets, &mut order, &mut [0; 5]).unwrap(),
            "{vals:?}"
        );
        let mut sorted = vals;
        sorted.sort();
        assert_eq!(order.map(|i| vals[i as usize]), sorted, "{vals:?}");
        let suffix = if id & 4 == 0 { field } else { "0" };
        let first = vals.iter().position(|v| v.ends_with(suffix)).unwrap();
        assert_eq!(
            cc_held(bytes, &offsets[1..], suffix.as_bytes(), false).unwrap(),
            first as u64,
            "{vals:?}"
        );
        let mut rows = [CCHeld::default(); 5];
        let mut labels = vec![];
        let mut handles = [0, 1, 2, 3, 4];
        let mut expected = Vec::new();
        for (i, v) in vals.iter().enumerate() {
            labels.resize(labels.len() + 4 + v.len(), 0);
            let end = cc_enqueue(b"GET", v.as_bytes(), &mut rows[..=i], &mut labels).unwrap();
            assert_eq!(end as usize, labels.len());
            expected.push(format!("GET {v}"));
        }
        let index = cc_oldest(&rows, &labels, suffix.as_bytes()).unwrap();
        assert_eq!(index as usize, first, "{vals:?}");
        let kept = cc_release(index, true, &mut rows, &mut labels).unwrap();
        assert_eq!(kept, u64::MAX);
        let release = cc_release(index, false, &mut rows, &mut labels).unwrap();
        handles.swap(release as u32 as usize, 4);
        labels.truncate((release >> 32) as usize);
        expected.remove(first);
        assert_eq!(labels, expected.concat().as_bytes());
        for (row, want) in rows.iter().zip(&expected) {
            assert_eq!(
                &labels[row.start as usize..row.end as usize],
                want.as_bytes()
            );
            assert_eq!(vals[handles[row.slot as usize]], &want[4..]);
        }
        let mut b = bytes.to_vec();
        let j = id as usize % 3;
        let end = offsets[j + 1] as usize;
        b[end - 1] ^= 1;
        assert_eq!(
            cc_difference(bytes, &offsets, &b, &offsets).unwrap(),
            j as u32,
            "{vals:?}"
        );
        count += 1;
    }
    println!("generated held label queues 1000000");
    println!("generated text {count}");
}

include!(concat!(env!("CC_WORK"), "/counts.rs"));
fn options() {
    let mut seed = 0x5ca7a9e3u64;
    let mut count = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut bytes = match i % 10 {
            0 => format!("+{seed}"),
            1 => format!(" {seed}"),
            2 => format!("{seed}0"),
            3 => format!("-{seed}"),
            4 => String::new(),
            5 => format!("{}{}", "0".repeat(i % 512), seed),
            _ => seed.to_string(),
        }
        .into_bytes();
        if i % 10 == 7 {
            bytes.push((seed >> 32) as u8);
        }
        let present = i % 10 != 9;
        let want = if present {
            std::str::from_utf8(&bytes).map_or(Some(3), |s| s.parse::<usize>().ok())
        } else {
            Some(3)
        };
        let mut d = [0];
        let got = cc_row_count(present, &bytes, &mut d)
            .unwrap()
            .then_some(d[0] as usize);
        assert_eq!(got, want, "input {i} {bytes:?}");
        let opt = std::str::from_utf8(&bytes).ok().filter(|_| present);
        assert_eq!(
            count_rows(opt, 1 + i % 19, &mut d).then_some(d[0] as usize),
            want
        );
        assert_eq!(
            cc_metric(2., seed, 0).unwrap().to_bits(),
            (seed as f32).to_bits()
        );
        count += 1;
    }
    println!("generated row options {count}, chunked {count}, metric lengths {count}");
}

fn unicode_fields() {
    let spaces: Vec<char> = (0..=0x10ffff)
        .filter_map(char::from_u32)
        .filter(|c| c.is_whitespace())
        .chain(['\u{200b}', '\u{feff}', '\0'])
        .collect();
    let mut seed = 0x9e3779b97f4a7c15u64;
    let mut count = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = spaces[seed as usize % spaces.len()];
        let y = spaces[(seed >> 32) as usize % spaces.len()];
        let n = match i % 10 {
            0 => "18446744073709551616".to_string(),
            1 => "-1".to_string(),
            2 => String::new(),
            3 => format!("+{seed}"),
            4 => format!("{}{seed}", "0".repeat(i % 512)),
            _ => seed.to_string(),
        };
        let s = format!("C {{{x}α{x}z{y}: {x}{n}{y}, {x}b:{y}2, bad:xx,{y}:1}}");
        let mut d = [0; 12];
        let size = cc_counter(s.as_bytes(), &mut d).unwrap() as usize;
        let got: Vec<_> = d[..size * 3]
            .chunks_exact(3)
            .map(|p| (&s[p[0] as usize..(p[0] + p[1]) as usize], p[2]))
            .collect();
        let want: Vec<_> = s
            .split(['{', '}', ','])
            .filter_map(|field| {
                let (k, v) = field.split_once(':')?;
                Some((k.trim(), v.trim().parse::<u64>().ok()?))
            })
            .collect();
        let mut rows = [CCCount::default(); 4];
        let mut names = [0; 128];
        let group = i % 3;
        let prefix = ["scene", "layout", "demand"][group];
        let n = cc_counts(group as u32, s.as_bytes(), &mut d, &mut rows, &mut names).unwrap();
        assert_eq!(n as usize, want.len());
        for (r, (k, v)) in rows.iter().zip(&want) {
            assert_eq!(
                &names[r.start as usize..r.end as usize],
                format!("{prefix}.{k}").as_bytes()
            );
            assert_eq!(r.value, *v);
        }
        assert_eq!(got, want, "counter {i} {s:?}");
        count += 1;
    }
    println!("generated Unicode counters {count}");
}
