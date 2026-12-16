// Nested in build so the crate's private emitters stay private.
use super::{captured_inputs::*, clipboard, sharing, swift_hooks::SwiftHooks};
fn bit(f: u32, i: u32) -> bool {
    f & (1 << i) != 0
}

fn record(out: &mut impl Write, op: u32, f: u32, t: &str, part: u32, s: &str) {
    writeln!(out, "{op}\t{f}\t{part}\t{t:?}\t{s:?}").unwrap();
}

fn links(out: &mut impl Write) {
    let mut cases = vec![
        0, 4095, 3073, 3265, 3521, 3088, 3120, 3090, 3122, 2049, 2193, 1024, 513, 1023, 2048, 2050,
    ];
    for clock in [0, 1024] {
        for images in [0, 50] {
            for mode in [0, 4, 8] {
                cases.push(2049 + clock + images + mode);
            }
        }
    }
    let mut seed = 1177u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(seed >> 20);
    }
    cases.sort();
    cases.dedup();
    for f in cases {
        let a = CapturedInputs {
            clock: bit(f, 10),
            shown: bit(f, 11),
        };
        let (mut h, mut s) = (String::new(), String::new());
        a.emit(
            &mut h,
            &mut s,
            LinkSelection {
                native: bit(f, 0),
                reports: bit(f, 1),
                development: bit(f, 2),
                inspect: bit(f, 3),
                companion: bit(f, 4),
                accessible: bit(f, 5),
                navigation: bit(f, 6),
                core_in_app: bit(f, 7),
                styled: bit(f, 8),
                worker: bit(f, 9),
            },
        );
        vector(out, 3, f, "", &[h, s]);
    }
    for i in 0..3 {
        let a = CapturedInputs {
            clock: false,
            shown: false,
        };
        let (mut h, mut s) = (String::new(), String::new());
        if i == 0 {
            a.emit_worlds(&mut h, &mut s);
        } else {
            a.emit_identifiers(&mut h, &mut s, i == 2);
        }
        vector(
            out,
            if i == 0 { 4 } else { 5 },
            u32::from(i == 2),
            "",
            &[h, s],
        );
    }
}

fn fields(out: &mut impl Write) {
    let mut cases = vec![
        0, 16, 2, 514, 1026, 1538, 1028, 1036, 1100, 1164, 1228, 1540, 1548, 1060, 3108, 3124,
        1025, 1041, 1565, 1554, 116, 260, 258, 36, 52, 1284, 1292, 2047, 4093, 4092, 5, 1024, 8,
        32,
    ];
    for i in 0..12 {
        cases.push(4092 ^ (1 << i));
    }
    cases.sort();
    cases.dedup();
    for f in cases {
        let (mut h, mut s, mut v) = (String::new(), String::new(), vec![]);
        let t = if bit(f, 0) { "account_view_" } else { "" };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            emit_field_entries(
                &mut v,
                &mut h,
                &mut s,
                FieldEntries {
                    origin: bit(f, 0).then_some(t),
                    canvas: bit(f, 1),
                    selected: bit(f, 2).then_some(CapturedInputs {
                        clock: bit(f, 11),
                        shown: true,
                    }),
                    companion: bit(f, 3),
                    submit: bit(f, 4),
                    completion: bit(f, 5),
                    commands: bit(f, 6),
                    autofocus: bit(f, 7),
                    image_queue_probe: bit(f, 8),
                    secure: bit(f, 9),
                    shown: bit(f, 10),
                },
            )
        }));
        if let Err(e) = result {
            let why = e
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| e.downcast_ref::<&str>().copied())
                .unwrap();
            record(out, 90, f, "", 0, why);
        } else {
            record(out, 90, f, "", 0, "");
        }
        vector(out, 6, f, t, &[h, s, paths(v)]);
    }
    for f in 0..128 {
        let mut hooks = SwiftHooks::default();
        hooks.owner.inspector = bit(f, 0);
        hooks.window_host = bit(f, 1);
        hooks.field = bit(f, 3);
        hooks.worker_engine = bit(f, 4);
        hooks.canvas = bit(f, 5);
        hooks.owner.search_detail = bit(f, 6);
        let mut v = vec![];
        hooks.select_header_search(bit(f, 2), &mut v);
        record(out, 9, f, "", hooks.header_search as u32, &paths(v));
        let (mut h, mut s) = (String::new(), String::new());
        emit_installers(
            &mut h,
            &mut s,
            bit(f, 5),
            bit(f, 6),
            [0, 1, 2, 3, 4].map(|i| bit(f, i)),
        );
        vector(out, 12, f, "", &[h, s]);
    }
    for f in 0..8 {
        let mut v = vec![];
        add_editor_sources(&mut v, bit(f, 0), bit(f, 1), bit(f, 2));
        vector(out, 10, f, "", &[paths(v)]);
    }
    let mut s = String::new();
    no_header_search(&mut s);
    vector(out, 11, 0, "", &[s]);
}

