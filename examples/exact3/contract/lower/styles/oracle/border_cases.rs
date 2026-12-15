use super::*;
use exact_kernel_style::{
    style::{scale, theme},
    StyleProps, StyleValue,
};
include!("border_body.rs");

fn sample(name: &str, text: &str) {
    let span = Span::point(75, 9);
    let list = words(text);
    let mut input = vec![list.len().try_into().unwrap()];
    input.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
    input.extend(text.as_bytes());
    for w in list {
        let mut probe = StyleProps::default();
        let reply = if probe
            .set_dynamic(StyleId::BorderColorTop, &StyleValue::Text(w.into()))
            .is_ok()
        {
            1
        } else if let Some(edit) = crate::edits::role_hint(w, true) {
            let at = text.find(w).unwrap();
            input.push(3);
            input.extend((at as u32).to_le_bytes());
            let message = edit.shifted(at).lead(name, text);
            input.extend((message.len() as u32).to_le_bytes());
            input.extend(message.as_bytes());
            continue;
        } else {
            8 + u8::from(theme::bound())
                + 2 * u8::from(theme::names(w))
                + 4 * u8::from(scale::is_base(w))
                + 8 * u8::from(theme::measure(w, |k, _| k == theme::Kind::Length).is_some())
        };
        input.push(reply);
    }
    let mut out = vec![];
    let status = match border(name, text, span) {
        Ok(values) => {
            for v in values {
                out.extend((v.len() as u32).to_le_bytes());
                out.extend(v.as_bytes());
            }
            0
        }
        Err(e) => {
            assert_eq!(e.span, span);
            out.extend(format!("{}\0{}", e.id, e.message).as_bytes());
            1u64 << 32
        }
    };
    emit("border", name, &input, status | out.len() as u64, &out);
}
pub fn run() {
    for bound in [false, true] {
        let _scope = bound.then(|| {
            theme::declarations([
                ("ink.brand", "#00ff00", false),
                ("scale.size", "2px", false),
            ])
        });
        for name in ["border", "column-rule", "outline", "border-left"] {
            for s in [
                "",
                "  \n\t",
                "1px solid red",
                "DASHED thin #abc",
                "red -exact-hairline inset",
                "0",
                "0px",
                "0pt",
                "-0",
                "0.1pt",
                "1",
                "1pt",
                "2PX",
                "1e-100",
                "-1e-99",
                "1e100px",
                "1px 2pt",
                "1pt dotted 0",
                "solid hidden",
                "red blue",
                "red blue thin",
                "red inset double",
                "thin dotted red",
                "solid -exact-secondary-label",
                "HIDDEN",
                "NONE",
                "medium",
                "THICK",
                "dotted",
                "Double",
                "groove",
                "ridge",
                "outset",
                "INSET",
                "dashed",
                "-EXACT-HAIRLINE",
                "currentColor",
                "light-dark(red, blue)",
                "rgb(1 2 3)",
                "\0",
                "\u{b}",
                "é",
                "a.b",
                "ink.brand",
                "scale.size",
                "bad.name",
                "unknown",
                "-exact-system-fill",
                "thin -exact-accent",
                "solid secondary-label",
                "solid secondary-label secondary-label",
                "-exact-xxxx",
                "2px\t-12px solid",
                "red\u{a0}solid",
                "a) b ( c",
                "0.0pt none #12345678",
            ] {
                sample(name, s);
            }
            for width in ["thick", "0", "2px", "1.2e2pt", "-exact-hairline", "thin"] {
                for style in ["solid", "inset", "DaShEd", "hidden", "dotted", "none"] {
                    for color in ["red", "currentcolor", "unknown.name"] {
                        sample(name, &format!("{style} {color} {width}"));
                    }
                }
            }
        }
    }
}
