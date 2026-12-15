// Mix all supported whitespace modes, multi-scalar lowercasing, delimiters,
// invalid bytes and valid but noncanonical function keys against stock Rust.
use exact_linux::{font, keys::chord_matches, Held};
use exact_scene::text::WhiteSpace;
mod linux;
#[link(name = "lx", kind = "static")]
unsafe extern "C" {}

fn stock_metrics(
    text: &str,
    space: WhiteSpace,
    size: f32,
    offer: u32,
    width: f32,
) -> exact_scene::Metrics {
    use exact_scene::text::{
        AxisOffer, Measurement, Paragraph, ResolvedStyle, StyledPlatform, TextRun,
    };
    let mut style = ResolvedStyle::initial();
    style.font_size = size;
    let mut paragraph = Paragraph::initial(style);
    paragraph.white_space = space;
    font::Measurer.measure(&Measurement {
        runs: &[TextRun::new(text, style)],
        paragraph,
        width: match offer {
            0 => AxisOffer::Definite(width),
            1 => AxisOffer::MinContent,
            _ => AxisOffer::MaxContent,
        },
        height: AxisOffer::MaxContent,
        exclusions: &[],
        atoms: Default::default(),
    })
}

fn main() {
    let mut overflow = 0;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (text, size) in [
        ("", 2147483648.0f32),
        ("\n", 2147483648.),
        ("aaaaaaaaaaaaaaaa", 2147483648.),
        ("", f32::MAX),
    ] {
        let rust = std::panic::catch_unwind(|| stock_metrics(text, WhiteSpace::Pre, size, 2, 0.0));
        let ok = linux::lx_measure(
            text.as_bytes(),
            size.to_bits(),
            2,
            0,
            2,
            &mut [0; 64],
            &mut [0; 3],
        )
        .unwrap();
        assert_eq!(ok, rust.is_ok(), "{text:?} {size}");
        overflow += usize::from(!ok);
    }
    std::panic::set_hook(hook);
    let mut scalars = 0u32;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut lower = [0; 3];
        let n = linux::base_char_case(c as u32, false, &mut lower).unwrap();
        assert!(n > 0 && n <= 3, "{c:?}");
        assert!(
            c.to_lowercase().eq(lower[..n as usize]
                .iter()
                .map(|&v| char::from_u32(v).unwrap())),
            "{c:?}"
        );
        assert_eq!(
            c.is_whitespace(),
            linux::base_whitespace(c as u32).unwrap(),
            "{c:?}"
        );
        scalars += 1;
    }
    let mut seed = 0x127896a3u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 4
    };
    let keys = [
        "",
        " ",
        "Plus",
        "Space",
        "A",
        "a",
        "é",
        "É",
        "İ",
        "i\u{307}",
        "K",
        "K",
        "Σ",
        "ς",
        "F01",
        "F35",
        "F36",
        "F9",
        "+",
        "++",
        "Enter",
        "ArrowRight",
        "Tab",
        "Escape",
        "Shift",
        "\0",
        "🚲",
        "\n",
    ];
    let mods = [
        "Meta+", "Control+", "Shift+", "Alt+", "Ctrl+", "+", "meta+", "",
    ];
    let pieces = [
        "",
        "a",
        "\n",
        "\r",
        "\t",
        "  ",
        " a ",
        "\x0b",
        "\x0c",
        "\u{a0}",
        "a\u{2000}",
        "İ",
        "É",
        "😄",
        "\0",
        "\r\n",
        "Σ",
        "\u{3000}",
        "\u{85}",
        "\u{2028}",
    ];
    let modes = [
        WhiteSpace::Normal,
        WhiteSpace::Nowrap,
        WhiteSpace::Pre,
        WhiteSpace::PreWrap,
        WhiteSpace::PreLine,
    ];
    let mut tests = 0;
    let mut invalid = 0;
    let mut dst = Vec::new();
    for i in 0..1_000_000 {
        let mut chord = String::new();
        for _ in 0..next() % 5 {
            chord.push_str(mods[next() as usize % mods.len()]);
        }
        let key = keys[next() as usize % keys.len()];
        chord.push_str(key);
        let name = if i % 2 == 0 {
            key
        } else {
            keys[next() as usize % keys.len()]
        };
        let bits = (next() & 15) as u8;
        let held = Held {
            shift: bits & 1 != 0,
            control: bits & 2 != 0,
            alt: bits & 4 != 0,
            meta: bits & 8 != 0,
        };
        assert_eq!(
            linux::lx_chord(chord.as_bytes(), name.as_bytes(), bits.into()).unwrap(),
            chord_matches(&chord, name, held),
            "{i} {chord:?} {name:?} {bits}"
        );
        let mut text = String::new();
        for _ in 0..next() % 10 {
            text.push_str(pieces[next() as usize % pieces.len()]);
        }
        if i % 100_000 == 0 {
            text.push_str(&"Z".repeat(1024));
        }
        let mode = next() % 5;
        let limit = match next() % 4 {
            0 => None,
            1 => Some(0),
            2 => Some(font::width(&text)),
            _ => Some(next() % 72),
        };
        let lines = font::wrap(&text, limit, modes[mode as usize]);
        let expected = lines.join("\n") + "\n";
        let widest = lines
            .iter()
            .map(|x| font::width(x.trim_end()))
            .max()
            .unwrap();
        dst.resize(text.len() * 2 + 1, 0);
        assert_eq!(
            linux::lx_width(text.as_bytes()).unwrap(),
            font::width(&text),
            "{i} {text:?}"
        );
        let n = linux::lx_wrap(text.as_bytes(), limit.unwrap_or(u32::MAX), mode, &mut dst).unwrap();
        assert_eq!(
            n,
            ((widest as u64) << 32) + expected.len() as u64,
            "{i} {text:?} {limit:?} {mode} {lines:?}"
        );
        assert_eq!(
            &dst[..expected.len()],
            expected.as_bytes(),
            "{i} {text:?} {limit:?} {mode}"
        );
        let size = [0.0, 16.0, 23.9, 24.0, 41.0, 64.0][i % 6];
        let offer = if limit.is_none() {
            2
        } else if limit == Some(0) {
            1
        } else {
            0
        };
        let width = limit.unwrap_or_default() as f32;
        let metrics = stock_metrics(&text, modes[mode as usize], size, offer, width);
        let mut m = [0; 3];
        assert!(
            linux::lx_measure(
                text.as_bytes(),
                size.to_bits(),
                offer,
                width.to_bits(),
                mode,
                &mut dst,
                &mut m
            )
            .unwrap(),
            "{i} {text:?} {size} {limit:?}"
        );
        assert_eq!(
            metrics,
            exact_scene::Metrics::new(m[0] as f32, m[1] as f32, m[2] as f32),
            "{i} {text:?} {size} {limit:?} {mode}"
        );
        let mut bytes = text.into_bytes();
        bytes.push(i as u8);
        if std::str::from_utf8(&bytes).is_err() {
            assert_eq!(linux::lx_width(&bytes).unwrap(), u32::MAX);
            assert_eq!(linux::lx_wrap(&bytes, 0, mode, &mut dst).unwrap(), u64::MAX);
            assert!(!linux::lx_chord(&bytes, name.as_bytes(), 0).unwrap());
            invalid += 1;
        }
        tests += 1;
    }
    println!("{{\"metric_refusals\":{overflow},\"scalars\":{scalars},\"per_entry\":{tests},\"invalid\":{invalid}}}");
}
