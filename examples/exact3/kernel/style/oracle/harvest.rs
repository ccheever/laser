// Capture with the stock library, then replay through the adapter. Each line is one case.
use exact_kernel_style::position_try::BlockTactic;

fn emit(group: &str, data: &[u8]) {
    print!("{group} ");
    for b in data {
        print!("{b:02x}");
    }
    println!();
}

fn tactic(input: [u8; 4]) {
    let mut data = input.to_vec();
    let result = BlockTactic::from_sides(input).map_or(u32::MAX, |v| u32::from_le_bytes(v.sides()));
    data.extend(result.to_le_bytes());
    emit("tactic", &data);
}

fn main() {
    if let Some(text) = std::env::args().nth(1) {
        exact_kernel_style::diagnostic(format_args!("{text}"));
        return;
    }
    safe_area_cases();
    diagnostic_cases();
    viewports();
    ratios();
    fallback_cases();
    pretty_cases();
    tactic(BlockTactic::default().sides());
    for i in 0u32..625 {
        tactic([1, 5, 25, 125].map(|d| ((i / d) % 5) as u8));
    }
    let mut seed = 0xc0de_491du32;
    for _ in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        tactic(seed.to_le_bytes());
    }
}

fn try_list(css: &str) {
    use exact_kernel_style::position_try::PositionTryFallbacks;
    let expected = PositionTryFallbacks::parse(css).map(|v| v.css());
    let mut data = (css.len() as u32).to_le_bytes().to_vec();
    data.extend((expected.as_ref().map_or(0, String::len) as u32).to_le_bytes());
    data.extend(css.as_bytes());
    data.extend(expected.unwrap_or_default().as_bytes());
    emit("attempts", &data);
}

// Both authored and canonical literals are parser inputs in the round-trip tests.
fn literals(source: &str, sink: fn(&str)) {
    for text in source.split('"').skip(1).step_by(2) {
        if !text.contains('{') {
            sink(text);
        }
    }
}

fn fallback_cases() {
    let source = include_str!("../src/position_try.rs");
    literals(source.split_once("#[cfg(test)]").unwrap().1, try_list);
    for extra in [
        "nope",
        "\u{1680}nOnE\u{3000}",
        "\u{85}none\u{a0}",
        "\u{2003}none\u{202f}",
        "\u{205f}none\u{2028}",
        "\x0bnone",
        "flip-block\x0b",
        ",",
        ",flip-start",
        "flip-inline,,flip-block",
        "flip-block\x0cflip-start",
        "界",
        "flip-start\0",
    ] {
        try_list(extra);
    }
    let mut state = 0xfda1_1050u32;
    for _ in 0..96 {
        let mut text = String::new();
        for i in 0..=state % 8 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            if i > 0 {
                text.push_str([" ", ", ", "\t", ","][(state >> 16) as usize % 4]);
            }
            text.push_str(["FLIP-BLOCK", "flip-start", "flip-inline"][(state >> 8) as usize % 3]);
        }
        try_list(&text);
    }
}

fn ratio_case(input: Option<&str>, value: Option<AspectRatio>) {
    let mut data = Vec::new();
    let css = value.map(|v| v.css()).unwrap_or_default();
    let v = value.unwrap_or_default();
    let [w, h] = v.ratio.unwrap_or_default();
    let flags = u32::from(v.auto) | (u32::from(v.ratio.is_some()) << 1);
    for field in [
        input.map_or(u32::MAX, |s| s.len() as u32),
        css.len() as u32,
        if value.is_some() { flags } else { 0 },
        w.to_bits(),
        h.to_bits(),
        v.preferred().map_or(0, f32::to_bits),
        v.defers_to_natural() as u32,
        v.content_box() as u32,
    ] {
        data.extend(field.to_le_bytes());
    }
    data.extend(input.unwrap_or_default().as_bytes());
    data.extend(css.as_bytes());
    emit("ratio", &data);
}

fn ratio_text(input: &str) {
    ratio_case(Some(input), AspectRatio::parse(input));
}

