//! @ref LLP 0049.017.009.000#binding-boundary-after-review
use super::{LASER, Trial};
use std::process::Command;

#[test]
fn region_project_clients_resolve_checked_imports() {
    let t = Trial::new("project-clients");
    for (file, source) in [
        ("worker.lsrk", include_str!("worker.lsrk")),
        ("provider.lsrk", include_str!("provider.lsrk")),
        ("app.lsrk", include_str!("app.lsrk")),
        ("one.lsrm", include_str!("../one.lsrm")),
    ] {
        t.write(file, source);
    }
    let run = |parent: &str, clients: &str, ok: bool| {
        let out = Command::new(LASER)
            .args([
                "query",
                "region",
                "app.lsrk",
                "one.lsrm",
                "--value-input",
                "--caller",
                parent,
                "--project-clients",
                clients,
            ])
            .current_dir(&t.0)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{out:?}");
        if !ok {
            assert!(out.status.code().is_some() && out.stdout.is_empty());
            assert!(String::from_utf8_lossy(&out.stderr).contains("region:"));
        }
        String::from_utf8(out.stdout).unwrap()
    };
    let guard = "worker.checked";
    let clients = "provider.split,app.last";
    let a = run(guard, clients, true);
    assert!(a.contains("K.call (_hooks 1) 9 [7, 8]"));
    assert!(a.contains("openCall (_imports 0) _fuel 3 [.read 0, .edit 1, .scalar 2]"));
    for wrong in [
        "app.last",
        "split,app.last",
        "provider.split",
        "app.last,provider.split",
        "provider.split,provider.split,app.last",
    ] {
        run(guard, wrong, false);
    }
    run("worker.advance", clients, false);
    t.write("provider.lsrk", include_str!("single.lsrk"));
    let b = run(guard, clients, true);
    assert!(b.contains("K.call (_hooks 0) 3 [0, 1]"));
    assert!(!b.contains("_hooks 1"));
    t.write("twin.lsrk", include_str!("single.lsrk"));
    t.write(
        "app.lsrk",
        &include_str!("app.lsrk").replace("provider.", "twin."),
    );
    run(guard, clients, false);
    let c = run(guard, "twin.split,app.last", true);
    assert_ne!(
        c.lines().find(|x| x.starts_with("def sites1 ")),
        b.lines().find(|x| x.starts_with("def sites1 "))
    );
}

// @ref LLP 0049.017.010.001#typed-edit-equations
#[test]
fn typed_edits_keep_record_fields_and_call_order() {
    let t = Trial::new("typed-edits");
    t.write("plate.lsrk", include_str!("typed/plate.lsrk"));
    t.write("show.lsrk", include_str!("typed/show.lsrk"));
    let ask = |app: &str, keys: &[&str], ok: bool| {
        let out = Command::new(LASER)
            .args(["query", "edit", app])
            .args(keys)
            .arg("--proof-input")
            .current_dir(&t.0)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{out:?}");
        if !ok {
            assert_eq!(out.status.code(), Some(1));
            assert!(out.stdout.is_empty());
            assert!(String::from_utf8_lossy(&out.stderr).contains("edit:"));
        }
        String::from_utf8(out.stdout).unwrap()
    };
    let ok = ["plate.stage", "show.first"];
    let q = ask("show.lsrk", &ok, true);
    for text in [
        "import LaserCheck.EditProduct",
        "⟨[115, 116, 97, 116, 117, 115], 8, 12, 1, 1⟩",
        "def site1_0 : Site := ⟨name0, 0, 2, [0, 1]⟩",
        "K.get (field 3 3)",
        "def closed1 : Service := open1 closed0",
    ] {
        assert!(q.contains(text), "{text} missing from {q}");
    }
    for wrong in [
        &ok[1..],
        &ok[..1],
        &["plate.stage", "plate.stage", "show.first"][..],
        &["show.first", "plate.stage"],
        &["plate.stage", "show.missing"],
        &["stage", "show.first"],
    ] {
        ask("show.lsrk", wrong, false);
    }
    t.write(
        "decode.lsrk",
        &include_str!("../../../ibex3/bytecode/decode.lsrk")
            .replace("record Boundary size 16", "pub record Boundary size 16"),
    );
    t.write(
        "observe.lsrk",
        &format!(
            "{}{}",
            include_str!("observe.lsrk"),
            include_str!("retry.lsrk")
        ),
    );
    let q = ask(
        "observe.lsrk",
        &["decode.decode_pcs", "observe.retry"],
        true,
    );
    assert!(q.contains("half table0_7"));
    assert!(q.contains("def site1_1 : Site := ⟨name0, 1, 6, [1, 3]⟩"));
    assert!(q.contains("open1 closed0 closed0 closed0"));
    ask("decode.lsrk", &["decode.count_insts"], false);
    t.write(
        "show.lsrk",
        &include_str!("typed/show.lsrk").replace("return 4294967296", "return as_u64(code.len%2)"),
    );
    // The input still typechecks, but remainder is outside the exported fragment.
    let checked = Command::new(LASER)
        .args(["check", "show.lsrk"])
        .current_dir(&t.0)
        .output()
        .unwrap();
    assert!(checked.status.success(), "{checked:?}");
    ask("show.lsrk", &ok, false);
}
