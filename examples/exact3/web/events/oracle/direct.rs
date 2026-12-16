// Test-only sibling modules in a copy of the original publisher.
// The reference implementations are the pinned Rust source files.
#[path = "event_commands.rs"]
mod commands;
#[path = "event_destructive.rs"]
mod destructive;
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
extern crate event_bindings;
use crate::{plan::Plan, projection::Page};
use event_bindings::require_calls;
use serde_json::json;
use std::collections::BTreeMap;

fn skipped(entry: &str) -> bool {
    std::env::var("EVENT_BYPASS").as_deref() == Ok(entry)
}

#[test]
fn adapters() {
    let compiled=contract::compile("component App:\n  action tap:\n    focus(\"go\")\n  view:\n    button id=\"go\" aria-keyshortcuts=\"Escape\" press=tap:\n      text \"Go\"\n").unwrap();
    let (p, q) = (Plan::new(&compiled), Plan::new(&compiled));
    compare_events(&compiled);
    for (site, _) in p.view_nodes() {
        assert_eq!(
            crate::projection::props::destructive::uses_ink(&p, site),
            require_calls("destructive.uses_ink", &["web_events_ink_view"], || {
                destructive::uses_ink(&q, site)
            })
        );
    }
    assert_eq!(
        crate::focus::reachable(&p, 0),
        require_calls(
            "focus.reachable",
            &["web_focus_path", "web_focus_reachable"],
            || focus::reachable(&q, 0)
        )
    );
    assert_eq!(
        crate::focus::validate(&p, None, "go", "focus"),
        require_calls(
            "focus.validate",
            &["web_focus_next", "web_focus_step", "web_focus_result"],
            || focus::validate(&q, None, "go", "focus")
        )
    );
    for name in ["focus", "Focus", "showModal"] {
        let expected = crate::commands::reaches_command(&p, name);
        assert_eq!(expected, name == "focus");
        let actual = require_calls(
            "commands.reaches_command",
            &["web_commands_resources", "web_commands_walk"],
            || commands::reaches_command(&q, name),
        );
        assert_eq!(expected, actual, "{name}");
    }
    let manifest = json!({"web_shortcuts":{"repeat":["Ctrl+K","-->"],"when_hidden":["<"]},
        "web_tooltips":{"show_shortcuts":true,"dismiss_on_keydown":true,"hover_delay_ms":123,"placement":"below"}});
    let (mut a, mut b) = (Page::default(), Page::default());
    crate::shortcuts::publish(
        &crate::shortcuts::read(&manifest, &p).unwrap().unwrap(),
        &mut a,
    );
    let read = require_calls(
        "shortcuts.read",
        &["web_events_policy", "web_events_shortcuts_used"],
        || shortcuts::read(&manifest, &q),
    )
    .unwrap();
    assert!(read.is_some(), "shortcuts.read");
    require_calls("shortcuts.publish", &["web_events_chords"], || {
        shortcuts::publish(&read.unwrap(), &mut b)
    });
    assert_eq!(a.html, b.html, "shortcuts.publish");
    let invalid = json!({"web_shortcuts":{"repeat":[0]}});
    assert_eq!(
        crate::shortcuts::read(&invalid, &p).err(),
        require_calls("shortcuts.refusal", &["web_events_policy"], || {
            shortcuts::read(&invalid, &q)
        })
        .err(),
        "shortcuts.refusal"
    );
    crate::tooltip::Policy::from_manifest(&manifest)
        .unwrap()
        .publish(&p, &mut a);
    let policy = require_calls("tooltip.from_manifest", &["web_events_policy"], || {
        tooltip::Policy::from_manifest(&manifest)
    })
    .unwrap();
    require_calls("tooltip.publish", &["web_events_tooltip_part"], || {
        policy.publish(&q, &mut b)
    });
    assert_eq!(a.html, b.html, "tooltip.publish");
    assert_eq!(
        *p.facts.part_rules.borrow(),
        *q.facts.part_rules.borrow(),
        "tooltip.rules"
    );
    assert_eq!(a.has_inline_script, b.has_inline_script);
    let invalid = json!({"web_tooltips":{"viewport_inset":65536}});
    assert_eq!(
        crate::tooltip::Policy::from_manifest(&invalid)
            .err()
            .map(|d| d.message),
        require_calls("tooltip.refusal", &["web_events_policy"], || {
            tooltip::Policy::from_manifest(&invalid)
        })
        .err()
        .map(|d| d.message),
        "tooltip.refusal"
    );
    let (mut a, mut b) = (Page::default(), Page::default());
    let expected = crate::press_haptic::install("p");
    require_calls("press_haptic.install", &["web_events_install"], || {
        assert_eq!(expected, haptic::install("p"), "haptic.install");
    });
    crate::press_haptic::publish(&mut a);
    require_calls("press_haptic.publish", &["web_events_haptic"], || {
        haptic::publish(&mut b)
    });
    assert_eq!(a.html, b.html, "haptic.publish");
    assert_eq!(a.has_inline_script, b.has_inline_script);
    let src = include_str!("../tests/native_controls.rs")
        .split_once("fn a_press_cue_selects_feedback_only_when_a_control_can_play_it()")
        .unwrap()
        .1
        .split_once("r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let plan = contract::compile(src).unwrap();
    let (p, q) = (Plan::new(&plan), Plan::new(&plan));
    require_calls(
        "press_haptic.marker",
        &[
            "web_events_cues",
            "web_events_effect",
            "web_events_attribute",
        ],
        || {
            let mut used = false;
            for (site, _) in p.view_nodes() {
                let id = exact_plan::NodesId(site as u32);
                for tag in ["div", "button", "input"] {
                    let value = crate::press_haptic::marker(&p, id, tag);
                    used |= value.is_some();
                    assert_eq!(value, haptic::marker(&q, id, tag), "haptic.marker");
                    assert_eq!(
                        p.facts.has_press_haptic.get(),
                        q.facts.has_press_haptic.get(),
                        "haptic.cache"
                    );
                    assert_eq!(
                        p.facts.emitted_press_haptic.get(),
                        q.facts.emitted_press_haptic.get(),
                        "haptic.emitted"
                    );
                }
            }
            assert!(used);
        },
    );
    let route = contract::compile(include_str!(
        "../../apps/web-fixture/routes/navigate/app.contract"
    ))
    .unwrap();
    require_calls("press_rows.press_rows", &["web_events_press_map"], || {
        compare(&Plan::new(&route), "alias", "other", false, 0)
    });
}
fn compare(p: &Plan, a: &str, b: &str, redirects: bool, case: usize) {
    let paths = p
        .routes
        .iter()
        .enumerate()
        .map(|(i, r)| {
            (
                p.str(r.name).to_owned(),
                if i % 2 == 0 {
                    a.to_string()
                } else {
                    b.to_string()
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    let expected = reference::press_rows(p, &paths, redirects);
    let actual = rows::press_rows(p, &paths, redirects);
    assert_eq!(
        (
            &expected.manifest,
            &expected.sources,
            expected.aliases,
            expected.single
        ),
        (
            &actual.manifest,
            &actual.sources,
            actual.aliases,
            actual.single
        ),
        "rows.press_rows {case} {paths:?} {:?}",
        p.routes
            .iter()
            .map(|r| (p.str(r.pattern), r.notfound))
            .collect::<Vec<_>>()
    );
}

#[test]
fn routes() {
    let mut route = contract::compile(include_str!(
        "../../apps/web-fixture/routes/navigate/app.contract"
    ))
    .unwrap();
    let spans = [
        "", "x", "a", "/", "//", ":", ":id", ":x:y", "☃", "\n", "\r\n", "<", "-->", "\u{0}", "🦀",
        "\u{2028}", "\u{2029}", "\"", "\\", "?", "%2F",
    ];
    let mut seed = 0x912ab89fu32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    for r in route.routes.iter_mut() {
        r.pattern = exact_plan::StrId(route.strings.len() as u32);
        route.strings.push("");
    }
    let n = 1_000_000;
    for i in 0..n {
        for r in route.routes.iter_mut() {
            let mut path = String::new();
            for _ in 0..next() % 10 {
                path.push_str(spans[next() % spans.len()]);
            }
            if i % 16384 == 0 {
                path.push_str(&"x/".repeat(1024));
            }
            route.strings.set(r.pattern.0 as usize, path);
            r.notfound = next() % 4 == 0;
        }
        let a = spans[next() % spans.len()];
        let b = if next() % 3 == 0 {
            a
        } else {
            spans[next() % spans.len()]
        };
        compare(&Plan::new(&route), a, b, next() % 2 == 0, i);
    }
    println!("routes compared {n}");
}
