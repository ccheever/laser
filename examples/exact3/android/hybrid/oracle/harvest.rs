//! Differential oracle. This example links the stock library in a scratch workspace.
use exact_android::fields::*;

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn traits([cap, kb, key, content]: [u32; 4], flags: u32, word: u32, color: u32) {
    let v = pack_traits(
        cap,
        kb,
        key,
        content,
        flags & 1 != 0,
        flags & 2 != 0,
        flags & 4 != 0,
        flags & 8 != 0,
    );
    let h = unpack_traits(word, color);
    let fields = [
        cap,
        kb,
        key,
        content,
        flags,
        v,
        word,
        color,
        h.capitalization,
        h.keyboard,
        h.returnkey,
        h.content,
        h.correction_off as u32,
        h.spelling_off as u32,
        h.secure as u32,
        h.placeholder_coloured as u32,
        h.placeholder_color,
    ];
    println!("T {}", fields.map(|v| v.to_string()).join(" "));
}

fn main() {
    reconcile_cases();
    hint_cases();
    utf_cases();
    // fields.rs::packed_traits_round_trip_and_preserve_transparent_colour
    let word = pack_traits(3, 7, 5, 38, true, true, true, true);
    traits([3, 7, 5, 38], 15, word, 0);
    let mut seed = 1246;
    for i in 0..32 {
        traits([1 << i; 4], i & 15, 1 << i, u32::MAX);
    }
    for i in [0, 7, 8, 63, 64, u32::MAX] {
        traits([i; 4], i & 15, i, 0);
    }
    for _ in 0..48 {
        traits(
            [(); 4].map(|_| next(&mut seed)),
            next(&mut seed) & 15,
            next(&mut seed),
            next(&mut seed),
        );
    }
}

fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|b| format!("{b:02x}")).collect()
}

fn utf(units: &[u16]) {
    let bytes: Vec<_> = units.iter().flat_map(|u| u.to_le_bytes()).collect();
    let value = decode_utf16_strict(units);
    let result = value
        .as_ref()
        .map(|s| hex(s.as_bytes()))
        .unwrap_or("!".into());
    println!("U {} {result}", hex(&bytes));
}

fn utf_cases() {
    // All samples in the decoder and JNI guard tests.
    for s in [
        "hi\0🚀end",
        "Hello 🚀 world",
        "Math 𝕳 and CJK 𠀀",
        "with\0nul\0bytes",
        "",
    ] {
        utf(&s.encode_utf16().collect::<Vec<_>>());
    }
    for u in [
        0, 1, 0x7f, 0x80, 0x7ff, 0x800, 0xd7ff, 0xd800, 0xdbff, 0xdc00, 0xdfff, 0xe000, 0xfeff,
        0xffff,
    ] {
        utf(&[u]);
        utf(&[0x41, u]);
        utf(&[0x41, u, 0xdc00, 0x42]);
        utf(&[0xd800, u]);
        utf(&[0xdbff, u]);
    }
    let mut seed = 0xa1246;
    for n in 1..=24 {
        let v: Vec<_> = (0..n).map(|_| (next(&mut seed) >> 16) as u16).collect();
        utf(&v);
    }
}

#[path = "../tests/wire/mod.rs"]
mod wire;
use exact_android::{FixedMeasure, Session};
use exact_engine_api::{SafeAreaInsets, Viewport};
use exact_scene::{FieldHints, Producer, Snapshot};
use wire::Mirror;

