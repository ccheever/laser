// Standalone private oracle. Only the fields read by with_dial_range
// are needed here. The linked suites use actual Forma and host types.
mod exact_forma {
    #[derive(Copy, Clone, PartialEq)]
    pub enum DialKind {
        Color,
        Length,
        Number,
    }
    impl DialKind {
        pub fn name(self) -> &'static str {
            match self {
                Self::Color => "color",
                Self::Length => "length",
                Self::Number => "number",
            }
        }
    }
    pub struct At {
        pub line: u32,
        pub col: u32,
        pub value: String,
    }
    pub struct Dial {
        pub kind: DialKind,
        pub value: At,
        pub range: Option<(String, String)>,
        pub meta: Vec<(String, String)>,
    }
}
mod exact_session_host {
    pub struct DialRange {
        pub bounds: String,
        pub step: Option<String>,
    }
}

include!("methods.rs");

fn hex(s: &str) -> String {
    s.bytes().map(|x| format!("{x:02x}")).collect()
}

fn range(
    kind: u8,
    b: &str,
    step: Option<&str>,
    prior: Option<&str>,
    limits: Option<(&str, &str)>,
    val: &str,
    col: u32,
    sweep: bool,
) {
    use exact_forma::*;
    let src = "µ\n  scale = 4px // test\n";
    let dial = Dial {
        kind: [DialKind::Color, DialKind::Length, DialKind::Number][kind as usize],
        value: At {
            line: 2,
            col,
            value: "4px".into(),
        },
        range: limits.map(|(lo, hi)| (lo.into(), hi.into())),
        meta: prior
            .iter()
            .map(|s| ("step".into(), s.to_string()))
            .collect(),
    };
    let spec = exact_session_host::DialRange {
        bounds: b.into(),
        step: step.map(str::to_owned),
    };
    let expected = with_dial_range(src, "scale", Some(&dial), val, &spec);
    let flags = step.is_some() as u8 + 2 * limits.is_some() as u8 + 4 * prior.is_some() as u8;
    let (lo, hi) = limits.unwrap_or_default();
    let inputs = [
        src,
        "4px",
        val,
        b,
        step.unwrap_or_default(),
        lo,
        hi,
        prior.unwrap_or_default(),
    ];
    if sweep {
        let mut dst = [0; 512];
        let result = design::web_design_range(
            src.as_bytes(),
            b"4px",
            val.as_bytes(),
            b.as_bytes(),
            inputs[4].as_bytes(),
            lo.as_bytes(),
            hi.as_bytes(),
            inputs[7].as_bytes(),
            kind,
            flags,
            2,
            col,
            &mut dst,
        )
        .unwrap();
        let actual = if result >= 0 {
            Ok(String::from_utf8(dst[..result as usize].to_vec()).unwrap())
        } else {
            Err(message(result, kind, "scale"))
        };
        assert_eq!(expected, actual, "{inputs:?} {flags} {kind} {col}");
    } else {
        let (status, answer) = match expected {
            Ok(s) => (0, s),
            Err(e) => (
                (-17..=-10)
                    .find(|&n| message(n, kind, "scale") == e)
                    .unwrap(),
                e,
            ),
        };
        println!(
            "range\t{kind}\t{flags}\t{col}\t{status}\t{}\t{}",
            hex(&answer),
            inputs.map(hex).join("\t")
        );
    }
}

include!("messages.rs");
include!("streams.rs");

