#[path = "canvas2d/game.rs"]
mod game;
#[path = "../src/schema/page.rs"]
mod page;
use exact_game_core::{data, Publication};
use exact_game_web::{devices, schema, Session};

exact_game_web::export_pipeline_warmup!("missing", "first");

mod abi {
    exact_game_web::export!(super::game::Walk);
    exact_game_web::export_devices!(exact_game_session::Bindings::new());
}

fn main() {
    let mut loan = Session::new(1, 0);
    assert!(!loan.allocate(4).is_null());
    assert!(loan.bytes.capacity() < 1024);
    if let Some(text) = std::env::args().nth(1) {
        let mut s = Session::new(1, 0);
        s.bytes = 7u64.to_le_bytes().to_vec();
        assert_eq!(s.make::<game::Walk>(), 0);
        s.bytes = data::encode(&exact_game_core::InputEvent {
            at: exact_game_core::Tick(0),
            player: exact_game_core::Player(0),
            kind: exact_game_core::InputKind::Pressed("right".to_owned()),
        });
        assert_eq!(s.input(), 0);
        assert_eq!(s.advance(2), 0);
        s.bytes = format!("{text}\tright\n").into_bytes();
        assert_eq!(s.reconcile_actions(), 0);
        assert_eq!(s.advance(2), 0);
        assert_eq!(s.holding_actions(), 0);
        println!("held {:?}", s.output);
        return;
    }
    use exact_game_core::{Data, PagedMap};
    for compact in [true, false] {
        let out =
            page::render_page::<game::Walk>(1, PagedMap::<u32, u32>::shape(), compact).unwrap();
        println!("compact {compact} {}", data::fnv1a(out.as_bytes()));
    }
    let nested = Publication::<Option<Option<u8>>>::named("nested");
    println!(
        "payload {}",
        schema::Bridge::new(&[])
            .publication(nested)
            .render::<game::Walk>(1)
            .unwrap_err()
    );
    let text = format!("{}👀@%~", "a".repeat(4095));
    let out = schema::Bridge::new(&[&text])
        .render::<game::Walk>(1)
        .unwrap();
    println!("large {} {}", out.len(), data::fnv1a(out.as_bytes()));
    let mut origin = Session::new(1, 0);
    origin.bytes = 7u64.to_le_bytes().to_vec();
    assert_eq!(origin.make::<game::Walk>(), 0);
    assert_eq!(origin.save(), 0);
    for restart in [0, 1] {
        let mut s = Session::new(1, 0);
        s.stamp(4.0);
        s.bytes = vec![0; 4100];
        let bad = s.adopt_staged::<game::Walk>(restart);
        println!("bad {bad} {}", s.message);
        println!("reset {:?}", s.take_stamp());
        s.bytes = vec![0; 12];
        s.bytes.extend_from_slice(&origin.output);
        let status = s.adopt_staged::<ordering::NestedFirst>(restart);
        println!(
            "restart {status} {:?} {}",
            s.take_stamp(),
            data::fnv1a(&s.output)
        );
    }
    let mut active = Session::new(1, 0);
    active.bytes = 7u64.to_le_bytes().to_vec();
    assert_eq!(active.make::<game::Walk>(), 0);
    assert_eq!(
        devices::install(&mut active, devices::rows(b"right KeyR").unwrap()),
        0
    );
    active.stamp(2.0);
    active.bytes = b"right".to_vec();
    assert_eq!(abi::devices_action(&mut active, 1), 0);
    assert_eq!(active.clock(1), 0);
    active.holding_actions();
    println!("flush {:?}", active.output);
    assert_eq!(active.advance(2), 0);
    active.holding_actions();
    println!("clock {:?}", active.output);
    active.bytes = format!("{}0\tright\r\n", "0".repeat(8200)).into_bytes();
    println!("long {}", active.reconcile_actions());
    let rendered = schema::render::<ordering::NestedFirst>(1).unwrap();
    println!(
        "nested {} {}",
        rendered.len(),
        data::fnv1a(rendered.as_bytes())
    );
    // At, past and across the BOM/length/control precedence boundaries.
    for (prefix, size) in [
        ("", 65506),
        ("", 65507),
        ("\u{feff}", 65507),
        ("\0", 65507),
        ("\0", 65506),
    ] {
        let text = format!("{prefix}{}", "a".repeat(size - prefix.len()));
        let value = Publication::<u8>::named(Box::leak(text.into_boxed_str()));
        let result = schema::Bridge::new(&[])
            .publication(value)
            .render::<game::Walk>(7);
        let reason = result.err().map(|s| {
            s.chars()
                .rev()
                .take(80)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<String>()
        });
        println!("name {size} {reason:?}");
    }
    let mut s = Session::new(1, 0);
    println!("hints before {}", pipeline_hints(&mut s));
    s.bytes = 7u64.to_le_bytes().to_vec();
    assert_eq!(s.make::<game::Walk>(), 0);
    println!("hints after {}", pipeline_hints(&mut s));
    s.bytes = data::encode(&exact_game_core::InputEvent {
        at: exact_game_core::Tick(0),
        player: exact_game_core::Player(0),
        kind: exact_game_core::InputKind::Pressed("right".to_owned()),
    });
    assert_eq!(s.input(), 0);
    assert_eq!(s.clock(0), 0);
    assert_eq!(s.holding_actions(), 0);
    assert_eq!(s.output, b"0\tright\n");
    println!("held {:?}", s.output);
    let snapshot = data::encode(&s.world().unwrap().holding());
    assert_eq!(exact_game_web::bridge_holding(&mut s), 0);
    assert_eq!(s.output, snapshot);
    let bindings = devices::rows(b"left KeyL").unwrap();
    println!("install {}", devices::install(&mut s, bindings));
    s.bytes = b"left KeyL\nright KeyR".to_vec();
    println!("rebind {}", devices::rebind(&mut s));
    for button in [4, 5] {
        let sample = devices::Physical {
            keys: vec!["KeyL".to_owned()],
            actions: vec!["left".to_owned()],
            buttons: vec![button],
            pads: vec![[2, 0x1ffff], [3, 0x20000]],
        };
        s.bytes = data::encode(&sample);
        println!(
            "resume {button} {} {:?}",
            devices::pad_resume(&mut s),
            s.code
        );
    }
    let mut bridge = exact_game_web::Bridge::new(&mut s, true);
    println!(
        "attach {}",
        exact_game_web::bridge_messages(&mut s, &mut bridge)
    );
    println!("read {}", bridge.take(&mut s));
    println!("wants {}", s.wants_frame(0));
    for raw in [0, 1, 2, u32::MAX] {
        let code = abi::devices_focus(&mut s, raw);
        println!(
            "focus {raw} {code} {} {}",
            abi::message_len(&mut s),
            abi::output_len(&mut s)
        );
    }
    for payload in [
        &b"abc"[..],
        b"\x01\0\0\0",
        b"\x01\0\0\0\xff",
        b"\x01\0\0\0\xffx",
        b"\0\0\0\0x",
        b"\0\0\0\0",
        b"\x02\0\0\0\xc2\x80",
    ] {
        s.bytes = payload.to_vec();
        let code = bridge.omit(&mut s);
        println!("omit {payload:?} {code} {:?} {:?}", s.code, s.message);
    }
    for b in [vec![], vec![0; 20]] {
        s.bytes = b;
        let code = s.looks::<()>(0);
        println!("look {code} {}", s.message);
    }
    // The Rust print entry panics only after render has returned a refusal.
    std::panic::set_hook(Box::new(|_| {}));
    let result =
        std::panic::catch_unwind(|| schema::Bridge::new(&["a", "a"]).print::<game::Walk>(7));
    let error = result.unwrap_err();
    println!("print {}", error.downcast_ref::<String>().unwrap());
}

mod ordering {
    use exact_game_core::*;
    #[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
    struct Inner {
        x: u32,
    }
    #[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
    struct Outer {
        inner: Inner,
    }
    components! { resources: [Outer, Inner] }
    pub struct NestedFirst;
    impl exact_game_web::WebGame for NestedFirst {
        fn identity() -> Identity {
            Identity {
                logic: 123,
                content: 0,
            }
        }
        fn producers(_: &mut exact_game_web::Renderer) {}
    }
    impl Game for NestedFirst {
        type Args = ();
        fn registration() -> Registration {
            Registration::new().hz(60).list(list())
        }
        fn setup(_: &mut World, _: &()) {}
        fn tick(_: &mut World, _: &Input, _: &()) {}
    }
}
