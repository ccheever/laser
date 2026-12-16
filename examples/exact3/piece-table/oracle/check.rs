include!("generate.rs");
include!("owner.rs");
include!("large.rs");
include!("bounds.rs");
mod k {
    include!(env!("BINDINGS"));
}
use exact_piece_table as reference;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return bench();
    }
    let limit = usize::try_from(u32::MAX).unwrap();
    assert_eq!(larger_capacity(limit/2), Ok(limit-1));
    assert_eq!(larger_capacity(limit/2+1), Ok(limit));
    assert!(larger_capacity(limit).is_err());
    large_index();
    let max_events = limit / 16;
    assert_eq!(event_capacity(max_events), Ok(max_events * 16));
    assert_eq!(
        event_capacity(max_events + 1),
        Err("TOML events exceed ABI capacity")
    );
    assert_eq!(wire_capacity([limit, limit, 0, 0, 0]), Ok(65536));
    assert_eq!(wire_capacity([65536-129,0,0,0,0]), Ok(65535));
    // Crossing the old 13-words-per-input-byte limit no longer rejects
    // a sparse input before K can read it.
    assert_eq!(wire_capacity([max_events + 1, 0, 0, 0, 0]), Ok(65536));
    let sparse = format!("#{}\n[[piece]]\npath='x'\nceiling=3", "x".repeat(1024 * 1024));
    assert_eq!(adapter::ceilings(&sparse), reference::ceilings(&sparse));
    let dense = format!("[[piece]]\npath='{}'\nceiling=3", "a".repeat(65537));
    assert_eq!(adapter::ceilings(&dense), reference::ceilings(&dense));
    assert_eq!(
        wire_capacity([1, limit + 1, 0, 0, 0]),
        Err("input exceeds ABI capacity")
    );
    assert_eq!(
        event_capacity(usize::MAX),
        Err("TOML event capacity overflow")
    );
    owner_collision();
    adapter_calls();
    adapter_results();
    let mut utf8 = [0; 4];
    for c in '\0'..=char::MAX {
        let s = c.encode_utf8(&mut utf8);
        assert_eq!(k::pt_is_blank(s.as_bytes()).unwrap(), s.trim().is_empty(), "{c:?}");
    }
    println!("1112064 Unicode scalar blank tests matched");
    generated();
    scan();
    tables();
    revisions();
    let mut x = 4921u32;
    for i in 0..1000 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let dir = ["tests", "x", "a/tests/b", "testsx", ""][i % 5];
        let stem = ["tests", "x_tests", "a.test.x", "é", "", "a"][i % 6];
        let ext = ["rs", "c", "swift", "h", "java", "js", "ts", "mjs", "txt"][(x % 9) as usize];
        let name = format!("{dir}/{stem}.{ext}");
        assert_eq!(
            k::pt_counted(name.as_bytes()).unwrap(),
            reference::is_counted(&name),
            "{name}"
        );
    }
    println!("1000 classifications matched");
}

