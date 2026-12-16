// The same compiled plans and manifest feed both implementations.
// Time complete adapter calls including scratch, conversions and output drops.
#[path = "event_commands.rs"]
mod commands;
#[path = "event_destructive.rs"]
mod destructive;
#[path = "event_events.rs"]
mod events;
#[path = "event_focus.rs"]
mod focus;
#[path = "event_press_haptic.rs"]
mod haptic;
#[path = "press_rows.rs"]
mod reference;
#[path = "event_press_rows.rs"]
mod rows;
#[path = "event_shortcuts.rs"]
mod shortcuts;
#[path = "event_tooltip.rs"]
mod tooltip;
use crate::{plan::Plan, projection::Page};
use serde_json::json;
use std::{collections::BTreeMap, hint::black_box, time::Instant};

#[test]
fn publish() {
    let compiled=contract::compile("component App:\n  action tap:\n    focus(\"go\")\n  view:\n    button id=\"go\" aria-keyshortcuts=\"Escape\" press=tap:\n      text \"Go\"\n").unwrap();
    let cue = include_str!("../tests/native_controls.rs")
        .split_once("fn a_press_cue_selects_feedback_only_when_a_control_can_play_it()")
        .unwrap()
        .1
        .split_once("r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let controls = contract::compile(cue).unwrap();
    let route = contract::compile(include_str!(
        "../../apps/web-fixture/routes/navigate/app.contract"
    ))
    .unwrap();
    let routes = Plan::new(&route);
    let paths = routes
        .routes
        .iter()
        .enumerate()
        .map(|(i, r)| (routes.str(r.name).to_owned(), format!("{}.html", i % 2)))
        .collect::<BTreeMap<_, _>>();
    let manifest = json!({"web_shortcuts":{"repeat":["Ctrl+K","-->"],"when_hidden":["<"]},
        "web_tooltips":{"show_shortcuts":true,"dismiss_on_keydown":true,"hover_delay_ms":123,"placement":"below"}});
    let fixture = contract::compile_path(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../apps/web-fixture/events/app.contract"),
    )
    .unwrap();
    let workload = |part: &str, k: bool| {
        let mut page = Page::default();
        let mut result = Default::default();
        let mut markers = vec![];
        let mut rules = Default::default();
        if part == "all" || part == "rows" {
            macro_rules! make {
                ($module:ident) => {{
                    let r = $module::press_rows(black_box(&routes), black_box(&paths), false);
                    (r.manifest, r.sources, r.aliases, r.single)
                }};
            }
            result = if k { make!(rows) } else { make!(reference) };
        }
        if part == "all" || part == "haptic" {
            let plan = Plan::new(black_box(&controls));
            for (site, _) in plan.view_nodes() {
                let id = exact_plan::NodesId(site as u32);
                for tag in ["button", "div", "input"] {
                    markers.push(if k {
                        haptic::marker(&plan, id, tag)
                    } else {
                        crate::press_haptic::marker(&plan, id, tag)
                    });
                }
            }
            if k {
                haptic::publish(&mut page);
                page.html.push_str(&haptic::install("p"));
            } else {
                crate::press_haptic::publish(&mut page);
                page.html.push_str(&crate::press_haptic::install("p"));
            }
        }
        if part == "all" || part == "shortcuts" || part == "tooltip" {
            let p = Plan::new(black_box(&compiled));
            let m = black_box(&manifest);
            if part != "tooltip" {
                if k {
                    shortcuts::publish(&shortcuts::read(m, &p).unwrap().unwrap(), &mut page);
                } else {
                    crate::shortcuts::publish(
                        &crate::shortcuts::read(m, &p).unwrap().unwrap(),
                        &mut page,
                    );
                }
            }
            if part != "shortcuts" {
                if k {
                    tooltip::Policy::from_manifest(m)
                        .unwrap()
                        .publish(&p, &mut page);
                } else {
                    crate::tooltip::Policy::from_manifest(m)
                        .unwrap()
                        .publish(&p, &mut page);
                }
            }
            rules = std::mem::take(&mut *p.facts.part_rules.borrow_mut());
        }
        if part == "commands" || part == "focus" || part == "ink" {
            let p = Plan::new(black_box(&compiled));
            page.has_inline_script = match part {
                "commands" if k => commands::reaches_command(&p, "focus"),
                "commands" => crate::commands::reaches_command(&p, "focus"),
                "focus" if k => focus::validate(&p, None, "go", "focus").is_ok(),
                "focus" => crate::focus::validate(&p, None, "go", "focus").is_ok(),
                _ if k => destructive::uses_ink(&p, 0),
                _ => crate::projection::props::destructive::uses_ink(&p, 0),
            };
        }
        if part == "all" || part == "events" {
            let plan = black_box(&fixture);
            page.html.push_str(&if k {
                events::runtime(plan, true)
            } else {
                crate::events::runtime(plan, true)
            });
        }
        (page.html, page.has_inline_script, result, markers, rules)
    };
    for part in [
        "rows",
        "haptic",
        "shortcuts",
        "tooltip",
        "events",
        "all",
        "commands",
        "focus",
        "ink",
    ] {
        let expected = workload(part, false);
        assert_eq!(expected, workload(part, true));
        let measure = |k| {
            let start = Instant::now();
            for _ in 0..512 {
                black_box(workload(part, k));
            }
            start.elapsed().as_nanos()
        };
        for i in 0..18 {
            let a = measure(i % 2 == 0);
            let b = measure(i % 2 != 0);
            let c = measure(false);
            let (r, k) = if i % 2 == 0 { (b, a) } else { (a, b) };
            if i >= 3 {
                println!("sample {part} {r} {k} {c}");
            }
        }
    }
}