fn plans(out: &mut impl Write) {
    let compile = |path: &str| contract::compile_path(&crate::root().join(path)).unwrap();
    let hello = compile("apps/hello/app.contract");
    let guard = compile("apple/tool/tests/navigation_forms/guard_only.contract");
    let dialogs = compile("apple/tool/tests/navigation_forms/dialog_commands.contract");
    let forms = compile("apps/navigation-forms/app.contract");
    for (plan, facts) in [(&hello, 0), (&guard, 2), (&dialogs, 1), (&forms, 3)] {
        for f in 0..8 {
            let d = DialogEntries::for_plan(plan, bit(f, 0), bit(f, 1), bit(f, 2));
            let mut bits = 0;
            if let Some(d) = d {
                bits = 1
                    + 2 * d.commands as u32
                    + 4 * d.guards as u32
                    + 8 * bit(f, 2) as u32
                    + 16 * bit(f, 1) as u32;
                let (mut a, mut h, mut s) = (String::new(), String::new(), String::new());
                d.emit(&mut a, &mut h, &mut s);
                vector(out, 7, bits, "", &[h, s, a]);
            }
            let input = (exact_core_plan::dialog_commands_required(plan) as u32)
                + 2 * (exact_core_plan::back_guards_required(plan) as u32);
            assert_eq!(input & facts, input);
            record(out, 91, f + 8 * input, "", bits, "");
        }
    }
    for (call, hits) in [
        ("openURL(\"app-settings:\")", 2),
        ("openURL(\"https://example.com/\", \"status\")", 4),
        ("share(text=\"Hi\")", 1),
        ("openURL(\"exact3:///\")", 2),
        ("openURL(\"exact3:///\", \"status\")", 4),
        ("openURL(\"https://example.com/\")", 2),
        ("share(text=\"Hi\")\n    openURL(\"exact3:///\")", 3),
        (
            "share(text=\"Hi\")\n    openURL(\"exact3:///\", \"status\")",
            5,
        ),
    ] {
        let p=contract::compile(&format!("component App:\n  action go:\n    {call}\n  view:\n    column:\n      text \"Status\" id=\"status\"\n      button press=go:\n        text \"Open\"\n")).unwrap();
        let mut names = vec![];
        exact_core_plan::any_command(&p, |n, a| {
            names.push((n.to_string(), a));
            false
        });
        assert_eq!(sharing::uses_share(&p), hits & 1 != 0);
        assert_eq!(sharing::uses_open_url(&p), hits & 2 != 0);
        for f in 0..4 {
            let (k, s) = sharing::command_refusal(&p, bit(f, 0), bit(f, 1)).unwrap_or_default();
            record(out, 92, hits, friendly(&names).as_str(), f, k);
            record(out, 93, hits, "", f, s);
        }
    }
    for f in 0..16 {
        let a = CapturedInputs::for_plan(&hello, bit(f, 0), bit(f, 1), bit(f, 2), bit(f, 3));
        record(
            out,
            94,
            f,
            "",
            a.map_or(0, |a| 1 + 2 * a.clock as u32 + 4 * a.shown as u32),
            "",
        );
    }
    for f in 0..8 {
        let mut v = vec![];
        add_event_sources(&mut v, &hello, bit(f, 0), bit(f, 1), bit(f, 2));
        record(out, 8, f, "", 0, &paths(v));
    }
}

fn friendly(names: &[(String, u64)]) -> String {
    names
        .iter()
        .map(|(n, a)| format!("{n}:{a}"))
        .collect::<Vec<_>>()
        .join(",")
}

#[test]
fn capture_reference() {
    let mut bytes = Vec::new();
    share(&mut bytes);
    links(&mut bytes);
    fields(&mut bytes);
    plans(&mut bytes);
    clocks(&mut bytes);
    selection_cases(&mut bytes);
    for prefix in ["", "exact_session_", "exact_clock_shown_", "x_"] {
        let (mut h, mut s, mut v) = (String::new(), String::new(), vec![]);
        clipboard::link(prefix, &mut h, &mut s, &mut v);
        vector(&mut bytes, 14, 0, prefix, &[h, s, paths(v)]);
    }
    std::fs::write(
        PathBuf::from(std::env::var("CAP").unwrap()).join("actual.tsv"),
        bytes,
    )
    .unwrap();
}
