mod k {
    include!("webmodes.rs");
}
include!("reference.rs");
include!("policy.rs");
use std::hint::black_box;
fn offer(word: &str) -> String {
    let mut data = vec![0; word.len() * 6 + 20];
    let n = k::web_modes_attribute(word.as_bytes(), &mut data).unwrap();
    assert!(n >= 0);
    data.truncate(n as usize);
    String::from_utf8(data).unwrap()
}
fn bench(lang: &str) {
    let words = [
        "",
        "density=roomy",
        "a=b c=雪",
        "a=<>\"'&",
        "tone=soft density=compact",
    ];
    let f = if lang == "k" { offer } else { attribute };
    let mut check = 0;
    let start = std::time::Instant::now();
    for i in 0..200000 {
        let s = black_box(f(black_box(words[i % words.len()])));
        check += s.len();
    }
    println!("{} {check}", start.elapsed().as_nanos());
}

#[cfg(compare)]
fn generated() {
    let data = include_bytes!("axis.bin");
    let mut seed = 0x354217ab_u32;
    let parts = [
        "",
        "a",
        "x",
        "y",
        "a=x",
        "a=y",
        "\n",
        "\t",
        "<",
        "-->",
        "雪",
        "\0",
        "=",
        "\\",
        ",",
        "'",
        "&",
        "\"",
        " ",
        "a=x,a=y",
        "/*mode.body*/",
        "\u{2028}",
        "\u{2029}",
        "😀",
    ];
    let keys = ["begin", "body", "publish", "accept", "restore", "refuse"]
        .map(|a| format!("/*mode.{a}*/"));
    let full = keys.join("\n");
    let js = [
        "\"a\"",
        " \"a\"\r",
        "\"\\u0061\"",
        "\"a\"!",
        "x",
        "null",
        "\"x\"",
        "\"y\"",
        "\"x\" ",
        "\"\\u0079\"",
        "\"\\ud800\\udfff\"",
        "\"\\ud800\"",
        "\"\\u+061\"",
    ];
    let mut dst = vec![0; 2048];
    let mut invalid = 0;
    let mut refused = 0;
    let mut count = 0;
    for i in 0..1000000 {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as usize
        };
        let mut s = String::new();
        for _ in 0..next() % 9 {
            s.push_str(parts[next() % parts.len()]);
        }
        let mut raw = s.as_bytes().to_vec();
        if i % 7 == 0 {
            raw.push((i % 256) as u8);
        }
        let n = k::web_modes_attribute(&raw, &mut dst).unwrap();
        match std::str::from_utf8(&raw) {
            Ok(word) => assert_eq!(
                dst[..n as usize],
                *attribute(word).as_bytes(),
                "attribute {i} {raw:?}"
            ),
            Err(_) => {
                invalid += 1;
                assert_eq!(n, -2, "utf8 {i} {raw:?}")
            }
        }
        let p = Plan {
            enabled: next() % 2 == 0,
            simple: next() % 2 == 0,
            platforms: next() % 2 == 0,
        };
        let pins = next() % 2 == 0;
        let src = match next() % 4 {
            0 => full.replace(&keys[next() % 6], &s),
            1 => format!("{full}{}{s}", keys[next() % 6]),
            2 => format!("{s}{full}"),
            _ => s.clone(),
        };
        let n = k::web_modes_turn(
            p.enabled as u32,
            p.simple as u32,
            pins as u32,
            p.platforms as u32,
            src.as_bytes(),
            &mut dst,
        )
        .unwrap();
        match turn(&p, src.clone(), pins) {
            Ok(answer) => assert_eq!(dst[..n as usize], *answer.as_bytes(), "turn {i} {src:?}"),
            Err(e) => {
                refused += 1;
                let len = k::web_modes_turn_error((-4 - n) as u32, &mut dst).unwrap();
                assert_eq!(dst[..len as usize], *e.as_bytes(), "turn error {i} {src:?}");
            }
        }
        let axis = if i % 3 == 0 {
            "\"a\""
        } else {
            js[next() % js.len()]
        };
        let value = if i % 4 == 0 {
            &s
        } else {
            js[next() % js.len()]
        };
        let decode = |s| serde_json::from_str::<String>(s).ok();
        let expected = match (decode(axis), decode(value)) {
            (Some(a), Some(v)) if a == "a" && matches!(v.as_str(), "x" | "y") => {
                count += 1;
                if p.simple {
                    format!("mode.word=\"a={v}\";")
                } else {
                    format!("mode.word=[\"a={v}\"];")
                }
            }
            _ => format!("setMode(mode,{axis},{value});"),
        };
        let len = k::web_modes_setter(
            data,
            p.simple as u32,
            axis.as_bytes(),
            value.as_bytes(),
            &mut dst,
        )
        .unwrap();
        assert_eq!(
            dst[..len as usize],
            *expected.as_bytes(),
            "setter {i} {axis:?} {value:?}"
        );
    }
    println!("1000000 {invalid} {refused} {count}");
}

fn main() {
    let arg = std::env::args().nth(1).unwrap();
    if arg == "generated" {
        #[cfg(compare)]
        generated();
        return;
    }
    for s in ["", "雪", "&\"'", "density=compact"] {
        assert_eq!(offer(s), attribute(s));
    }
    bench(&arg);
}
