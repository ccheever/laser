// Built as a Cargo example of the untouched Rust reference. Only this
// example gets copies of the generated bindings with post-call counters.
#![allow(dead_code)]
use exact_data_seam::{
    exact_canvas::{Causes, Frame},
    DataError, DataSource, DrawRequest, Store,
};
use exact_logic_abi as reference;
use exact_plan::Value;
use std::cell::RefCell;
mod grammar;
mod port;
#[link(name = "logic", kind = "static")]
#[link(name = "state", kind = "static")]
extern "C" {}

type Event = (&'static str, u32);
thread_local! {
    static EVENTS: RefCell<Option<Vec<Event>>> = const { RefCell::new(None) };
}
fn returned(kind: &'static str, mode: u32) {
    EVENTS.with(|events| {
        if let Some(log) = events.borrow_mut().as_mut() {
            log.push((kind, mode));
        }
    });
}

fn measured<T>(name: &str, required: &[Event], f: impl FnOnce() -> T) -> T {
    EVENTS.with(|e| assert!(e.replace(Some(Vec::new())).is_none()));
    let answer = f();
    let seen = EVENTS.with(|e| e.take().unwrap());
    for event in required {
        assert!(
            seen.contains(event),
            "{name} bypassed K {event:?}, observed {seen:?}"
        );
    }
    println!("reached {name}");
    answer
}

struct Echo;
impl DataSource for Echo {
    fn query(&mut self, source: &str, _: &[Value]) -> Result<Value, DataError> {
        Ok(Value::str(source))
    }
}
fn frame() -> Frame {
    Frame {
        time: 12.5,
        mounted: -0.,
        cause: Causes(1),
        width: 20.,
        height: 10.,
        pixel_width: 40,
        pixel_height: 20,
        scale: 2.,
    }
}

fn routes(skip: Option<&str>) {
    // Fault mode returns the *correct* Rust answer at one boundary. The
    // missing K event must fail even when the comparison would succeed.
    macro_rules! entry {
        ($name:ident, $kind:literal, $mode:literal, $rust:expr, $k:expr) => {{
            let name = stringify!($name);
            let want = $rust;
            let got = measured(name, &[($kind, $mode)], || {
                if skip == Some(name) {
                    $rust
                } else {
                    $k
                }
            });
            assert_eq!(format!("{want:?}"), format!("{got:?}"), "{name}");
            want
        }};
    }
    let metadata = entry!(
        metadata_request,
        "simple",
        0,
        reference::metadata_request(),
        port::metadata_request()
    );
    entry!(
        bind_request,
        "simple",
        1,
        reference::bind_request(b"plan"),
        port::bind_request(b"plan")
    )
    .unwrap();
    let activate = entry!(
        activate_request,
        "simple",
        2,
        reference::activate_request(),
        port::activate_request()
    );
    let store = Store::default();
    let call = entry!(
        call_request,
        "encode",
        0,
        reference::call_request(None, &store, "src", &[], None),
        port::call_request(None, &store, "src", &[], None)
    )
    .unwrap();
    let overlay = entry!(
        overlay_request,
        "encode",
        9,
        reference::overlay_request("src", &[], &Value::Unit, &[]),
        port::overlay_request("src", &[], &Value::Unit, &[])
    )
    .unwrap();
    let req = DrawRequest {
        canvas: 7,
        generation: 1,
        seq: 2,
        surface: "test",
        args: &[],
        names: &[],
        frame: frame(),
        current_color: None,
        rtl: false,
        p3: false,
    };
    let draw = entry!(
        draw_request,
        "encode",
        1,
        reference::draw::draw_request(&req),
        port::draw::draw_request(&req)
    )
    .unwrap();
    let mut r = reference::Session::new(Echo);
    let mut k = measured("Session::new", &[("create", 0)], || {
        port::Session::new(Echo)
    });
    for (mode, input) in [(2, metadata), (3, activate), (4, call), (5, overlay)] {
        r.dispatch(&input).unwrap();
        measured(
            "Session::dispatch",
            &[("decode", 0), ("encode", mode), ("publish", 0)],
            || k.dispatch(&input),
        )
        .unwrap();
        let data = r.output();
        assert_eq!(
            data,
            measured("Session::output", &[("copy", 0)], || k.output())
        );
        match mode {
            2 => {
                entry!(
                    metadata_reply,
                    "decode",
                    2,
                    reference::metadata_reply(data),
                    port::metadata_reply(data)
                )
                .unwrap();
            }
            3 => {
                entry!(
                    unit_reply,
                    "decode",
                    3,
                    reference::unit_reply(data),
                    port::unit_reply(data)
                )
                .unwrap();
            }
            4 => {
                entry!(
                    call_reply,
                    "decode",
                    4,
                    reference::call_reply(data, &mut Store::default()),
                    port::call_reply(data, &mut Store::default())
                )
                .unwrap();
            }
            _ => {
                let _ = entry!(
                    overlay_reply,
                    "decode",
                    5,
                    reference::overlay_reply(data),
                    port::overlay_reply(data)
                );
            }
        }
    }
    let mut slots = measured(
        "Recorders::default",
        &[("create", 0)],
        port::draw::Recorders::default,
    );
    r.draw(&mut reference::draw::Recorders::default(), &draw)
        .unwrap();
    let drawing = &[("decode", 1), ("select", 0), ("encode", 6), ("publish", 0)];
    measured("Session::draw", drawing, || k.draw(&mut slots, &draw)).unwrap();
    let data = r.output();
    assert_eq!(data, k.output());
    entry!(
        read_draw_reply,
        "decode",
        6,
        reference::draw::read_draw_reply(data),
        port::draw::read_draw_reply(data)
    )
    .unwrap();
    measured("Session::exported_draw", drawing, || k.exported_draw(&draw)).unwrap();
    assert_eq!(data, k.output());
    assert_eq!(
        measured("export_guard", &[("export", 0)], || port::export_guard(
            0, 0, 0, 0
        )),
        reference::ABI
    );
}

fn main() {
    let mode = std::env::args().nth(1);
    if mode.as_deref() == Some("--grammar") {
        grammar::run()
    } else {
        routes(mode.as_deref())
    }
}
