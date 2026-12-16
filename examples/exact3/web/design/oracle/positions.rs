// Use both real function bodies, including the adapter's panic site.
include!("position_inputs.rs");
mod linked {
    use super::{exact_forma, exact_session_host};
    use design as k;
    include!("errors.rs");
    include!("position_adapter.rs");
}

fn main() {
    use exact_forma::*;
    use std::panic::catch_unwind;
    std::panic::set_hook(Box::new(|info| {
        if !info
            .to_string()
            .contains("attempt to subtract with overflow")
        {
            eprintln!("{info}");
        }
    }));
    let mut counts = [0usize; 3];
    let mut check = |src: &str,
                     old: &str,
                     line,
                     col,
                     kind,
                     value: &str,
                     bounds: &str,
                     step: Option<&str>,
                     limits: Option<(&str, &str)>,
                     prior: Option<&str>| {
        let dial = Dial {
            kind,
            value: At {
                line,
                col,
                value: old.into(),
            },
            range: limits.map(|(a, b)| (a.into(), b.into())),
            meta: prior
                .into_iter()
                .map(|p| ("step".into(), p.into()))
                .collect(),
        };
        let spec = exact_session_host::DialRange {
            bounds: bounds.into(),
            step: step.map(str::to_owned),
        };
        let classify = |err: Box<dyn std::any::Any + Send>| {
            err.downcast_ref::<&str>()
                .copied()
                .map(str::to_owned)
                .or_else(|| err.downcast_ref::<String>().cloned())
                .unwrap_or_default()
        };
        let rust = catch_unwind(|| with_dial_range(src, "scale", Some(&dial), value, &spec))
            .map_err(classify);
        let k = catch_unwind(|| linked::with_dial_range(src, "scale", Some(&dial), value, &spec))
            .map_err(classify);
        assert_eq!(rust,k,"input #{} {src:?} {old:?} {line}/{col} {} {value:?} {bounds:?} {step:?} {limits:?} {prior:?}",
                   counts.iter().sum::<usize>(),kind.name());
        counts[match rust {
            Ok(Ok(_)) => 0,
            Ok(Err(_)) => 1,
            Err(_) => 2,
        }] += 1;
    };
    let sample = "µ\n  scale = 4px // test\n";
    for (src, old, line, col) in [
        (sample, "", 3, 1),
        (sample, "", 3, 2),
        (sample, "", 1, 2),
        (sample, "", 1, 1),
        ("µ\n4px\n", "\n4px", 2, 0),
        ("x", "", 0, 1),
        ("x", "x", 0, 0),
        ("", "", 1, 0),
        ("x", "", u32::MAX, 1),
        ("x", "x", 1, u32::MAX),
        ("a\r\n4px", "4px", 2, 1),
    ] {
        check(
            src,
            old,
            line,
            col,
            DialKind::Length,
            "4px",
            "0px..24px",
            None,
            None,
            None,
        );
    }
    check(
        &("x\n".repeat(524288) + "4px"),
        "4px",
        524289,
        1,
        DialKind::Length,
        "4px",
        "0px..24px",
        None,
        None,
        None,
    );
    let overflow = "9".repeat(400);
    let fraction = format!("0.{}1", "0".repeat(800));
    let words = [
        "",
        "0",
        "-0",
        "+0",
        "0e5",
        "-2",
        "4",
        "4.0",
        "1.e3",
        "0x10",
        "1e",
        "1_000",
        "-infinity",
        "inF",
        "NaN",
        "1px",
        "px",
        "1PX",
        "1 px",
        "-1px",
        "0px",
        "24px",
        "1e-400",
        "4.9e-324",
        "2.4703282292062328e-324",
        "2.4703282292062327e-324",
        "1.7976931348623157e308",
        "1.7976931348623159e308",
        &overflow,
        &fraction,
    ];
    for word in words {
        for kind in [DialKind::Number, DialKind::Length] {
            check(
                sample,
                "4px",
                2,
                11,
                kind,
                "4px",
                &format!("{word}..{word}"),
                None,
                None,
                None,
            );
        }
    }
    let space = [
        "", " ", "\t", "\r\n", "\u{3000}", "\u{85}", "\u{1680}", "\u{2028}", "\u{b}", "\u{c}",
        "\u{200b}", "\u{feff}", "\0", "🙂",
    ];
    let separators = ["..", ".", "...", "…", "..", "..", "..", ""];
    let sources = [
        "",
        "µ\n4px\n",
        sample,
        "🙂\r\n",
        "a\0b",
        "scale = 4px",
        "\n",
        "\n\n",
        "x",
    ];
    let old = ["", "4px", "\n4px", "µ", "🙂", "\n", "x", "\0"];
    let mut seed = 0x7fdb1363955ad82du64;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % n
    };
    for i in 0..1_000_000 {
        let (src, text, line, col) = if i % 2 == 0 {
            [
                (sample, "4px", 2, 11),
                ("µ\n4px\n", "\n4px", 2, 0),
                ("x", "", 0, 1),
                ("x", "x", 0, 0),
                ("µ", "", 1, 2),
                ("µ", "", 1, 3),
                ("", "", 1, 0),
                ("4px", "4px", 1, 1),
            ][pick(8)]
        } else {
            (
                sources[pick(sources.len())],
                old[pick(old.len())],
                pick(5) as u32,
                pick(16) as u32,
            )
        };
        let kind = [DialKind::Color, DialKind::Length, DialKind::Number][pick(3)];
        let value = ["inherit", "\u{3000}inherit", "INHERIT", "4px", "0"][pick(5)];
        let (a, b) = (words[pick(words.len())], words[pick(words.len())]);
        let bounds = match pick(5) {
            0 => "0px..24px".into(),
            1 => "0..24".into(),
            _ => format!(
                "{}{a}{}{}{}{b}{}",
                space[pick(14)],
                space[pick(14)],
                separators[pick(8)],
                space[pick(14)],
                space[pick(14)]
            ),
        };
        let step = (pick(3) == 0).then(|| words[pick(words.len())]);
        let prior = (pick(3) == 0).then(|| words[pick(words.len())]);
        let limits = match pick(7) {
            0 => Some((a, b)),
            1 => Some(("0", "24")),
            2 => Some(("0px", "24px")),
            _ => None,
        };
        check(
            src, text, line, col, kind, value, &bounds, step, limits, prior,
        );
    }
    println!("{counts:?}");
}