fn scan() {
    let mut x = 914u32;
    let mut src = String::new();
    let tokens = [
        "r##\"",
        "*/",
        "/*",
        "//",
        "'a'",
        "'\\u{ab}'",
        "'é'",
        "r#r",
        "cr\"",
        "\"##",
        "\n",
        "\r\n",
        "\t",
        "😀",
        "\\\"",
        "'\\x44'",
        "\x0b",
        "\x0c",
        " ",
    ];
    for i in 0..2500 {
        if i % 90 == 0 {
            src.clear();
        }
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        src.push_str(tokens[x as usize % tokens.len()]);
        for f in ["a.rs", "a.ts"] {
            assert_eq!(
                k::pt_lines(f.as_bytes(), src.as_bytes()).unwrap(),
                u64::try_from(reference::source_lines(f, &src)).unwrap(),
                "{src:?}"
            );
        }
    }
    println!("5000 source counts matched");
}
fn run(op: u32, old: &str, new: &str, msg: &str, ret: &str, files: &str) -> Result<String, String> {
    let n = old.len() + new.len() + msg.len() + ret.len() + files.len() + 128;
    let mut t = vec![42; n * 12];
    let mut b = vec![0; n];
    let mut dst = vec![0; 4096 + n * 2];
    let status = k::pt_run(
        op,
        old.as_bytes(),
        new.as_bytes(),
        msg.as_bytes(),
        ret.as_bytes(),
        files.as_bytes(),
        &mut t,
        &mut b,
        &mut vec![0; event_capacity(n).unwrap()],
        &mut vec![0; n],
        &mut dst,
    )
    .unwrap();
    assert_ne!(status, u64::MAX, "{op} {n}");
    dst.truncate(usize::try_from(status & u64::from(u32::MAX)).unwrap());
    let s = String::from_utf8(dst).unwrap();
    if status >> 32 == 0 {
        Ok(s)
    } else {
        Err(s)
    }
}
fn tables() {
    let full = std::fs::read_to_string(format!("{}/pieces.toml", env!("RUST_TREE"))).unwrap();
    let check = |s: &str| {
        let expected = reference::ceilings(s).map(|map| {
            map.into_iter()
                .map(|(k, v)| format!("{k}\0{v}\0"))
                .collect::<String>()
        });
        assert_eq!(
            run(2, "", s, "", "", ""),
            expected,
            "{}",
            s.chars().take(120).collect::<String>()
        );
    };
    check(&full);
    for s in [
        "",
        "piece=1",
        "piece=[{}]",
        "[[piece]]\nceiling=10\nceiling=12\npath='leaf'\n",
        "[[piece]]\npath='leaf'\nceiling=10\nceiling=12\n",
        "[[piece]]\npath='a'\n[[piece]]\npath='a'",
        "piece=[{path=\"\\u00e9\",ceiling=0x10}]",
    ] {
        check(s);
    }
    for shape in [
        "grow=''",
        "grow=[1]",
        "grow=[[1]]",
        "grow=[[1,'',3]]",
        "grow=[[1,'\u{3000}']]",
        "grow=[['1','reason']]",
        "grow=[[1,'x'],[1,'x']]",
        "grow=[[-11,'too low']]",
        "grow=[[9223372036854775807,'a'],[9223372036854775807,'b']]",
        "grow=[[9223372036854775807,'a'],[9223372036854775807,'b'],[-10,'c']]",
        "grow=[[-9223372036854775808,'a'],[9223372036854775807,'b']]",
    ] {
        check(&format!("[[piece]]\npath='leaf'\nceiling=10\n{shape}\n"));
    }
    for (input, want) in [
        ("", ""),
        ("ceiling=1", "1"),
        ("ceiling=5\ngrow=[[-2,'a']]", "3"),
    ] {
        assert_eq!(run(0, "", input, "", "", ""), Ok(want.into()));
    }
    let mut x = 124375u32;
    for _ in 0..400 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let a = format!("[[piece]]\npath='x'\nceiling={}\ngrow=[[2,'a']]\n", x % 12);
        let b = format!(
            "[[piece]]\npath='x'\nceiling={}\ngrow={}\n",
            x % 12 + x % 3,
            [
                "[]",
                "[[2,'a']]",
                "[[2,'b']]",
                "[[-1,'b'],[2,'a']]",
                "[[2,'a'],[-11,'low']]"
            ][(x % 5) as usize]
        );
        check(&b);
        assert_eq!(
            run(3, &a, &b, "", "", ""),
            reference::transition(&a, &b).map(|_| String::new())
        );
    }
    println!("419 ceiling maps or exact errors, 3 single rows and 400 transitions matched");
}
fn revisions() {
    let paths = ["a", "a/b", "a/b/c", "a/d", "b", "ax"];
    let files = ["a", "a/b", "a/b/c/foo", "a/bb", "ax", "a/d/k", "b/f", "y"];
    let mut x = 123u32;
    let mut make = || {
        let mut rows = String::new();
        for path in paths {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            if x % 5 == 0 {
                continue;
            }
            rows += &format!("[[piece]]\npath='{path}'\n");
            if x % 7 == 0 {
                continue;
            }
            rows += &format!("ceiling={}\n", x % 257);
            rows += match x % 6 {
                0 => "grow=[]\n",
                1 => "grow=[[3,'a']]\n",
                2 => "grow=[[4,'b']]\n",
                _ => "",
            };
        }
        rows
    };
    let compare = |a: &str, z: &str, msg: &str, ret: &str| {
        let retired = ret.split_terminator('\0').collect();
        let rev = reference::revision_transition_retiring(a, z, msg, &retired).unwrap();
        let mut expected = String::new();
        for failure in &rev.failures {
            expected += failure;
            expected.push('\0');
        }
        expected.push('\x01');
        for (path, limit) in &rev.checked_ceilings {
            expected += &format!("{path}\0{limit}\0");
        }
        expected.push('\x01');
        for file in files {
            expected += rev.source_owner(file).unwrap_or("\x01");
            expected.push('\0');
        }
        assert_eq!(
            run(4, a, z, msg, ret, &files.join("\0")).unwrap(),
            expected,
            "{a} -> {z}"
        );
    };
    for i in 0..600 {
        compare(
            &make(),
            &make(),
            [
                "",
                "Ceiling-Reason: \u{2000}",
                "abc\nCeiling-Reason: ok\n",
                " Ceiling-Reason:x",
            ][i % 4],
            if i % 3 == 0 { "a/b\0ax" } else { "" },
        );
    }
    let huge = paths
        .iter()
        .map(|path| format!("[[piece]]\npath='{path}'\nceiling=9223372036854775807\n"))
        .collect::<String>();
    let small = "[[piece]]\npath='a'\nceiling=10\n";
    compare(&huge, small, "", "");
    compare(small, &huge, "", "");
    println!("602 revisions matched failures, checked limits and 4816 owners");
}
fn bench() {
    let src = include_str!(concat!(env!("RUST_TREE"), "/piece-table/src/source.rs"));
    let work = |k_first: bool| {
        let start = std::time::Instant::now();
        let mut sum = 0;
        for _ in 0..2000 {
            let input = std::hint::black_box(src);
            sum += if k_first {
                k::pt_lines(b"source.rs", input.as_bytes()).unwrap()
            } else {
                u64::try_from(reference::source_lines("source.rs", input)).unwrap()
            };
        }
        (sum, start.elapsed().as_nanos())
    };
    println!("source.rs 2000 counts, Rust_ns K_ns lines");
    for i in 0..3 {
        let (r, k) = if i % 2 == 0 {
            (work(false), work(true))
        } else {
            let k = work(true);
            (work(false), k)
        };
        assert_eq!(r.0, k.0);
        println!("{} {} {}", r.1, k.1, r.0);
    }
}