fn ratios() {
    ratio_case(None, Some(AspectRatio::default()));
    let source = include_str!("../src/ratio.rs");
    literals(source.split_once("#[cfg(test)]").unwrap().1, ratio_text);
    let grammar = include_str!("../tests/grammar_and_recursion.rs");
    literals(
        grammar
            .split_once("fn aspect_ratio_numbers")
            .unwrap()
            .1
            .split("#[test]")
            .next()
            .unwrap(),
        ratio_text,
    );
    for s in [
        "auto/1",
        "AUTO 3 / 1",
        "aUtO",
        "1/0",
        "-0",
        "-0/-0.0",
        "0e2",
        "1 / AUTO",
        "2e-100",
        "1e38/1e-38",
        "1e-38/1e38",
        "1e39",
        "+1/+.3",
        "2/ 3/4",
        "2 \x0b",
        "∞",
        "1.000000059604644775390625",
        "3.4028235e38",
        "1.40129846e-45",
        "1/1auto",
        "1\t/\n5 auto",
        "1e500",
    ] {
        ratio_text(s);
    }
    for pair in [
        [f32::NAN, 2.],
        [-1., 3.],
        [1., f32::NEG_INFINITY],
        [f32::MAX, f32::MIN_POSITIVE],
        [0., 0.],
        [-0., 1.],
        [1., f32::INFINITY],
    ] {
        ratio_case(
            None,
            Some(AspectRatio {
                auto: false,
                ratio: Some(pair),
            }),
        );
    }
    let mut seed = 0x84114107u32;
    for _ in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let w = seed % 10000;
        let h = (seed >> 16) % 1000;
        let e = (seed >> 8) as i32 % 100 - 50;
        ratio_text(&format!("{w}e{e} / {h} auto"));
    }
}
use exact_kernel_style::ratio::AspectRatio;

mod pixel {
    include!("pixel.inc");
}

fn viewport_text(s: &str) {
    use exact_kernel_style::style::relative::{parse, Unit};
    let (tag, bits) = match parse(s) {
        Some((Unit::Viewport(unit), v)) => (unit as u32, v.to_bits()),
        _ => (u32::MAX, 0),
    };
    let mut data = Vec::new();
    for field in [
        s.len() as u32,
        tag,
        bits,
        pixel::parse_pixel_length(s).map_or(u32::MAX, f32::to_bits),
    ] {
        data.extend(field.to_le_bytes());
    }
    data.extend(s.as_bytes());
    emit("length", &data);
}

fn viewports() {
    use exact_kernel_style::{Env, ViewportUnit};
    viewport_text("9");
    viewport_text("9e-900");
    for (i, unit) in ViewportUnit::ALL.into_iter().enumerate() {
        let mut name = [0u8; 4];
        name[..unit.name().len()].copy_from_slice(unit.name().as_bytes());
        for (w, h) in [
            (640., 320.),
            (112., 900.),
            (0., -0.),
            (-0., 0.),
            (f32::NAN, 9.),
            (f32::INFINITY, -2.),
            (17., f32::NAN),
            (-1., -2.),
        ] {
            for screen in [None, Some((h, w))] {
                let mut env = Env::default();
                env.viewport_width = w;
                env.viewport_height = h;
                env.screen = screen;
                let mut data = Vec::new();
                for field in [
                    i as u32,
                    unit as u32,
                    u32::from_le_bytes(name),
                    w.to_bits(),
                    h.to_bits(),
                    screen.is_some() as u32,
                    h.to_bits(),
                    w.to_bits(),
                    unit.basis(&env).to_bits(),
                ] {
                    data.extend(field.to_le_bytes());
                }
                emit("basis", &data);
            }
        }
        viewport_text(&format!(" +1e1{} ", unit.name().to_ascii_uppercase()));
        for n in [
            "1",
            "0",
            "-1",
            "10",
            "-0",
            "3.4028235e38",
            "+.002",
            "1e-46",
            "1.000000059604644775390626",
        ] {
            viewport_text(&format!("{n}{}", unit.name()));
        }
    }
    let grammar = include_str!("../tests/grammar_and_recursion.rs");
    literals(
        grammar
            .split_once("fn line_height_pixel_strings")
            .unwrap()
            .1
            .split("#[test]")
            .next()
            .unwrap(),
        viewport_text,
    );
    let relative = include_str!("../src/style/relative.rs");
    literals(
        relative
            .split_once("fn viewport_units_use_css_numbers")
            .unwrap()
            .1
            .split("#[test]")
            .next()
            .unwrap(),
        viewport_text,
    );
    for s in [
        "\t+0.25dVh\r",
        "0",
        "0.0E+3",
        "1e-500",
        "1e-500px",
        "-0e-50",
        "+0px",
        ".5PX",
        "1 px",
        "-1px",
        "3.4028234663852886e38px",
        "-3.4028234663852886e38px",
        "-3.4028235e38px",
        "3.4028234e38px",
        "3.4028235e38px",
        "1e500px",
        "1.0vmax ",
        "\x0b1vw",
        "2wv",
        "界vw",
        "",
    ] {
        viewport_text(s);
    }
    let mut state = 0x15222413u32;
    for _ in 0..64 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let unit = ViewportUnit::ALL[state as usize % 10].name();
        viewport_text(&format!("{}e-{}{}", state, state % 60, unit));
    }
}
// Exercise the real locked stderr path in child processes. The parent
// owns the receiving end and can force a broken stream without a race.
use std::process::{Command, Stdio};