type Row<'a> = (&'a str, [&'a str; 5], Option<bool>);
fn scripts(first: &[Row], second: &[Row], compare: bool, same: bool) {
    let mut a = EditScripts::default();
    for &(file, parts, keys) in first {
        a.route(file, parts, keys)
    }
    let mut b = if !compare {
        EditScripts::default()
    } else if same {
        a.against()
    } else {
        EditScripts::default().against()
    };
    for &(file, parts, keys) in second {
        b.route(file, parts, keys)
    }
    let mut text = String::new();
    let mut spans = Vec::new();
    for &(file, parts, keys) in first.iter().chain(second) {
        for s in [file].into_iter().chain(parts) {
            text.push_str(s);
            spans.push(s.len().to_string());
        }
        spans.push(keys.map_or(0, |k| 1 + k as u32).to_string());
    }
    let (x, y, z) = a.work();
    let (l, m, n) = b.work();
    println!(
        "scripts\t{}\t{}\t{}\t{}\t{}\t{x},{y},{z},{l},{m},{n},{}",
        first.len(),
        compare as u8,
        same as u8,
        hex(&text),
        spans.join(","),
        a.matches(&b) as u8
    );
}

fn main() {
    let mut seed = 137u32;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 8) as usize) % n
    };
    if std::env::args().nth(1).as_deref() == Some("scripts") {
        return stream_sweep();
    }
    if std::env::args().len() > 1 {
        let words = [
            "0",
            "-0",
            "1",
            "1.0",
            "+.3",
            "-4",
            "1e310",
            "2e-332",
            "5E+2",
            "nan",
            "+INF",
            "é",
            "\0",
            "\u{2009}4",
            "0.25",
            "0x1",
            "+",
            ".",
            "4px",
            "1e-3",
            "4_5",
            "",
        ];
        let units = ["", "px", "px ", "", " px", "\u{a0}"];
        let sep = ["..", "..", "...", "..", ".", "\n..\t", "..", ""];
        let mut completed = 0;
        for _ in 0..1_000_000 {
            let mut word = || format!("{}{}", words[pick(words.len())], units[pick(units.len())]);
            let (a, b, s) = (word(), word(), word());
            let bounds = format!("{}{}{}", a, sep[pick(sep.len())], b);
            range(
                1 + pick(2) as u8,
                &bounds,
                (pick(2) == 1).then_some(&s),
                (pick(3) == 1).then_some("1"),
                (pick(3) == 1).then_some(("0", "1")),
                if pick(7) == 1 { "inherit" } else { "1" },
                if pick(9) == 1 { 13 } else { 11 },
                true,
            );
            completed += 1;
        }
        println!("{completed}");
        return;
    }
    for (k, b) in [
        (0, ""),
        (1, "0px"),
        (1, "2..3px"),
        (2, "2..1"),
        (2, "NaN..5"),
        (2, "-inf..4"),
        (2, "1.."),
        (2, ".."),
        (1, "0px..24px"),
        (2, "-1..+2"),
        (2, ".5..0.5"),
        (1, "\u{a0}-0.. 24px\n"),
        (2, "1e310..1e310"),
    ] {
        range(k, b, None, None, None, "12px", 11, false);
    }
    for s in [
        None,
        Some("0px"),
        Some("1"),
        Some(" 1px "),
        Some("2px"),
        Some("NaNpx"),
    ] {
        for old in [None, Some("1px")] {
            for limits in [None, Some(("0", "24px")), Some(("0", "20px"))] {
                range(1, "0px..24px", s, old, limits, "12px", 11, false);
            }
        }
    }
    for (v, c) in [(" inherit ", 11), ("6px", 12), ("6px", 500), ("6px", 0)] {
        range(1, "0..24px", None, None, None, v, c, false);
    }
    let a = ("a", ["foo", "B", "z", "è", "x"], Some(true));
    let b = ("b", ["", "B", "", "", ""], None);
    let d = ("a", ["fo", "oB", "z", "è", "x"], Some(true));
    for cmp in [true, false] {
        scripts(&[], &[], cmp, true);
        scripts(&[a], &[a], cmp, false);
        scripts(&[a, b], &[b, a], cmp, true);
        scripts(&[a], &[d], cmp, true);
        scripts(&[a], &[d, a], cmp, true);
        scripts(&[a], &[a, d], cmp, true);
        scripts(&[b, a], &[a], cmp, true);
        scripts(&[b], &[a], cmp, true);
        scripts(&[a, d], &[d], cmp, true);
        for i in 0..5 {
            let mut changed = a;
            changed.1[i] = "?";
            scripts(&[a], &[changed], cmp, true);
            changed.1[i] = "";
            scripts(&[a], &[changed], cmp, true);
        }
        for keys in [None, Some(false), Some(true)] {
            scripts(&[a], &[(a.0, a.1, keys)], cmp, true);
        }
        for _ in 0..16 {
            let options = [a, b, d, ("c", a.1, None)];
            let mut rows = || (0..pick(7)).map(|_| options[pick(4)]).collect::<Vec<_>>();
            scripts(&rows(), &rows(), cmp, true);
        }
    }
}
