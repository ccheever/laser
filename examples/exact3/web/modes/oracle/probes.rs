// A fresh publisher supplies the original private style functions with the
// same data model as the viewport and pin tests. Keep inputs and raw outputs.
use super::*;
use crate::{census::Census, projection::styles, stock_mode as m, stock_window as w};
use exact_kernel_style::StyleId;
use exact_plan::{BindingKind, Value};

fn binding(id: StyleId) -> exact_plan::BindingsRow {
    exact_plan::BindingsRow {
        kind: BindingKind::Style,
        id: id as u16,
        expr: exact_plan::Code { offset: 0, len: 0 },
        written: false,
    }
}

#[test]
fn mode_probe() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("app.contract");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mode-viewport");
    std::fs::copy(dir.join("app.json"), temp.path().join("app.json")).unwrap();
    std::fs::write(&path,"component App:\n  action flip:\n    setMode(\"density\", \"roomy\")\n  view:\n    column color=\"ink\" gap=\"space\":\n      button \"Flip\" press=flip\n").unwrap();
    std::fs::write(temp.path().join("app.forma"),"forma pins\n\naxes\n  density = compact | roomy\n\ntheme\n  space = 4px\n    when density=roomy: 8px\n  ink = #aabbcc\n    when density=roomy: #334455\n").unwrap();
    let (raw, _) = contract::compile_path_mapped(&path).unwrap();
    exact_plan_kernel_helpers::bridge::role_overrides(&raw);
    let plan = Plan::new(&raw);
    let p = &plan;
    assert!(w::enabled(p));
    let word = "density=roomy";
    for js in [
        "\"density\"",
        " \"den\\u0073ity\"\t",
        "notText",
        "\"density\"!",
        "null",
        "\"bad\"",
    ] {
        for v in [
            "\"roomy\"",
            " \"compact\"\n",
            "\"\\ud800\"",
            "\"roomy\"2",
            "\"missing\"",
        ] {
            window_mode::setter(p, js, v);
        }
    }
    window_mode::bare_script(p, 1, word);
    window_mode::bare_script(p, 0, word);
    for d in [false, true] {
        let mut c = Census::default();
        c.development = d;
        c.fragment = Some("guest".into());
        window_mode::runtime(p, "x<-->\u{2028}\u{2029}\n\0\\\"雪", &c, true);
    }
    for mask in 0..16 {
        let ink = m::Ink {
            reads: mask & 1 != 0,
            pin: mask & 2 != 0,
            carries: mask & 4 != 0,
            resets: mask & 8 != 0,
            slots: [0, 1].into(),
        };
        for owner in [false, true] {
            for css in [
                "color:inherit;",
                "color:unset;",
                "color:#aabbccff;",
                "invalid",
                "color:",
                "color",
            ] {
                let b = binding(StyleId::TextColor);
                let v = Value::str("ink");
                let payload = owner.then_some((&b, &v));
                let r = ink.color(p, "--ink", css.into(), payload);
                let mut slots = vec![];
                for t in [0u32, 1] {
                    let value = if owner {
                        let (s, _) = m::read(p, &b, &v, t).unwrap();
                        styles::value(&s, StyleId::TextColor, styles::Printer::Color, p).unwrap()
                    } else {
                        String::new()
                    };
                    slots.extend(t.to_le_bytes());
                    slots.extend((value.len() as u32).to_le_bytes());
                    slots.extend(value.bytes());
                }
                let answer = match r {
                    Ok(s) => x(s),
                    Err(e) => {
                        assert_eq!(e, "expected a colour declaration");
                        "n-4".into()
                    }
                };
                save(
                    "modes_color",
                    &[
                        n(mask as u32),
                        n(owner),
                        x("--ink"),
                        x(css),
                        x(slots),
                        answer,
                    ],
                );
            }
        }
    }
    for tuples in [m::Tuples::new(), [0].into(), [1].into(), [0, 1].into()] {
        let mut c = Census::default();
        let mut fields = m::boundary_ink(p, &tuples, "--ink", "inherit", &mut c);
        let mut rows: Vec<_> = c.mode_css.into_iter().collect();
        rows.sort_by_key(|((key, _), _)| key.starts_with("[data-exact-ink]"));
        for ((key, _), value) in rows {
            fields.push('\0');
            fields.push_str(&key);
            fields.push('\0');
            fields.push_str(&value);
        }
        let data: Vec<_> = tuples.iter().flat_map(|v| v.to_le_bytes()).collect();
        save(
            "modes_boundary",
            &[x(axes(p)), x("--ink"), x("inherit"), x(data), x(fields)],
        );
    }
    for (id, name) in [(StyleId::TextColor, "ink"), (StyleId::RowGap, "space")] {
        let b = binding(id);
        let v = Value::str(name);
        let token = p
            .theme
            .iter()
            .position(|row| p.str(row.name) == name)
            .unwrap();
        let values: Vec<_> = p.theme[token]
            .slices
            .iter()
            .flat_map(|i| p.theme_slices[i.0 as usize].value.0.to_le_bytes())
            .collect();
        for mask in 0..4 {
            let mut c = Census::default();
            if mask & 1 != 0 {
                c.literal_window = Some(1)
            }
            if mask & 2 != 0 {
                c.fragment_mode = Some("--frag".into())
            }
            let mut arms = Vec::new();
            for t in [0u32, 1] {
                let (s, _) = m::read(p, &b, &v, t).unwrap();
                let css = styles::declaration(&s, id, p).unwrap();
                let flags = styles::root_value(&s) as u32
                    | (styles::paired_shadow(&s) as u32) << 1
                    | (styles::paired_value(s.get(id)) as u32) << 2;
                arms.extend(t.to_le_bytes());
                arms.extend(flags.to_le_bytes());
                arms.extend((s.box_shadow.shadows().len() as u32).to_le_bytes());
                arms.extend((css.len() as u32).to_le_bytes());
                arms.extend(css.bytes());
            }
            let (r, _) = m::leaf(p, &b, &v, &[0, 1].into(), &mut c).unwrap();
            let mut result = vec![r.root_height as u8 | (r.paired as u8) << 2];
            result.extend(r.text.bytes());
            for ((key, _), value) in c.mode_css {
                result.push(0);
                result.extend(key.bytes());
                result.push(0);
                result.extend(value.bytes());
            }
            save(
                "modes_leaf",
                &[
                    x(axes(p)),
                    x(styles::css_name(id)),
                    x(c.fragment_mode.as_deref().unwrap_or("")),
                    x(&values),
                    x(arms),
                    n(token as u32),
                    n(c.literal_window.is_some()),
                    n(c.fragment_mode.is_some()),
                    n(w::enabled(p)),
                    x(result),
                ],
            );
        }
    }
}