fn diagnostic_cases() {
    let exe = std::env::current_exe().unwrap();
    for text in ["", "plain", "two\nlines", "界é\n", "the last slot 0x000f"] {
        let output = Command::new(&exe).arg(text).output().unwrap();
        assert!(output.status.success() && output.stdout.is_empty());
        let mut data = (text.len() as u32).to_le_bytes().to_vec();
        data.extend((output.stderr.len() as u32).to_le_bytes());
        data.extend(text.as_bytes());
        data.extend(&output.stderr);
        emit("diagnostic", &data);
    }
    #[cfg(unix)]
    {
        use std::os::{fd::OwnedFd, unix::net::UnixStream};
        let (receiver, writer) = UnixStream::pair().unwrap();
        drop(receiver);
        let output = Command::new(exe)
            .arg("dropped")
            .stderr(Stdio::from(OwnedFd::from(writer)))
            .output()
            .unwrap();
        assert!(output.status.success() && output.stdout.is_empty());
    }
}

fn pretty_cases() {
    use exact_kernel_style::position_try::PositionTryFallbacks;
    assert_eq!(
        PositionTryFallbacks::default(),
        PositionTryFallbacks::parse("none").unwrap()
    );
    for text in [
        "none",
        "flip-start",
        "flip-block flip-start",
        "flip-inline, flip-block flip-start",
        "flip-inline flip-start flip-block, flip-block, flip-start flip-inline",
    ] {
        let list = PositionTryFallbacks::parse(text).unwrap();
        for pretty in [false, true] {
            let printed = if pretty {
                format!("{list:#?}")
            } else {
                format!("{list:?}")
            };
            let mut bytes = vec![pretty as u8];
            bytes.extend((text.len() as u32).to_le_bytes());
            bytes.extend((printed.len() as u32).to_le_bytes());
            bytes.extend(text.as_bytes());
            bytes.extend(printed.as_bytes());
            emit("pretty", &bytes);
        }
    }
}

fn safe_area_cases() {
    use exact_kernel_style::{RowValue, StyleId, StyleProps, StyleValue};
    let mut style = StyleProps::default();
    let mut capture = |input: &str| {
        let id = StyleId::SafeArea;
        let result = style.set_dynamic(id, &StyleValue::Text(input.into()));
        let bits = match (result, style.get(id)) {
            (Ok(()), RowValue::Number(v)) => v as u32,
            (Err(_), _) => u32::MAX,
            _ => unreachable!(),
        };
        let mut bytes = (input.len() as u32).to_le_bytes().to_vec();
        bytes.extend(bits.to_le_bytes());
        bytes.extend(input.as_bytes());
        emit("safe_area", &bytes);
    };
    for input in [
        "",
        "  ",
        "auto",
        "none",
        "top bottom",
        "keyboard bottom",
        "container keyboard",
        "container bottom align bottom",
        "top top",
        "container keyboard left align bottom",
        "none bottom",
        " auto",
        "none ",
        "\t\n\r\x0c auto ",
        "\n\tnone\x0c\r",
        "\x0bauto",
        "auto\x0b",
        "none\u{a0}",
        "auto\0",
        "KEYBOARD",
        "bottom align",
        "align bottom",
        "align auto",
        "bottom align bottom extra",
        "left align bottom",
        "keyboard keyboard",
        "container container",
        "keyboard bottom align bottom",
        "bottom\x0balign bottom",
        "left 界",
    ] {
        capture(input);
    }
    let words = ["container", "keyboard", "top", "right", "bottom", "left"];
    for mask in 0..64 {
        let mut parts: Vec<_> = words
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, s)| *s)
            .collect();
        capture(&parts.join(" "));
        capture(&format!("{} align bottom", parts.join("\t")));
        parts.reverse();
        capture(&format!("\r{} \n", parts.join("\x0c")));
        if let Some(first) = parts.first() {
            capture(&format!("{} {first}", parts.join(" ")));
        }
    }
}
