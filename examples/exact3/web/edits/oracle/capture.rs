// Additional test module in a scratch copy. All production bodies stay verbatim.
use super::*;
use serde_json::json;

#[test]
fn web_edits_capture() {
    let plan = contract::compile("component App\n  view\n    text \"A\" opacity=1\n").unwrap();
    let wp = WebPlan::new(&plan);
    let binding = plan.bindings.iter().next().unwrap();
    let mut rows = Vec::new();
    for &(_, key, prop) in contract_lower::dataset::PAINT_PARTS {
        let name = format!("data-{key}");
        let values: &[&str] = match prop {
            "transition" => &[
                "box-shadow 1s ease",
                "opacity 1s",
                "",
                "<",
                "box-shadow 1s, opacity 1s",
                "box-shadow 1s steps(2)",
                "box-shadow 1s linear(0, 1)",
                "box-shadow 1s -exact-spring(1, 1, 1)",
                "box-shadow 1s\u{85}",
            ],
            "box-shadow" => &[
                "0 2px 3px #333",
                "none",
                "bad",
                "0 1px red\n",
                "0 1px red\u{7f}",
                "0 1px red\u{9f}",
                "0 1px red\u{a0}",
                "0 0 CanvasText",
                "0 0 no-such-color",
                "inset 0 0 blue, 0 0 red",
                "0 0 -1px red",
            ],
            "background-color" => &["#12abEF", "#FF0022ff", "#eeee", "#12345z", "a123456"],
            "backdrop-filter" => &[
                "blur(0px)",
                "blur(.25px)",
                "blur(64px)",
                "blur(65px)",
                "blur(1.px)",
                "blur(0.px)",
                "blur(.px)",
                "blur(1a.px)",
                "blur(1.px]",
                "blur(64.01px)",
                "blur(.px)",
                "blur(2%)",
                "blur(axpx)",
            ],
            _ => &[
                "0", "001px", "65535", "65536", "px", "1.2", "-1", "", "9", "1pX", "0px", "00000px",
            ],
        };
        for value in values {
            wp.facts.part_rules.borrow_mut().clear();
            let result = crate::projection::props::part_rule(&wp, &name, value);
            let rules = wp.facts.part_rules.borrow();
            // The only contextual loan in these vectors is the role name.
            let parsed = value.ends_with(" CanvasText")
                && exact_kernel_style::ColorValue::parse_light_dark("CanvasText").is_some();
            rows.push(json!(["rule", name, value, parsed, result.err(), &*rules]));
        }
    }
    for (prop, text) in [
        ("scrollbar-color", "auto"),
        ("scrollbar-color", "  auto  "),
        ("scrollbar-color", "red blue"),
        ("scrollbar-color", "  red  blue  "),
        ("scrollbar-color", "red  "),
        ("scrollbar-color", "red\tblue"),
        ("scrollbar-color", "rgb(1, 2, 3) #111"),
        ("scrollbar-color", "red"),
        ("scrollbar-color", "red blue green"),
        ("color", "#abcdef"),
        ("background-color", "light-dark(red,blue)"),
    ] {
        let mut census = Census::default();
        let result =
            crate::projection::props::surface_paint(&wp, &mut census, 0, binding, prop, text);
        let mut leaves = Vec::new();
        let color = BindingsRow {
            kind: BindingKind::Style,
            id: StyleId::TextColor as u16,
            ..binding
        };
        for part in contract_lower::part_colors::components(prop, text).unwrap_or_default() {
            let (decl, _) = crate::mode::leaf(
                &wp,
                &color,
                &Value::str(part),
                &crate::mode::control_tuples(&wp, exact_plan::NodesId(0)),
                &mut Census::default(),
            )
            .unwrap();
            leaves.push(json!([part, decl.text, decl.paired]));
        }
        rows.push(json!([
            "surface",
            prop,
            text,
            leaves,
            result.err(),
            census.control_paint.get(&0),
            census.paired_paint
        ]));
    }
    for text in [
        "",
        "#",
        "red",
        "transparent",
        "#abc",
        "#eefff0",
        "rgb(1,2,3)",
        "hsl(50 20% 50%)",
        "redblue",
        "light-dark(red,#333)",
        "light-dark(rgb(1,2,3),blue)",
        "light-dark(red,unknown)",
        "light-dark(red)",
        "light-dark(,)",
        "currentColor",
        "lab(50 20 30)",
        "  light-dark(red,blue)  ",
    ] {
        rows.push(json!(["literal", text, literal_color(text)]));
    }
    let mut ids = Vec::new();
    for id in 0..=256 {
        let row = BindingsRow {
            kind: BindingKind::Style,
            id,
            written: true,
            ..binding
        };
        if eligible(&row) {
            ids.push(id);
        }
    }
    rows.push(json!(["eligible", ids]));
    for change in 0..=12 {
        let mut site = json!({"file":"app.contract","site":{"source":{"start":4,"end":12}},
        "origins":{"omitted":{"text_color":{"record":{
            "applying":{"file":"app.contract","start":4,"end":12},
            "declaration":{"file":"app.forma"},"alias":{"file":"app.forma"},
            "dial":"accent","token":"t"
        }}}}});
        let record = &mut site["origins"]["omitted"]["text_color"]["record"];
        match change {
            1 => record["applying"]["start"] = 3.into(),
            2 => record["applying"]["end"] = 13.into(),
            3 => record["applying"]["file"] = "another".into(),
            4 => record["declaration"]["file"] = "other".into(),
            5 => record["alias"]["file"] = "other".into(),
            6 => record["token"] = Json::Null,
            7 => record["dial"] = Json::Null,
            8 => record["applying"]["start"] = Json::Null,
            9 => site["file"] = "else".into(),
            10 => site["selections"] = Json::Null,
            11 => site["site"]["source"]["end"] = Json::Null,
            12 => site["origins"] = Json::Null,
            _ => {}
        }
        rows.push(json!(["direct", site, direct_omitted_color(&site)]));
    }
    plans(&mut rows);
    let path = std::env::var("WEB_CAPTURE").unwrap();
    std::fs::write(path, serde_json::to_string(&rows).unwrap()).unwrap();
}

