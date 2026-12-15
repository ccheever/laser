// Additional deterministic public-API traces using the stock clipboard and door.
use exact_module_door::lease::HostCoordinatorRegistry;
use exact_module_door::{
    Binding, CallOrigin, DoorError, ModuleDoor, PermissionState, SessionGrants,
};
use exact_module_schema::Target;
use exact_pkg_clipboard::{native::*, schema, PACKAGE_ID};
use serde_json::{json, Value};
fn door() -> ModuleDoor {
    let mut grants = SessionGrants::default();
    grants.allow_capability("clipboard.read");
    grants.allow_capability("clipboard.write");
    let mut d = ModuleDoor::new(9, 1, Target::Ios, vec![schema()], grants, false).unwrap();
    d.bind_package(
        PACKAGE_ID,
        "default",
        Binding::Real,
        ["core".into()].into(),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    d
}
pub fn run() {
    let root = std::env::temp_dir().join(format!("clip-probe-{}", std::process::id()));
    let mut h = ClipboardNativeHost::new_real(root.clone());
    let mut d = door();
    let mut c = HostCoordinatorRegistry::default();
    let (text, html) = h.run_canonical_scenario(&mut d, &mut c).unwrap();
    println!(
        "{}",
        json!(["scenario", text["text"], html, h.is_destroyed()])
    );
    for replace in [false, true] {
        let mut d = door();
        let mut c = HostCoordinatorRegistry::default();
        let mut h = ClipboardNativeHost::new_real(root.clone());
        let (holder, _) = d
            .admit_call(
                &mut c,
                PACKAGE_ID,
                "writeText",
                &[("text".into(), json!("holder"))].into(),
                9,
                CallOrigin::App,
                false,
                true,
                false,
                None,
                None,
            )
            .unwrap();
        let HostReply::Pending { request_id: a } =
            h.write_text(&mut d, &mut c, 1, true, "queued").unwrap()
        else {
            panic!()
        };
        if replace {
            d.advance_generation()
        }
        let HostReply::Pending { request_id: b } = h
            .write_html(&mut d, &mut c, 1, true, "<b onclick=x>b</b>")
            .unwrap()
        else {
            panic!()
        };
        let pending = h.pending_count();
        let wakes = d
            .deliver_reply(&mut c, holder.request_id, &Ok(Value::Null))
            .unwrap();
        let lease = wakes[0].1;
        let wrong = h.resume(&mut d, &mut c, vec![(b, lease)]);
        assert!(wrong.is_empty());
        let answers = h.resume(&mut d, &mut c, wakes);
        assert_eq!(answers[0].0, a);
        assert_eq!(answers[1].0, b);
        let cancelled = matches!(answers[0].1, Err(DoorError::Cancelled { .. }));
        println!(
            "{}",
            json!([
                "queue",
                a,
                b,
                lease.0,
                pending,
                replace,
                cancelled,
                answers[1].1.as_ref().unwrap(),
                h.pending_count(),
                h.edge().read_text()
            ])
        );
        h.destroy(&mut d, &mut c);
    }
    let mut e = RealClipboardEdge::new(root.clone());
    for text in [
        "first",
        "second",
        "0123456789",
        "ééééx",
        "éééé",
        "previous",
        "ready",
        "cancelled",
        "new",
        "current",
        "session-a",
        "session-b",
    ] {
        let ok = e.write_text(text).is_ok();
        println!(
            "{}",
            json!(["edge", text, ok, e.read_text(), e.last_html()])
        );
    }
    let p = e.write_png_spill(b"one", 100).unwrap();
    let q = e.write_png_spill(b"two", 500).unwrap();
    let suffix = |p: &std::path::Path| {
        p.file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .rsplit_once('-')
            .unwrap()
            .1
            .to_owned()
    };
    println!(
        "{}",
        json!([
            "spill",
            suffix(&p),
            suffix(&q),
            e.sweep_expired_spills(200),
            e.destroy(),
            e.write_png_spill(b"x", 1).unwrap_err()
        ])
    );
    let _ = std::fs::remove_dir_all(&root);
    std::fs::write(&root, b"file").unwrap();
    let mut bad = RealClipboardEdge::new(root.clone());
    let failed = bad.write_png_spill(b"x", 9).unwrap_err();
    std::fs::remove_file(&root).unwrap();
    let retry = bad.write_png_spill(b"x", 9).unwrap();
    println!(
        "{}",
        json!([
            "retry",
            failed.starts_with("spill dir: "),
            suffix(&retry),
            bad.destroy()
        ])
    );
    std::fs::remove_dir_all(&root).unwrap();
}
