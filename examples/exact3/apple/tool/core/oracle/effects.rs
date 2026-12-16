// Extra host boundaries in the disposable crate. No SDK or device required.
use super::*;

#[test]
fn core_effect_boundaries() {
    let mut plain = Selected::of(&BuildAction::LinkOwn(Own::Core));
    let mut seed = Selected::of(&BuildAction::LinkOwn(Own::Seed));
    let p = plain.ios_plan(false, ("rust", "aarch64-apple-ios", "session"), false);
    assert!(p.uses_no_std());
    let tmp = tempfile::tempdir().unwrap();
    let blocked = tmp.path().join("file");
    fs::write(&blocked, b"unchanged").unwrap();
    let static_error = build_target_core_archive(&blocked, &p, "links").unwrap_err();
    let dynamic_error =
        build_target_dynamic_core_archive(&blocked, "aarch64-apple-darwin", Some("15.0"))
            .unwrap_err();
    assert_eq!(static_error.to_string(), dynamic_error.to_string());
    assert_eq!(fs::read(&blocked).unwrap(), b"unchanged");

    let clipboard = contract::compile(
        "component App:\n  action copy:\n    copyText(\"diary entry\")\n  view:\n    button \"Copy\" press=copy\n"
    ).unwrap();
    let grant = serde_json::json!({"grants": ["clipboard.write"]});
    let denied = seed.select_app_providers(&clipboard, &serde_json::Value::Null, true);
    assert!(denied.unwrap_err().contains("clipboard.write"));
    assert!(!seed.clipboard_writer);
    let conflict = seed
        .select_app_providers(&clipboard, &grant, true)
        .unwrap_err();
    assert_eq!(
        conflict,
        "Swift providers require a per-app core or Tier-2 UIKit archive"
    );
    assert!(seed.clipboard_writer);
    assert!(seed.suffix() == "-core-seed");

    let selectable = contract::compile(
        "component App:\n  view:\n    column:\n      text \"Words\" user-select=\"text\"\n",
    )
    .unwrap();
    let (mut h, mut r) = (String::from("previous h"), String::from("previous r"));
    let refused = plain.register(&selectable, false, true, false, false, &mut h, &mut r);
    let Failure::Findings(rows) = refused.unwrap_err() else {
        panic!("missing finding")
    };
    assert_eq!(rows[0].message, "the incremental core does not admit this plan whole: selectable paragraphs require a native Apple text presenter; build it on the current engine");
    assert!(
        plain
            .ios_plan(false, ("rust", "aarch64-apple-ios", "session"), false)
            .images
            && plain.links.is_none()
    );
    assert_eq!(h, "previous h");
    assert_eq!(r, "previous r");
}
