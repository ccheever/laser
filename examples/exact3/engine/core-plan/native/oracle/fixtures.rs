use exact_core_plan::{native_tables as t, presentation as p};
use exact_plan::Plan;

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn collect(plan: Plan) {
    let mut bindings = Vec::new();
    for b in plan.bindings.iter() {
        let packed = ((b.kind as u32) << 16) | u32::from(b.id);
        bindings.extend(packed.to_le_bytes());
    }
    let events = plan
        .handlers
        .iter()
        .map(|h| h.event as u8)
        .collect::<Vec<_>>();
    let group = exact_core_plan::uses_selection_group(&plan);
    let mut selected = Vec::new();
    for (i, row) in &p::resolve(&plan) {
        selected.extend(i.to_le_bytes());
        selected.push(row.selection.map_or(2, u8::from));
    }
    let mut nodes = Vec::new();
    for node in plan.nodes.iter() {
        let mut state = 2;
        for id in node.bindings.iter() {
            let b = plan.binding(id);
            if b.id == 174 && b.kind == exact_plan::BindingKind::Style {
                state = match exact_core_plan::literal_value(&plan, &b)
                    .as_ref()
                    .and_then(|v| v.as_str())
                {
                    Some("text") if node.node_type == 0 => 1,
                    Some("none") => 0,
                    _ => 2,
                };
            }
        }
        nodes.push(state);
    }
    println!(
        "fixture\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        hex(&bindings),
        hex(&events),
        group,
        t::selection_for_native(&plan, false),
        t::selection(&plan),
        hex(&nodes),
        hex(&selected)
    );
}
fn main() {
    sheet_cases();
    for attr in [
        "",
        r#"autocorrect="off""#,
        "spellcheck=false",
        r#"spellcheck="true""#,
    ] {
        collect(contract::compile(&format!("component App:\n  state draft = \"\"\n  view:\n    input bind=draft aria-label=\"Draft\" {attr}\n")).unwrap());
    }
    let dialog = |node: &str, attrs: &str| {
        contract::compile(&format!(
            "component App\n  view\n    column\n      {node} {attrs}\n        text \"Contents\"\n"
        ))
        .unwrap()
    };
    let sheet = r#"dialog id="sheet""#;
    for attrs in [
        r#"closedby="none""#,
        "",
        r#"navigationGrabber="visible""#,
        r#"navigationDetent="large""#,
    ] {
        collect(dialog(sheet, attrs));
    }
    let attrs = r#"navigationDetent="medium large" navigationGrabber="hidden""#;
    for node in ["column", r#"column navigationKey="route""#, sheet] {
        collect(dialog(node, attrs));
    }
    for height in [
        "",
        "medium large",
        "  medium   large  ",
        "fit-content",
        "fit-content large",
        "20% medium 100%",
        "128.5 300 large",
    ] {
        collect(dialog(
            sheet,
            &format!(r#"navigationDetent="{height}" navigationGrabber="auto""#),
        ));
    }
    for body in [
        "    column user-select=\"text\":\n      text \"One\"\n      text \"Two\"",
        "    column user-select=\"text\":\n      text \"Skip\" user-select=\"none\"\n      text \"Keep\"",
        "    text \"Hello\" user-select=\"none\"",
        "    text \"Hello\" user-select=\"text\"",
    ] {
        collect(contract::compile(&format!("component App:\n  view:\n{body}\n")).unwrap());
    }
}

fn sheet_cases() {
    use exact_core_plan::AdmissionHost::*;
    let source = |node: &str, detent: &str, grabber: &str| {
        contract::compile(&format!(
        "component App\n  view\n    column\n      {node} navigationDetent=\"{detent}\" navigationGrabber=\"{grabber}\"\n        text \"Contents\"\n"
    )).unwrap()
    };
    let sheet = r#"dialog id="sheet""#;
    let check = |p: &Plan, host, dialog: bool, values: &[&str], grabber: &str| {
        let gaps = exact_core_link::DYNAMIC
            .admit_on(host, p, |_, _| {})
            .unwrap()
            .missing;
        for (id, key, values) in [
            (72, "navigationDetent", values),
            (266, "navigationGrabber", &[grabber][..]),
        ] {
            let missing = *gaps.get(&format!("prop.{key}")).unwrap_or(&0);
            let invalid = *gaps.get(&format!("value.prop.{key}")).unwrap_or(&0);
            let data = values.concat();
            println!(
                "sheet\t{id}\t{}\t{dialog}\t{}\t{}\t{}",
                host == UIKit,
                hex(data.as_bytes()),
                values[0].len(),
                missing + 2 * invalid
            );
        }
    };
    for height in [
        "",
        "medium large",
        "  medium   large  ",
        "fit-content",
        "fit-content large",
        "20% medium 100%",
        "128.5 300 large",
    ] {
        check(
            &source(sheet, height, "auto"),
            UIKit,
            true,
            &[height],
            "auto",
        );
    }
    for (node, host) in [
        ("column", UIKit),
        (r#"column navigationKey="route""#, UIKit),
        (sheet, AppKit),
        (sheet, AndroidCanvas),
    ] {
        check(
            &source(node, "medium large", "hidden"),
            host,
            node == sheet,
            &["medium large"],
            "hidden",
        );
    }
    for bad in [
        "medium, large",
        "300px",
        "300pt",
        "large medium",
        "0%",
        "101%",
        "fit-content medium",
        "shown",
    ] {
        let mut p = source(sheet, "medium large", "hidden");
        let (old, heights, grabber) = if bad == "shown" {
            ("hidden", "medium large", bad)
        } else {
            ("medium large", bad, "hidden")
        };
        let index = p.strings.iter().position(|s| s == old).unwrap();
        p.strings.set(index, bad);
        check(&p, UIKit, true, &[heights], grabber);
    }
    let mut branch = contract::compile(
        r#"component App
  state compact = false
  action toggle
    compact = !compact
  view
    column
      button "Toggle" press=toggle
      dialog id="sheet" navigationDetent=(compact ? "240" : "medium large")
        text "Contents"
"#,
    )
    .unwrap();
    let index = branch.strings.iter().position(|s| s == "240").unwrap();
    branch.strings.set(index, "-1");
    let gaps = exact_core_link::DYNAMIC
        .admit_on(UIKit, &branch, |_, _| {})
        .unwrap()
        .missing;
    println!(
        "sheet\t72\ttrue\ttrue\t{}\t2\t{}",
        hex(b"-1medium large"),
        2 * gaps["value.prop.navigationDetent"]
    );
}
