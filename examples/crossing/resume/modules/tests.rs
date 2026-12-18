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