fn record_hints(snapshot: &Snapshot, node: u32) {
    let rows = snapshot.rows::<FieldHints>();
    let mut words = vec![];
    for (row, _) in rows.values() {
        words.extend([
            row.node,
            row.capitalization,
            row.keyboard,
            row.returnkey,
            row.content,
            row.correction_off,
            row.spelling_off,
            row.secure,
            row.coloured,
            row.light,
            row.dark,
        ]);
    }
    let raw: Vec<_> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    for (dark, drop, dynamic) in [
        (false, true, None),
        (false, false, None),
        (true, false, None),
        (true, false, Some(0)),
        (false, false, Some(0x98123456)),
    ] {
        let mut b = Vec::new();
        encode_field_hints(&mut b, snapshot, node, dark, drop, dynamic);
        let flags = 1 | (dark as u32) << 1 | (drop as u32) << 2 | (dynamic.is_some() as u32) << 3;
        println!(
            "H {node} {flags} {} {} {}",
            dynamic.unwrap_or(0),
            hex(&raw),
            hex(&b)
        );
    }
}

fn press(session: &mut Session, mirror: &mut Mirror, id: &str, now: u64) {
    let node = mirror.by_test_id(id).unwrap();
    assert!(session.press(mirror.revision, node, mirror.nodes[&node].generation, now));
    mirror.apply(&session.take_and_acknowledge_delta().unwrap());
}

fn hint_cases() {
    let viewport = Viewport {
        width: 390.0,
        height: 844.0,
        font: 16.0,
    };
    let inputs = include_str!("../tests/fields_1246.rs");
    let mut plans: Vec<_> = inputs
        .split("let src = r##\"")
        .skip(1)
        .map(|p| {
            let source = p.split_once("\"##;").unwrap().0;
            contract::compile(source).unwrap().encode()
        })
        .collect();
    assert_eq!(plans.len(), 3);
    let shop =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/shop/app.contract");
    plans.push(contract::compile_path(&shop).unwrap().encode());
    // Force hits on both sides of the midpoint, including the last row.
    let mut many = String::from(
        "component App\n  state q = \"\"\n  action editQ(v: string)\n    q = v\n  view\n    column width=\"100%\" height=\"100%\"\n",
    );
    for i in 0..10 {
        many.push_str(&format!(
            "      input type=\"search\" value=q input=editQ placeholder=\"Query{i}\" aria-label=\"Query{i}\" testId=\"query{i}\"\n"
        ));
        if i == 6 || i == 9 {
            plans.push(contract::compile(&many).unwrap().encode());
        }
    }
    for (i, plan) in plans.iter().enumerate() {
        let mut session =
            Session::boot(plan, 1, viewport, SafeAreaInsets::default(), FixedMeasure).unwrap();
        let mut mirror = Mirror::default();
        mirror.apply(&session.take_and_acknowledge_delta().unwrap());
        if i == 3 && mirror.by_test_id("search-input").is_none() {
            press(&mut session, &mut mirror, "tab-search", 10);
        }
        let snap = session.snapshot();
        assert!(!snap.rows::<FieldHints>().is_empty());
        if i == 4 {
            assert_eq!(snap.rows::<FieldHints>().len(), 7);
        }
        if i == 5 {
            assert_eq!(snap.rows::<FieldHints>().len(), 10);
        }
        for &node in snap.rows::<FieldHints>().keys() {
            record_hints(snap, node as u32);
        }
        record_hints(snap, 0);
        record_hints(snap, u32::MAX);
        if i == 0 {
            for now in [10, 20] {
                press(&mut session, &mut mirror, "toggle", now);
                record_hints(session.snapshot(), mirror.by_test_id("pw").unwrap());
            }
        } else if i == 1 {
            let node = mirror.by_test_id("amount").unwrap();
            // Zero is a valid explicit light colour. Vary alpha's low bit too.
            for (light, dark) in [(0x12345678, 0x98765400), (0, 0xabcdef01)] {
                let mut tables = snap.tables();
                let field = &mut tables.sides.fields.get_mut(&u64::from(node)).unwrap().0;
                field.coloured = 1;
                field.light = light;
                field.dark = dark;
                let mut producer = Producer::new(1, 1).unwrap();
                producer.walked(tables).unwrap().unwrap();
                record_hints(producer.snapshot(), node);
            }
        } else if i == 2 {
            let app = exact_android::window::AndroidApp::from_bytes(plan).unwrap();
            let mut second = Session::new_in_app(
                &app,
                2,
                true,
                false,
                "/",
                None,
                viewport,
                SafeAreaInsets::default(),
                FixedMeasure,
                || {},
            )
            .unwrap();
            second.take_and_acknowledge_delta().unwrap();
            for &node in second.snapshot().rows::<FieldHints>().keys() {
                record_hints(second.snapshot(), node as u32);
            }
        }
    }
}

