// Exercise public failures outside the observed upstream test cases.
use exact_loader::{
    exls::*,
    faults::{Action, Faults, Row},
};

mod cache {
    use exact_engine_api::*;
    use exact_loader::{faults::Faults, Loader};

    mod fixture {
        use super::*;
        include!("helpers/stub.rs");
    }

    pub fn revalidate() {
        let saturated = "max-age=18446744073709551, stale-while-revalidate=1000";
        for (cc, validators, now) in [
            ("max-age=0", vec![], 5),
            ("max-age=0", vec![("ETag", "x")], 5),
            ("max-age=0", vec![("Last-Modified", "a")], 5),
            (
                "max-age=0",
                vec![
                    ("ETag", "x"),
                    ("etag", "y"),
                    ("Last-Modified", "a"),
                    ("last-modified", "b"),
                ],
                5,
            ),
            (
                "max-age=0",
                vec![
                    ("ETag", " "),
                    ("etag", "y"),
                    ("Last-Modified", " "),
                    ("last-modified", "b"),
                ],
                5,
            ),
            (saturated, vec![], u64::MAX - 1),
            (saturated, vec![], u64::MAX),
        ] {
            let mut loader = Loader::new(1024);
            let mut engine = fixture::Stub::default();
            let mut wire = Faults::default();
            engine.ask("GET", false);
            loader.pump(&mut engine, &mut wire, 5);
            let token = wire.take_started().pop().unwrap().capability;
            let mut headers = vec![("Cache-Control".into(), cc.into())];
            headers.extend(validators.into_iter().map(|(k, v)| (k.into(), v.into())));
            let reply = Reply::Response {
                status: 200,
                headers,
                body: vec![1],
            };
            assert_eq!(loader.complete(&token, reply, 5), Verdict::Queued);
            loader.pump(&mut engine, &mut wire, 5);
            engine.ask("GET", false);
            loader.pump(&mut engine, &mut wire, now);
            let sent: Vec<_> = wire.take_started().into_iter().map(|r| r.headers).collect();
            println!("cache {now} {} {sent:?}", engine.delivered.len());
        }
    }
}

fn main() {
    cache::revalidate();
    // Exercise both ways of a route-dependent gate in the encoded plan.
    // It may be resolved after opening but cannot be sent before the URL.
    use exact_plan::{asm::Asm, builder::PlanBuilder, Opcode, Stdlib, TypeKind, Value};
    let mut b = PlanBuilder::new(0, 1);
    let string = b.primitive(TypeKind::String);
    let unit = b.constant(&Value::Unit);
    let router = b.record("Router", &[("tab", string)]);
    let nav = b.slot("nav", router, unit);
    b.set_router(nav);
    let home = b.route("home", "/", None, false, false);
    let fallback = b.route("fallback", "/fallback", None, false, false);
    let mut allow = Asm::new();
    allow.bool(true);
    let predicate = b.code(allow);
    b.route_guard_full(home, predicate, fallback, "nav", &[0], "", None);
    let f = b.source("feed", &[], string);
    b.fetch(
        f,
        "GET",
        "https://a.test/",
        "https://a.test",
        &[],
        &[],
        "",
        "",
        "",
    );
    let row = b.resource("news", "feed", &[], string, None);
    let mut a = Asm::new();
    let (other, end) = (a.label(), a.label());
    a.load_slot(nav)
        .call(Stdlib::Top)
        .field(1)
        .str(b.str("home"))
        .simple(Opcode::Eq)
        .jump_if_false(other)
        .bool(true)
        .jump(end)
        .place(other)
        .bool(false)
        .place(end);
    let gate = b.code(a);
    b.set_resource_gate(row, gate);
    let input = b.finish().unwrap().encode();
    println!("route gate {:?}", encode_for_plan(&input));
    // The two flag methods have distinct wrappers over the same K body.
    // Compare both on all combinations including an unrelated high bit.
    for flags in [0, 1, 2, 3, 0x8000, 0xffff] {
        let manifest = ExlsManifest {
            flags,
            plan_sha256_prefix: [0; 8],
            pre_url_rows: vec![],
        };
        println!(
            "flags {flags} {} {}",
            manifest.has_route_guards(),
            manifest.has_route_dependent()
        );
    }
    for prefix in ["", "x"] {
        let row = Row {
            prefix: prefix.into(),
            method: None,
            after: 0,
            park: false,
            times: Some(0),
            action: Action::Pass,
        };
        println!("{}", Faults::new(vec![row]).err().unwrap());
    }
    let reject = |data: &[u8], check| println!("{}", decode(data, check, false).unwrap_err());
    let mut raw = vec![0; 65537];
    reject(&raw, None);
    reject(&raw[..16], None);
    raw.truncate(17);
    raw[16] = 9;
    raw[6] = 0xfa;
    reject(&raw, Some(b"abc"));
    raw[..4].copy_from_slice(b"EXLS");
    reject(&raw, Some(b"abc"));
    raw[4] = 1;
    reject(&raw, Some(b"abc"));
    raw[6] = 3;
    reject(&raw, Some(b"abc"));
    reject(&raw, None);
    raw[16] = 1;
    for tail in [
        &b""[..],
        b"\x01\0",
        b"\x01\0\xff",
        b"\0\0\0\0",
        b"\0\0\0\0\x11",
        b"\0\0\0\0\0",
        b"\0\0\0\0\0\x01\x80\0\0",
        b"\0\0\0\0\0\x01\0\0\0",
        b"\0\0\0\0\0\0\0\0\0x",
    ] {
        reject(&[raw.as_slice(), tail].concat(), None);
    }
    raw[16] = 0;
    raw.push(0);
    reject(&raw, None);
    let mut row = ExlsRow {
        method: "BAD".into(),
        url: "?".into(),
        headers: vec![(" ".into(), "\r".into()); 17],
        body: vec![0; 32769],
    };
    let refuse = |row: &ExlsRow, n| {
        println!(
            "{}",
            encode(&ExlsManifest {
                flags: 0,
                plan_sha256_prefix: [0; 8],
                pre_url_rows: vec![row.clone(); n]
            })
            .unwrap_err()
        )
    };
    refuse(&row, 9);
    refuse(&row, 1);
    row.method = "GET".into();
    refuse(&row, 1);
    row.url = "https://a".into();
    refuse(&row, 1);
    row.headers.truncate(1);
    refuse(&row, 1);
    row.headers[0].0 = "A\"\\\u{1}\n\u{301}\u{200d}🦀".into();
    refuse(&row, 1);
    row.headers[0].0 = "Host".into();
    refuse(&row, 1);
    row.headers[0].1.clear();
    refuse(&row, 1);
    row.headers.clear();
    row.url.push_str(&"x".repeat(65536));
    refuse(&row, 1);
    row.body.truncate(32768);
    refuse(&row, 1);
    row.url.truncate(9);
    refuse(&row, 2);
}
