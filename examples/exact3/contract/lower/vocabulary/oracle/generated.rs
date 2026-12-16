// Deterministic differential inputs for the public text readers.
use contract_lower::{dataset, part_colors, vocab};
use exact_kernel_style::style::{Color, ColorValue};
mod k {
    include!(env!("VOCAB_ABI"));
}

fn shadow(s: &[u8]) -> bool {
    let mut answers = Vec::new();
    let mut range = [0; 2];
    loop {
        match k::cl_dataset_shadow(s, &answers, &mut range).unwrap() {
            0 => return true,
            1 => return false,
            3 => {
                let word = std::str::from_utf8(&s[range[0] as usize..range[1] as usize]).unwrap();
                answers.push(u8::from(
                    ColorValue::parse_light_dark(word).is_some() || Color::parse(word).is_some(),
                ));
            }
            status => panic!("shadow {s:?}: {status}"),
        }
    }
}

fn main() {
    let mut seed = 1086u64;
    let mut next = |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 32) as usize % n
    };
    let mut dst = [0u8; 1024];
    let mut spans = [0; 4];
    let mut scratch = Vec::new();
    let mut clauses = Vec::new();
    let mut edges = Vec::new();
    let mut counts = [0u64; 12];
    let atoms = [
        "",
        "auto",
        "red",
        "blue",
        "(",
        ")",
        "(a b)",
        "rgba(10, 20, 30, .5)",
        "  ",
        "a\nb",
        "\t",
        "\u{b}",
        "\u{a0}",
        "\u{2002}",
        "\u{0}",
        "\u{7f}",
        "\u{1f}",
        "☀",
        "\\",
        "<",
        ">",
        "\"",
        "rgb(1 2 3)",
        "var(--x, rgb(1 2 3))",
    ];
    let words = [
        "",
        "a",
        "-",
        "0",
        "9",
        "symbol",
        "bitmap",
        "exact",
        "data",
        "title",
        "z",
        "app",
        "testid",
        "Z",
        "é",
        "fit-content",
        "large",
        "medium",
        "NaN",
        "inf",
        "0%",
        "100%",
        "-0.0",
        "0.5",
        "1e-9",
        "101%",
        "1e309",
        "9999999999999999",
        "00",
        "%",
    ];
    for i in 0..1_000_000usize {
        let w = words[next(words.len())];
        let a = atoms[next(atoms.len())];
        let b = atoms[next(atoms.len())];
        let c = atoms[next(atoms.len())];
        let x = next(80000);
        let name = match i % 6 {
            0 => format!("{w}-{x}"),
            1 => format!("{w}{a}"),
            2 => format!("a{x}-{w}"),
            3 => format!("{}{}", w, words[next(words.len())]),
            4 => w.into(),
            _ => format!("a{x}"),
        };
        let n = name.as_bytes();
        assert_eq!(
            k::cl_dataset_is_word(n).unwrap(),
            dataset::is_word(&name),
            "word {i} {name:?}"
        );
        counts[0] += 1;
        assert_eq!(
            k::cl_dataset_reserved(n).unwrap(),
            dataset::reserved(&name),
            "reserved {i} {name:?}"
        );
        counts[1] += 1;
        let key = if i % 3 == 0 {
            name.clone()
        } else {
            format!("data-{name}")
        };
        let off = k::cl_dataset_word(key.as_bytes()).unwrap();
        assert_eq!(
            key.get(off as usize..),
            dataset::word(&key),
            "prefix {i} {key:?}"
        );
        counts[2] += 1;
        let colors = match i % 8 {
            0 => format!("{a} {b}"),
            1 => format!("({a} {b}) {c}"),
            2 => format!("{a}{b}{c}"),
            3 => format!("rgb({x} {a}) var(--x, {b})"),
            4 => format!("{a} {b} {c}"),
            5 => format!("{}({a}){} {b}", "(".repeat(i % 33), ")".repeat(i % 33)),
            6 => format!("{a} auto {b}"),
            _ => format!("{a} {x}"),
        };
        let prop = if i % 17 == 0 {
            "color"
        } else {
            "scrollbar-color"
        };
        let len =
            k::cl_part_colors_components(prop.as_bytes(), colors.as_bytes(), &mut spans).unwrap();
        let rust = part_colors::components(prop, &colors);
        let got = match len {
            0..=2 => Ok(spans
                .chunks_exact(2)
                .take(len as usize)
                .map(|r| &colors[r[0] as usize..r[1] as usize])
                .collect::<Vec<_>>()),
            3 => Err("scrollbar-color takes auto or a thumb color followed by a track color"),
            _ => panic!("component {i} {colors:?}"),
        };
        assert_eq!(got, rust, "component {i} {colors:?}");
        counts[3] += 1;
        let check = k::cl_part_colors_check_part_colors(
            prop.as_bytes(),
            b"color",
            true,
            colors.as_bytes(),
            &mut spans,
            &mut dst,
        )
        .unwrap();
        assert_eq!(
            check & 0xffffffff,
            u64::from(len),
            "part check {i} {colors:?}"
        );
        if let Err(message) = rust {
            assert_eq!(
                &dst[..(check >> 32) as usize],
                message.as_bytes(),
                "pair {i} {colors:?}"
            );
        }
        if (1..=2).contains(&len) {
            assert_eq!(
                check >> 32,
                u64::from(exact_kernel_style::StyleId::TextColor.bit()),
                "target {i} {colors:?}"
            );
        }
        counts[4] += 1;
        let d = match i % 5 {
            0 => format!("{}.{x}%", x % 102),
            1 => format!("{}e-{}", x, x % 330),
            2 => format!("{w}{a}"),
            3 => format!("{x}%"),
            _ => w.to_owned(),
        };
        assert_eq!(
            k::cl_vocab_detent_word(d.as_bytes()).unwrap(),
            vocab::detent_word(&d),
            "detent {i} {d:?}"
        );
        counts[5] += 1;
        let parts = [w, d.as_str(), words[next(words.len())]];
        let combined = parts.concat();
        let mut total = 0;
        let ends = parts.map(|p| {
            total += p.len();
            u32::try_from(total).unwrap()
        });
        let bad = k::cl_vocab_detent_out_of_order(combined.as_bytes(), &ends).unwrap();
        assert_eq!(
            parts.get(bad as usize).copied(),
            vocab::detent_out_of_order(&parts),
            "order {i} {parts:?}"
        );
        counts[6] += 1;
        let (property, value) = match i % 8 {
            0 => ("height", format!("{x}px")),
            1 => ("border-width", format!("{w}{x}")),
            2 => ("width", format!("{x}{a}")),
            3 => ("border-radius", format!("00{x}")),
            4 => ("backdrop-filter", format!("blur({}.{}px)", x % 66, x)),
            5 => ("backdrop-filter", format!("blur({w}{x}px)")),
            6 => ("background-color", format!("#{x:06x}")),
            _ => ("background-color", format!("#{x:05x}{a}")),
        };
        assert_eq!(
            k::cl_dataset_part_value(property.as_bytes(), value.as_bytes(), false, false).unwrap(),
            dataset::part_value(property, &value),
            "paint {i} {property} {value:?}"
        );
        counts[7] += 1;
        let timings = [
            "",
            "linear",
            "ease",
            "ease-in-out",
            "steps(2)",
            "cubic-bezier(.5,0,.5,1)",
            ", width 1s",
            "\n",
            "spring(1, 2, 3)",
            "infinite",
        ];
        let t = format!(
            "{} {}ms {}",
            if i % 7 == 0 { w } else { "box-shadow" },
            x,
            timings[next(timings.len())]
        );
        scratch.resize(99 + 2 * t.len(), 0.);
        let valid = k::cl_dataset_transition(t.as_bytes(), &mut scratch).unwrap();
        assert_eq!(
            k::cl_dataset_part_value(b"transition", t.as_bytes(), false, valid).unwrap(),
            dataset::part_value("transition", &t),
            "transition {i} {t:?}"
        );
        counts[8] += 1;
        let s = match i % 4 {
            0 => format!("{x}px 0 {a}"),
            1 => format!("{a} 0 0, 1px 2px {b}"),
            2 => format!("inset 1px {x}px 2px red"),
            _ => format!("{a} {b}"),
        };
        let valid = shadow(s.as_bytes());
        assert_eq!(
            k::cl_dataset_part_value(b"box-shadow", s.as_bytes(), valid, false).unwrap(),
            dataset::part_value("box-shadow", &s),
            "shadow {i} {s:?}"
        );
        counts[9] += 1;
        let clauses_in = [
            "tap()",
            "pan()",
            "long-press()",
            "swipe(left)",
            "pinch()",
            "tap(",
            "",
            "sequence(0,1)",
            "require-failure(0,1)",
            "swipe(sideways)",
            "rotate()",
        ];
        let first = clauses_in[next(clauses_in.len())];
        let last = clauses_in[next(clauses_in.len())];
        let g = match i % 5 {
            0 => format!("{first};{last}"),
            1 => format!("tap(); {first}; sequence(0,{x})"),
            2 => format!("{first}; {a}"),
            3 => format!("pan({x});{last}"),
            _ => format!("{first}; {last}; require-failure(1,0)"),
        };
        let cap = (k::motion_dsl_capacity(g.as_bytes()).unwrap() >> 32) as usize;
        clauses.resize(121 * cap.min(256), 0.);
        edges.resize(5 * cap, 0.);
        let len = k::cl_dataset_gesture(g.as_bytes(), &mut clauses, &mut edges, &mut dst).unwrap();
        let msg = exact_motion::gesture::parse_gesture_dsl(&g)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert_eq!(
            dst.get(..len as usize),
            Some(msg.as_bytes()),
            "gesture {i} {g:?}"
        );
        counts[10] += 1;
        let key = if i % 8 == 0 {
            part_colors::COLORS[next(part_colors::COLORS.len())].1
        } else {
            &name
        };
        let idx = k::cl_part_colors_property(key.as_bytes()).unwrap();
        assert_eq!(
            part_colors::COLORS.get(idx as usize).map(|r| r.2),
            part_colors::property(key),
            "property {i} {key:?}"
        );
        counts[11] += 1;
    }
    for (tag, count) in [
        "word",
        "reserved",
        "prefix",
        "components",
        "color_request",
        "detent",
        "detent_order",
        "paint",
        "transition",
        "shadow",
        "gesture",
        "property",
    ]
    .iter()
    .zip(counts)
    {
        println!("{tag} {count}");
    }
}
