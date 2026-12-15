// Differential grammar generator for the non-lexer text boundaries.
// Parser facts from the motion and kernel-style owners are separate inputs.
use contract_lower::{
    dataset::{part_value, PAINT_PARTS},
    part_colors::components,
};
use exact_kernel_style::{style::BoxShadows, Color, ColorValue};
use exact_motion::{Property, TimingFunction, TransitionProperty, Transitions};
use web_edits::{web_edits_components, web_paint_literal_color, web_part_rule};

fn main() {
    let mut seed = 0xb1034a27u32;
    let mut pick = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % n
    };
    let words = [
        "",
        "red",
        "rebeccapurple",
        "rgb(1, 2, 3)",
        "rgb(3 9 20 / 45%)",
        "unknown",
        "hsl(30 24% 50%)",
        ")",
        "(",
        "rgb(",
        "red)",
        "blue",
        "#000",
        "#010203",
        "#00ff11aa",
        "#fea1",
        "light-dark(red,blue)",
        "transparent",
        "currentColor",
        "auto",
        "🍇",
        "#",
        "\0",
        "color(display-p3 1 0 0)",
    ];
    let spaces = ["", " ", "\t", "\u{2003}", "\n", "\r\n", "   ", " \x0c", ","];
    let mut css = [0; 4096];
    let mut spans = [0; 4];
    let mut totals = [0; 3];
    for i in 0..1_000_000 {
        let a = words[pick(words.len())];
        let b = words[pick(words.len())];
        let left = spaces[pick(spaces.len())];
        let right = spaces[pick(spaces.len())];
        let pair = if pick(2) == 0 {
            format!("light-dark({a},{b})")
        } else {
            a.to_owned()
        };
        let color = format!("{left}{pair}{right}");
        let literal = Color::parse(&color).is_some()
            || matches!(
                ColorValue::parse_light_dark(&color),
                Some(ColorValue::LightDark(..))
            );
        assert_eq!(
            web_paint_literal_color(color.as_bytes()).unwrap(),
            literal,
            "literal {i}: {color:?}"
        );
        totals[0] += u32::from(literal);
        let text = format!("{color}{b}{left}");
        let property = if pick(8) == 0 {
            "color"
        } else {
            "scrollbar-color"
        };
        let result =
            web_edits_components(property.as_bytes(), text.as_bytes(), &mut spans).unwrap();
        match components(property, &text) {
            Err(_) => assert_eq!(result, -3, "components {i}: {text:?}"),
            Ok(parts) => {
                totals[1] += 1;
                assert_eq!(result as usize, parts.len(), "components {i}: {text:?}");
                for (p, s) in parts.iter().zip(spans.chunks_exact(2)) {
                    assert_eq!(
                        *p,
                        &text[s[0] as usize..(s[0] + s[1]) as usize],
                        "components {i}: {text:?}"
                    );
                }
            }
        }
        let (_, key, prop) = PAINT_PARTS[pick(PAINT_PARTS.len())];
        let name = format!("data-{key}");
        let value = match pick(12) {
            0 => format!("{}px", pick(65538)),
            1 => format!("blur({}.{}px)", pick(70), pick(999)),
            2 => format!("#{:06x}", pick(1 << 24)),
            3 => format!("#{:08x}", seed_bytes(i)),
            4 => format!("0 1px 2px {a}"),
            5 => "box-shadow 1s ease".into(),
            6 => format!("0 0 2px red{}", char::from((i % 256) as u8)),
            7 => format!("{}", pick(65538)),
            8 => [
                "blur(64.0000000001px)",
                "65535px",
                "65536px",
                "blur(1.px)",
                "none",
            ][pick(5)]
            .into(),
            _ => text,
        };
        let parsed=match prop {
            "box-shadow"=>BoxShadows::check(&value).is_ok(),
            "transition"=>Transitions::parse(&value).is_ok_and(|t|matches!(t.0.as_slice(),[item] if item.property==TransitionProperty::Property(Property::BoxShadow) && matches!(item.timing,TimingFunction::Easing(_)))),
            _=>false,
        };
        let accepted = part_value(prop, &value);
        let n = web_part_rule(name.as_bytes(), value.as_bytes(), parsed, 0, &mut css).unwrap();
        assert!(
            if accepted { n > 0 } else { n == -3 },
            "part {i}: {name:?} {value:?}, expected {accepted} observed {n}"
        );
        totals[2] += u32::from(accepted);
    }
    println!(
        "1000000 each; accepted literal, components, part {:?}",
        totals
    );
}

fn seed_bytes(i: u32) -> u32 {
    i.wrapping_mul(0x91a1225d)
}
