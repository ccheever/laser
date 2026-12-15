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
mod pins_oracle {
    pub mod exact_plan {
        pub struct Axis {
            pub name: &'static str,
            pub values: &'static str,
        }
        pub struct Plan {
            pub axes: Vec<Axis>,
        }
        impl Plan {
            pub fn str(&self, id: &'static str) -> &'static str {
                id
            }
        }
    }
    include!("pinned.rs");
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
    let axes = pins_oracle::exact_plan::Plan {
        axes: vec![pins_oracle::exact_plan::Axis {
            name: "a",
            values: "x|y",
        }],
    };
    let mut completed = 0;
    for i in 0usize..1000000 {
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
        // Additional grammars use the same seed stream as the setter.
        let mut pairs = Vec::new();
        let mut names = Vec::new();
        let fields = [s.as_str(), "x", "雪", "a"];
        for word in fields {
            pairs.extend((word.len() as u32).to_le_bytes());
            pairs.extend(word.bytes());
            names.push(word);
        }
        let key = if i % 4 == 0 {
            "missing"
        } else {
            fields[i % fields.len()]
        };
        let pos = names
            .iter()
            .position(|x| *x == key)
            .map_or(u32::MAX, |x| x as u32);
        assert_eq!(
            k::web_modes_token(&pairs, key.as_bytes()).unwrap(),
            pos,
            "token {i} {key:?} {fields:?}"
        );
        let n = k::web_modes_initial(p.enabled as u32, &pairs, &mut dst).unwrap();
        let initial = if p.enabled {
            format!("{s}=x 雪=a")
        } else {
            String::new()
        };
        assert_eq!(
            dst[..n as usize],
            *initial.as_bytes(),
            "initial {i} {fields:?}"
        );
        let n =
            k::web_modes_paint(s.as_bytes(), axis.as_bytes(), value.as_bytes(), &mut dst).unwrap();
        assert_eq!(
            dst[..n as usize],
            *paint(&s, axis, value).as_bytes(),
            "paint {i} {s:?} {axis:?} {value:?}"
        );

        let word = match i % 8 {
            0 => "a=x",
            1 => " ,a=y, ",
            2 => "a=x a=x",
            3 => "a=y,wrong=x",
            4 => "a=x\ta=y",
            _ => &s,
        };
        let reference = pins_oracle::pinned(&axes, word, 0);
        let mut literal = (word.len() as u32).to_le_bytes().to_vec();
        literal.extend(word.bytes());
        let mut digits = [0; 2];
        let got = k::web_modes_folded(data, &literal, 0, 1, &mut digits).unwrap();
        assert_eq!(got, reference.unwrap_or(u32::MAX), "folded {i} {word:?}");
        let mut pool = word.as_bytes().to_vec();
        pool.extend(b"\x0000000000");
        let traps = i % 3 == 0;
        let w = word.len() as u32;
        let n = k::web_modes_compose(
            data,
            0,
            &[w, 9, traps as u32],
            &pool,
            &[0, w],
            &mut digits,
            &mut dst,
        )
        .unwrap();
        if let Some(tuple) = reference {
            let answer = if tuple == 0 { "\"a=x\"" } else { "\"a=y\"" };
            let js = if traps {
                format!("(()=>{{try{{return {answer}}}catch{{return \"a=x\"}}}})()")
            } else {
                answer.to_owned()
            };
            let mut expected = vec![(traps || tuple == 0) as u8, (tuple == 1) as u8];
            expected.extend(js.bytes());
            assert_eq!(dst[..n as usize], expected, "compose {i} {word:?}");
        } else {
            assert_eq!(n, -4, "compose refusal {i} {word:?}");
        }

        let mut payload = vec![6; i % 21];
        let text = match i % 7 {
            0 => {
                payload.push(0);
                let number = f64::from_bits(((i as u64) << 44) ^ (i as u64 * 17179869));
                payload.extend(number.to_le_bytes());
                format!("Number({number:?})")
            }
            1 => {
                payload.extend([7, 2, 0, 0, 0, 1, 2]);
                "List([Bool(false), Bool(true)])".to_owned()
            }
            2 => {
                payload.extend([8, 2, 0, 0, 0, 4, 5]);
                "Record([Unit, Option(None)])".to_owned()
            }
            _ => {
                payload.push(3);
                payload.extend((s.len() as u32).to_le_bytes());
                payload.extend(s.bytes());
                format!("Str({s:?})")
            }
        };
        let expected = format!(
            "StyleKind {{ style: Width, value: {}{text}{} }}",
            "Option(Some(".repeat(i % 21),
            "))".repeat(i % 21)
        );
        let n = k::web_modes_bridge(5, 0, 0, b"", b"", &payload, &mut dst).unwrap();
        assert_eq!(
            dst[..n as usize],
            *expected.as_bytes(),
            "bridge {i} {payload:?}"
        );
        let raw_css = if i % 2 == 0 {
            format!("p:{s};")
        } else {
            format!("q:{s};")
        };
        let r = raw_css
            .strip_prefix("p:")
            .and_then(|x| x.strip_suffix(';'))
            .filter(|x| {
                !x.contains(';')
                    && !["inherit", "initial", "unset", "revert", "revert-layer"].contains(x)
            });
        let mut arms = Vec::new();
        for (j, css) in [raw_css.as_str(), "p:y;"].iter().enumerate() {
            for n in [j as u32, 0, 0, css.len() as u32] {
                arms.extend(n.to_le_bytes());
            }
            arms.extend(css.bytes());
        }
        let n = k::web_modes_leaf(
            data,
            b"p",
            b"",
            &[0, 0, 0, 0, 1, 0, 0, 0],
            &arms,
            0,
            1,
            0,
            0,
            &mut dst,
        )
        .unwrap();
        match r{
            Some("y")=>assert_eq!(&dst[..n as usize],b"\0p:y;"),
            Some(x)=>assert_eq!(dst[..n as usize],*format!("\0p:var(--exact-mode-,{x});\0[data-exact-mode=\"a=y\"]\0[data-exact-mode=\"a=y\"]{{--exact-mode-:y}}").as_bytes(),"leaf {i} {raw_css:?}"),
            None=>assert_eq!(n,-4,"leaf {i} {raw_css:?}"),
        }
        completed += 1;
    }
    println!("{completed} {invalid} {refused} {count}");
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
