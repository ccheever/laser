use exact_core_engine::{ExactApp, NavSnapshot};
use exact_plan::Plan;
use std::sync::{Arc, Mutex};
include!("adapter/fields.rs");

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn codec(bytes: &[u8]) {
    let expected = match NavSnapshot::decode(bytes) {
        Ok(s) => hex(&s.encode().unwrap()),
        Err(message) => message,
    };
    println!("decode\t{}\t{}", hex(bytes), expected);
}

fn snapshot(s: &NavSnapshot) {
    let f = Fields::snapshot(s);
    let bytes = s.encode().unwrap();
    println!("encode\t{:?}\t{}\t{}", f.rows, hex(&f.text), hex(&bytes));
    codec(&bytes);
}

fn digest(p: &Plan) {
    let f = Fields::plan(p);
    println!(
        "digest\t{:?}\t{}\t{}",
        f.rows,
        hex(&f.text),
        NavSnapshot::route_table_digest(p)
    );
}

fn registry(plan: Plan) {
    let app = ExactApp::new(plan);
    let callbacks = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    let mut seed = 1212_u32;
    let mut trace = vec![
        ("add", 99, "exact:entity:note:/folders/1/notes/99"),
        ("add", 10, "-"),
        ("add", 20, "exact:entity:secret:/secret"),
        ("fence", 10, "/login"),
        ("scheme", 20, "255"),
        ("remove", 99, "-"),
        ("add", 0, ""),
        ("add", u64::MAX, ""),
        ("add", 20, "x"),
        ("set", 8, "y"),
        ("set", 10, "x"),
        ("close", 10, "-"),
        ("scheme", 0, "2"),
        ("set", 20, "-"),
        ("set", 8, "xx"),
        ("remove", 10, "-"),
        ("remove", 10, "-"),
        ("fence", 0, ""),
        ("scheme", 0, "2"),
    ];
    for _ in 0..28 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let sid = u64::from(seed % 5);
        let target = ["-", "", "x", "α", "yz"][(seed as usize >> 8) % 5];
        trace.push(match (seed >> 16) % 5 {
            0 => ("remove", sid, "-"),
            1 => ("set", sid, target),
            2 => ("fence", sid, "/a"),
            _ => ("add", sid, target),
        });
    }
    for (op, sid, arg) in trace {
        let target = (arg != "-").then(|| arg.to_owned());
        match op {
            "add" => {
                let calls = callbacks.clone();
                let id = handles.len() + 1;
                let handle =
                    app.register_window(sid, target, move || calls.lock().unwrap().push(id));
                handles.push((sid, handle));
            }
            "set" => app.update_window_target(sid, target),
            "close" => handles.iter().rev().find(|h| h.0 == sid).unwrap().1.close(),
            "remove" => app.unregister_window(sid),
            "scheme" => app.set_app_scheme(sid, arg.parse().unwrap()),
            _ => {
                assert_eq!(app.broadcast_fence(sid, arg.into()), app.auth_epoch());
            }
        }
        let (epoch, url) = app.fence_snapshot();
        let closed = handles
            .iter()
            .enumerate()
            .fold(0u64, |m, (i, h)| m | ((h.1.is_closed() as u64) << i));
        let found = app
            .find_window_by_target(arg)
            .map_or("-".into(), |id| id.to_string());
        println!(
            "registry\t{op}\t{sid}\t{arg}\t{}\t{}\t{epoch}\t{url}\t{found}\t{closed}\t{:?}",
            app.window_count(),
            app.app_scheme(),
            std::mem::take(&mut *callbacks.lock().unwrap())
        );
    }
}

fn main() {
    fixtures();
    use exact_route::{Entry, Router, Tab};
    let mut p = exact_plan::builder::PlanBuilder::new(0, 0);
    digest(p.plan());
    let root = p.route("root", "/", None, true, false);
    let detail = p.route("é", "/a", Some(root), false, true);
    p.route_split_bounds(root, 320, 640, 123, 789);
    p.route_window(detail, 2);
    digest(p.plan());
    registry(p.plan().clone());
    let mut s = NavSnapshot {
        schema_version: 1,
        plan_route_digest: 0x123456789abcdef0,
        auth_epoch: u64::MAX,
        router: Router {
            tab: "💬".into(),
            tabs: vec![],
            next: 1,
        },
    };
    snapshot(&s);
    s.router.tabs.push(Tab {
        name: "💬".into(),
        stack: vec![Entry {
            id: u64::MAX - 1,
            name: "é".into(),
            url: "/a?x=1".into(),
            tab: "".into(),
            fragment: "#".into(),
            params: [
                ("x".into(), "abc".into()),
                ("y".into(), "efg".into()),
                ("z".into(), "hij".into()),
            ]
            .into(),
        }],
    });
    s.router.tabs.push(Tab {
        name: "hidden".into(),
        stack: vec![],
    });
    let bytes = s.encode().unwrap();
    snapshot(&s);
    for n in 0..bytes.len() {
        let error = NavSnapshot::decode(&bytes[..n]).unwrap_err();
        println!("prefix\t{n}\t{error}");
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    codec(&trailing);
    let mut bad = bytes.clone();
    let at = bad.windows(5).position(|w| w == b"x\x03\0\0\0").unwrap();
    bad[at] = b'z';
    codec(&bad);
    bad[at + 12] = b'a';
    bad[at + 24] = b'b';
    codec(&bad);
    for i in [
        0,
        3,
        24,
        25,
        28,
        29,
        40,
        44,
        48,
        52,
        68,
        at,
        at + 5,
        bytes.len() - 1,
    ] {
        let mut data = bytes.clone();
        data[i] = 255;
        codec(&data);
    }
    let mut seed = 34u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut data = bytes.clone();
        data[seed as usize % bytes.len()] ^= (seed >> 24) as u8;
        codec(&data);
    }
}
