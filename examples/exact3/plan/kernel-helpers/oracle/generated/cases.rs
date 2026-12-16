// The reference is Cargo's unmodified library. The other API calls the linked K ABI.
use crate::{activation, bridge, decorations, design, frames, uses};
use exact_kernel_style::{PropId, PropValue, SCHEMA_DIGEST, StyleId, StyleProps};
use exact_plan::{Value as V, builder::PlanBuilder};
use exact_plan_kernel_helpers as stock;
use std::collections::BTreeMap;

struct Stream(u64);
impl Stream {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize
    }
    fn pick<T: Copy>(&mut self, parts: &[T]) -> T {
        parts[self.next() % parts.len()]
    }
    fn damaged(&mut self, mut s: String) -> String {
        match self.next() % 32 {
            0 => s.clear(),
            1 => {
                s.pop();
            }
            2 => s.push('!'),
            3 => s.insert(0, '\n'),
            4 => s.push('\0'),
            _ => {}
        }
        s
    }
}
pub fn run() {
    const SEED: u64 = 0xf08a1c4921;
    let mut r = Stream(SEED);
    let mut counts = BTreeMap::new();
    let mut b = PlanBuilder::new(SCHEMA_DIGEST, 1);
    b.axis("mode", &["dark", "light"]);
    b.axis("dir", &["left", "right"]);
    b.icon("x", "star", "0 0 1 1", "path", "image");
    b.str("-exact-platform-color(ios labelColor, red)");
    let p = b.plan();
    // Theme tokens a face can name, under names that are not identifiers
    // (a hex spelling, a space, '#', the empty name, a synthetic name)
    // and with values padded by U+3000, plain or handled (audit finding 2).
    let names = ["x", "#fff", "a b", "", "red", "lime", "tint(1)", "a#b", "Canvas", "ink"];
    let values = [
        ["red", "blue", "green", "red", "blue", "nonsense", "#123456", "#0f0", "lime", "red"],
        [
            "\u{3000}red\u{3000}",
            " blue ",
            "\u{3000}green",
            "red\u{3000}",
            "\tblue",
            "\u{3000}",
            "#123456\u{3000}",
            "\u{3000}#0f0",
            " lime",
            "\u{3000}light-dark(red, blue)\u{3000}",
        ],
        [
            "\u{3000}color(--rec709 0.1 0.2 0.3)\u{3000}",
            "color(display-p3 1 0 0)",
            " color(--rec709 0 0 0)",
            "light-dark(red, blue)",
            "\u{3000}color(display-p3 0 1 0)",
            "-exact-label",
            "Canvas",
            "\u{3000}Canvas",
            "var(--exact-separator)",
            "-exact-platform-color(ios labelColor, red)",
        ],
    ];
    let themed_plans: Vec<_> = values
        .iter()
        .map(|row| {
            let mut b = PlanBuilder::new(SCHEMA_DIGEST, 1);
            b.str("-exact-platform-color(ios labelColor, red)");
            for (j, (name, value)) in names.iter().zip(row).enumerate() {
                b.theme_entry(name, if j == 9 { "LinkText" } else { "" }, value);
            }
            b.node(0, None, None, 0, &[], &[], None);
            b.finish().unwrap()
        })
        .collect();
    let mut context = String::new();
    for i in 0..1_000_000 {
        macro_rules! compare {
            ($name:ident,$input:expr,$a:expr,$b:expr) => {{
                let input = $input;
                let a = $a;
                let b = $b;
                if a != b {
                    let short = |s: String| s.chars().take(500).collect::<String>();
                    panic!(
                        "seed={SEED:#x} case={i} {} input={input:?}\nRust {}\nK {}",
                        stringify!($name),
                        short(format!("{a:?}")),
                        short(format!("{b:?}"))
                    );
                }
                *counts.entry(stringify!($name)).or_insert(0_u64) += 1;
            }};
        }
        let x = r.next() % 1000000;
        let space = r.pick(&["", "\t", " ", "\n", "\r\n", "\u{3000}"]);
        let word = r.pick(&[
            "",
            "a",
            "b",
            "a b",
            "a\\nb",
            "\\u0000",
            "☀",
            "😀",
            "\"",
            "\\uD800",
            "\\ud83d\\ude00",
            "\\t",
            "x\u{1}",
        ]);
        let a = r.pick(&[
            "null",
            "0",
            "-0",
            "false",
            "[]",
            "{}",
            "2.75",
            "-1",
            "1e10",
            "4294967296",
            "18446744073709551615",
            "1e999",
            // serde_json's own decimal rounding, not the nearest double.
            "1.797693134862315807e308",
            "1.797693134862315808e308",
            "-1797.693134862315808e305",
            "0.0001e312",
            "1e-99999999999",
            "18446744073709551616",
            "-9223372036854775809",
        ]);
        let depth = if i % 8192 == 0 {
            126 + r.next() % 5
        } else {
            r.next() % 6
        };
        let nested = format!("{}{a}{}", "[".repeat(depth), "]".repeat(depth));
        let doors = r.pick(&[r#"["web"]"#, "[]", "null", "[1]", r#"["w\u0065b"]"#, "{}"]);
        // serde_json keeps the last of duplicate keys and decodes escaped keys.
        let key = r.pick(&["doors", "d\\u006fors", "Doors"]);
        let later = r.pick(&[r#"["web"]"#, "[]", "null", "[1]", "{}"]);
        let shape = r.next() % 4;
        let face = r.damaged(match shape {
            0 => format!("{{\"{key}\":{doors},\"other\":{nested},\"doors\":{later}}}"),
            1 => format!("[{{\"doors\":{doors}}}]"),
            _ => format!("{{\"{key}\":{doors},\"other\":{nested},\"id\":{x}}}"),
        });
        let mut builder = PlanBuilder::new(SCHEMA_DIGEST, 1);
        builder.tool("x", "", [false; 3], "", exact_plan::ActionsId(0), [None; 3]);
        let id = builder.str(&face);
        let mut q = builder.plan().clone();
        q.tools[0].face = id;
        compare!(
            offers_tools,
            &face,
            stock::activation::offers_tools(&q),
            activation::offers_tools(&q)
        );
        let cap = r.pick(&stock::uses::Capability::ALL).name();
        let name = if i % 2 == 0 {
            format!("{cap}{space}")
        } else {
            format!("{word}{cap}{x}")
        };
        compare!(
            from_name,
            &name,
            stock::uses::Capability::from_name(&name).map(|c| c as u32),
            uses::Capability::from_name(&name).map(|c| c as u32)
        );
        let op = r.pick(&[
            "fs.read",
            "auth.session",
            "env.launch",
            "secret.keep",
            "sqlite.open",
            "device.local-auth",
            "runtime.x",
            "net.fetch",
            "env.read",
            "process.spawn",
            "surface.write",
        ]);
        let policy = r.pick(&[
            "user-presence",
            "biometry-any",
            "biometry-current-set",
            "device-credential",
            "bad",
            "",
        ]);
        let g = format!(
            "{space}{op} app:/a{x}\r\nsecret.keep {word}x {policy}{space}optional\n{op}{space}x"
        );
        compare!(
            with_grants,
            &g,
            stock::uses::Uses::NONE.with_grants(&g).to_string(),
            uses::Uses::NONE.with_grants(&g).to_string()
        );
        let kind = r.pick(&["forma-batch", "forma-snapshot", "forma-snapshot", "x"]);
        let s=r.damaged(format!(r#"{{"kind":"{kind}","base":"","structure":"{x}","design":"{word}","tokens":[{{"name":"{word}","value":"x","slices":["{x}"]}}],"scrub":{{"id":"z","rev":{a}}},"u":{nested}}}"#));
        compare!(
            edit_parse,
            &s,
            stock::design::Edit::parse(&s).map(|e| format!("{e:?}")),
            design::Edit::parse(&s).map(|e| format!("{e:?}"))
        );
        let s=r.damaged(format!(r#"{{"value":"{word}{x}","spans":[{{"name":"{word}","start":{a},"end":{x}}}],"u":{nested}}}"#));
        compare!(
            decode,
            &s,
            stock::decorations::decode(&s),
            decorations::decode(&s)
        );
        let id = r.pick(&[
            0,
            1,
            255,
            256,
            65535,
            StyleId::Width as u16,
            StyleId::TextColor as u16,
            (x % 256) as u16,
        ]);
        let val = r.pick(&[a, "\"red\"", "\"auto\"", "\"20%\"", "1", "false", "[]"]);
        let row = r.pick(&["[]", "[[]]", "[1]", "[[0,1]]", "null", "[[1,null]]"]);
        let s = match i % 53 {
            0 => "[]".to_string(),
            1 => "null".into(),
            2 => "true".into(),
            3 => "1".into(),
            4 => "\"a\"".into(),
            _ => r.damaged(format!(r#"{{"m{x}":[[{id},{val}]],"z":{row}}}"#)),
        };
        macro_rules! table {
            ($v:expr) => {
                $v.map(|t| {
                    t.names()
                        .map(|n| (n.to_owned(), t.get(n).unwrap().clone()))
                        .collect::<Vec<_>>()
                })
            };
        }
        compare!(
            style_table,
            &s,
            table!(stock::decorations::StyleTable::decode(&s)),
            table!(decorations::StyleTable::decode(&s))
        );
        let mut code = exact_plan::asm::Asm::new();
        code.str(builder.str(&s));
        let binding = exact_plan::BindingsRow {
            kind: exact_plan::BindingKind::Prop,
            id: PropId::DecorationStyles as u16,
            expr: builder.code(code),
            written: true,
        };
        builder.node(0, None, None, 0, &[binding], &[], None);
        let path = match i % 5 {
            0 => format!("evenodd:M{x} 2"),
            1 => format!("evenodd:{space}"),
            2 => format!("unknown:{word}"),
            3 => String::new(),
            _ => format!("M{x} 0"),
        };
        builder.icon("x", "star", "0 0 1 1", &path, "image");
        let typed = builder.plan();
        compare!(
            uses,
            &s,
            stock::uses::uses(typed).to_string(),
            uses::uses(typed).to_string()
        );
        compare!(
            uses_units,
            &s,
            stock::uses::uses_units(typed).to_string(),
            uses::uses_units(typed).to_string()
        );
        let icon = &typed.icons[0];
        compare!(
            icon_of,
            &path,
            stock::bridge::icon_of(typed, icon).map(|v| (v.path, v.even_odd)),
            bridge::icon_of(typed, icon).map(|v| (v.path, v.even_odd))
        );
        // A type token's shape: optional style and weight, a size word and
        // the Debug spelling of the family.
        let weight = r.pick(&["", "italic ", "400 ", "65535 ", "65536 ", "+400 ", "italic 700 ", "700 italic "]);
        let size = r.pick(&["12px", "1.5rem", "2em", "-exact-body", "-EXACT-x/2", "-apple-system-body", "12px/1.5", "px", "12pt"]);
        let family = format!("{word}{space}{}", r.pick(&["A", "\"B\"", "C\\D", "\u{7f}\u{a0}", "\u{ad}x", ""]));
        let token = format!("{weight}{size} {family}");
        let mut builder = PlanBuilder::new(SCHEMA_DIGEST, 1);
        builder.theme_token("t", "", &token, 5, &[]);
        builder.node(0, None, None, 0, &[], &[], None);
        let themed = builder.plan();
        compare!(
            shape,
            &token,
            stock::design::shape(themed),
            design::shape(themed)
        );
        let col = format!("#{:06x}", r.next() % 0x1000000);
        let rgb = format!("rgb({}, {}, {})", x % 257, x / 257 % 256, x / 65536);
        let c = r.pick(&[
            &col[..],
            &rgb,
            "red",
            "bad",
            "Canvas",
            "transparent",
            "-apple-system-red",
            "-exact-label",
            "-exact-platform-color(other)",
            "-exact-platform-color(ios labelColor, red)",
            "color(display-p3 1 0 0)",
            "color(--rec709 0.1 0.2 0.3)",
            "color(--missing 0 0 1)",
            "var(--exact-separator)",
            "var(--exact-accent, Canvas)",
            "var(--exact-accent, -exact-label)",
            "var(--exact-accent, var(--exact-linktext))",
            "var(--exact-accent, AccentColor)",
        ]);
        let color = match i % 4 {
            0 => format!("light-dark({c},{space}{col})"),
            1 => format!("{space}{c}{space}"),
            2 => format!("{rgb}{space}"),
            _ => format!("{col}{word}"),
        };
        compare!(
            face_color,
            &color,
            stock::decorations::face_color(&color),
            decorations::face_color(&color)
        );
        compare!(
            role_colour,
            &color,
            stock::bridge::role_colour(&color),
            bridge::role_colour(&color)
        );
        // Every other case names a token of a themed plan, padded.
        let table = &themed_plans[r.next() % themed_plans.len()];
        let token = format!("{space}{}{}", r.pick(&names), r.pick(&["", " ", "\u{3000}"]));
        let (paint_plan, face) = if i % 2 == 0 { (p, color.clone()) } else { (table, token.clone()) };
        {
            // face_color under a bound theme of the same tokens.
            let row = &values[r.next() % values.len()];
            let _scope = exact_kernel_style::style::theme::declarations(
                names.iter().zip(row).map(|(n, v)| (*n, *v, false)),
            );
            compare!(
                themed_face_color,
                &token,
                stock::decorations::face_color(&token),
                decorations::face_color(&token)
            );
        }
        let json = r.damaged(format!(
            r#"[{{"color":"{face}","backgroundColor":"{c}","x":{x},"value":{nested}}}]"#
        ));
        macro_rules! paint {
            ($f:path) => {{
                let mut bad = vec![];
                let value = $f(
                    paint_plan,
                    PropId::AtomFaces,
                    PropValue::Str(json.as_str().into()),
                    &mut bad,
                );
                (value, bad)
            }};
        }
        compare!(
            atom_face_paint,
            &json,
            paint!(stock::bridge::atom_face_paint),
            paint!(bridge::atom_face_paint)
        );
        let family = if i % 4096 == 0 {
            "a,".repeat(62 + r.next() % 4) + "b"
        } else {
            format!("{space}Font{x},'{word}',{space}sans-serif")
        };
        macro_rules! members {
            ($v:expr) => {
                $v.into_iter()
                    .map(|m| (m.name, m.quoted))
                    .collect::<Vec<_>>()
            };
        }
        compare!(
            members,
            &family,
            members!(stock::bridge::runtime_family_members(&family)),
            members!(bridge::runtime_family_members(&family))
        );
        compare!(
            plan_stack,
            &family,
            stock::bridge::plan_stack(p, &family),
            bridge::plan_stack(p, &family)
        );
        compare!(
            names_font_token,
            &family,
            stock::bridge::names_font_token(p, &family),
            bridge::names_font_token(p, &family)
        );
        let mode = r.pick(&["light", "dark", "", word]);
        let dir = r.pick(&["left", "right", word]);
        let pins = format!("mode={mode}{space} dir={dir}");
        let base = (x % 6) as u32;
        compare!(
            pinned,
            (&pins, base),
            stock::bridge::pinned(p, &pins, base),
            bridge::pinned(p, &pins, base)
        );
        let pairs = [("mode", mode), ("dir", dir)];
        compare!(
            window_with,
            (&pairs, base),
            stock::bridge::window_with(p, base, &pairs),
            bridge::window_with(p, base, &pairs)
        );
        let path = format!("symbol:{}", r.pick(&["sf/star", "x", "", word]));
        compare!(
            icon_source,
            &path,
            stock::bridge::icon_source(p, PropId::ImageSource, path.as_str().into()),
            bridge::icon_source(p, PropId::ImageSource, path.as_str().into())
        );
        let style = r.pick(&[
            "initial",
            "unset",
            "none",
            "normal",
            "auto",
            "inherit",
            "42%",
            "revert-layer",
            word,
        ]);
        let value = V::str(style);
        compare!(
            unsets,
            (id, style),
            stock::bridge::unsets(id, &value),
            bridge::unsets(id, &value)
        );
        macro_rules! set {
            ($f:path) => {{
                let mut patch = StyleProps::default();
                let ok = $f(&mut patch, id, &value, 4).map_err(|e| format!("{e:?}"));
                (ok, patch)
            }};
        }
        compare!(
            set_style,
            (id, style),
            set!(stock::bridge::set_style),
            set!(bridge::set_style)
        );
        let v = V::str(if id == StyleId::Mode as u16 {
            &pins
        } else {
            style
        });
        macro_rules! plan_set {
            ($f:path) => {{
                let mut patch = StyleProps::default();
                let result = $f(&mut patch, id, &v, p).map_err(|e| format!("{e:?}"));
                (result, patch)
            }};
        }
        compare!(
            set_plan_style,
            (id, &v),
            plan_set!(stock::bridge::set_plan_style),
            plan_set!(bridge::set_plan_style)
        );
        let row = V::record(vec![
            V::str(word),
            V::Number(x as f64),
            V::Number(base.into()),
        ]);
        let record = V::record(vec![V::str(&name), V::list(vec![row])]);
        compare!(
            from_value,
            &record,
            stock::decorations::from_value(&record),
            decorations::from_value(&record)
        );
        let m = if i % 3 == 0 { x % 10 } else { 8 };
        let faces = V::list(vec![V::record(
            (0..m)
                .map(|k| V::str(if k == 1 { &name } else { word }))
                .collect(),
        )]);
        compare!(
            atom_faces,
            &faces,
            stock::decorations::atom_faces(&faces),
            decorations::atom_faces(&faces)
        );
        let prop = (i % 256) as u16;
        let v = match i % 5 {
            0 => V::Number(x as f64),
            1 => V::Bool(true),
            2 => faces,
            3 => record,
            _ => V::str(&name),
        };
        compare!(
            prop_value,
            (prop, &v),
            stock::bridge::prop_value(prop, &v).map_err(|e| format!("{e:?}")),
            bridge::prop_value(prop, &v).map_err(|e| format!("{e:?}"))
        );
        // Rust's public text APIs take &str. Exercise all byte values,
        // including isolated lead/continuation bytes, before that boundary.
        let mut bytes = format!(r#"{{"value":"{x},"#).into_bytes();
        bytes.push(i as u8);
        bytes.extend_from_slice(br#"","spans":[]}"#);
        let mut j = [0; 512];
        let mut d = [0; 64];
        let mut dst = [0; 64];
        let raw = crate::k::kh_decode(&bytes, &mut j, &mut d, &mut dst).unwrap();
        compare!(
            decode_bytes,
            &bytes,
            serde_json::from_slice::<serde_json::Value>(&bytes).is_ok(),
            raw >> 32 == 0
        );
        let css = r.pick(&[
            "opacity",
            "margin-left",
            "opacity",
            "left",
            "width",
            "unknown",
        ]);
        let pos = r.pick(&["from", "to", "25%", "101%", "-1%"]);
        context.clear();
        use std::fmt::Write;
        write!(
            context,
            "{pos} {{ {css}: 0.{x}; }} {space} to {{ opacity:1 }}"
        )
        .unwrap();
        compare!(
            frames,
            &context,
            exact_motion::Keyframes::parse(&context).ok(),
            frames::parse(&context)
        );
    }
    for (name, n) in counts {
        println!("{name} {n}");
    }
}