fn ix(v: usize) -> u32 {
    v.try_into().unwrap()
}
fn mode_query(read: bool, kind: exact_plan::BindingKind) -> bool {
    read && kind == exact_plan::BindingKind::Style
}
fn shadow_colors(s: &str) -> bool {
    exact_kernel_style::style::BoxShadows::check(s).is_ok()
}
include!("paint_loan.rs");

fn plans(rows: &mut Vec<Json>) {
    let compile = |attr: &str| {
        contract::compile(&format!("component App\n  view\n    column\n      text \"First\" {attr}\n      text \"Other\" opacity=0.6\n")).unwrap()
    };
    let mut observe = |old: &Plan, new: &Plan, token: bool| {
        let p = Loan::new(old, token);
        let q = Loan::new(new, false);
        let answer =
            changed_paint(old, new, token, Seed::None).map(|m| m.into_keys().collect::<Vec<_>>());
        rows.push(json!([
            "plan", p.words, p.bytes, q.words, q.bytes, token, answer
        ]));
    };
    for (a, b) in [
        ("opacity=0", "opacity=-0"),
        ("opacity=0.25", "opacity=0.5"),
        ("opacity=1", "opacity=1"),
        ("color=\"red\"", "color=\"blue\""),
        ("box-shadow=\"none\"", "box-shadow=\"0 1px 2px red\""),
        ("opacity=1", "color=\"blue\""),
        ("", "opacity=1"),
        ("gap=12", "gap=16"),
    ] {
        let (a, b) = (compile(a), compile(b));
        observe(&a, &b, false);
        observe(&a, &b, true);
    }
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("app.contract");
    for attr in ["color=\"test.ink\"", "box-shadow=\"0 1px 2px test.ink\""] {
        std::fs::write(
            &file,
            format!("component App\n  view\n    text \"Ink\" {attr}\n"),
        )
        .unwrap();
        let make = |color: &str| {
            std::fs::write(
                dir.path().join("app.forma"),
                format!("forma edit\n\ntheme\n  test.ink = {color}  scheme=fixed\n"),
            )
            .unwrap();
            contract::compile_path_mapped_with_omissions(&file, true)
                .unwrap()
                .0
        };
        observe(&make("#225588"), &make("#a33528"), true);
    }
}