fn state(s: &FieldReconcileState) -> String {
    format!(
        "{} {} {} {} {} {} {}",
        hex(s.live_text.as_bytes()),
        hex(s.last_dispatched_text.as_bytes()),
        hex(s.last_applied_engine_text.as_bytes()),
        s.pending_engine_text
            .as_ref()
            .map(|t| hex(t.as_bytes()))
            .unwrap_or("!".into()),
        s.pending_text_posts,
        s.composing as u8,
        s.engine_edit_queued as u8
    )
}

fn step(s: &mut FieldReconcileState, op: u8, text: &str, queued: bool) {
    let before = state(s);
    let result = match op {
        1 => s.on_user_type(text),
        2 => s.on_engine_text(text),
        3 => s.on_post_complete(queued),
        4 => s.on_composition_ended(),
        _ => unreachable!(),
    };
    println!(
        "R {op} {} {} {} {before} {}",
        queued as u8,
        result as u8,
        hex(text.as_bytes()),
        state(s)
    );
}

fn reconcile_cases() {
    // All three journeys in field_unit_tests and the Japanese IME traces.
    for (a, b) in [("a", "ab"), ("日", "日本")] {
        let mut s = FieldReconcileState::default();
        for (op, t, q) in [
            (1, a, false),
            (1, b, false),
            (2, a, false),
            (3, "", true),
            (2, b, false),
            (3, "", false),
            (2, "", false),
        ] {
            step(&mut s, op, t, q);
        }
    }
    for value in ["", "hello", "draft"] {
        let mut s = FieldReconcileState {
            live_text: value.into(),
            last_dispatched_text: value.into(),
            last_applied_engine_text: value.into(),
            composing: true,
            ..Default::default()
        };
        if value.is_empty() {
            step(&mut s, 2, "a", false);
        }
        step(&mut s, 2, "", false);
        step(&mut s, 4, "", false);
    }
    let mut s = FieldReconcileState {
        composing: true,
        live_text: "nihon".into(),
        ..Default::default()
    };
    step(&mut s, 2, "server-reset", false);
    s.composing = false;
    step(&mut s, 1, "日本", false);
    step(&mut s, 1, "日本", false);
    step(&mut s, 3, "", false);

    // Every combination of independent blockers and an empty/equal/absent hold.
    for mask in 0..8 {
        for held in [None, Some(""), Some("last"), Some("🪴\0")] {
            let initial = FieldReconcileState {
                live_text: "ui".into(),
                last_dispatched_text: "sent".into(),
                last_applied_engine_text: "last".into(),
                pending_engine_text: held.map(str::to_owned),
                pending_text_posts: mask & 1,
                composing: mask & 2 != 0,
                engine_edit_queued: mask & 4 != 0,
            };
            for (op, t, q) in [
                (1, "sent", false),
                (1, "new", false),
                (2, "last", false),
                (2, "x", false),
                (3, "", false),
                (3, "", true),
                (4, "", false),
            ] {
                step(&mut initial.clone(), op, t, q);
            }
        }
    }
    let mut seed = 0x791246;
    let mut s = FieldReconcileState::default();
    for _ in 0..128 {
        let x = next(&mut seed);
        let op = 1 + ((x >> 16) % 4) as u8;
        if x & 7 == 0 {
            s.composing = true;
        }
        let text = if op <= 2 {
            ["", "é", "a\0b", "日", "a", "ab", "🐈"][(x % 7) as usize]
        } else {
            ""
        };
        step(&mut s, op, text, op == 3 && (x & 32) != 0);
    }
}
