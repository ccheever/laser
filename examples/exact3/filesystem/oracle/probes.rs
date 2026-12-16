use exact_filesystem::{Directory, identity, lock_exclusive, refuse};
use serde_json::{Value, json};
use std::fs;
use std::io;

const TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef";

fn error<T>(result: io::Result<T>) -> String {
    result.err().expect("expected refusal").to_string()
}

#[test]
fn handles_cancellation_and_retry() {
    let path = std::env::temp_dir().join(format!("fs-api-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let dir = Directory::root(path.to_str().unwrap(), false).unwrap();
    let mut trace: Vec<Value> = Vec::new();
    let note = dir.write("note", b"hello", false, TOKEN).unwrap();
    trace.push(json!(note));
    let after = dir.kind("note").unwrap();
    let file = dir.file("note", libc::O_RDONLY).unwrap();
    assert_eq!(identity(&file).unwrap(), after.identity);
    assert!(after.regular && !after.directory);
    assert_eq!(after.len, 5);
    lock_exclusive(&file).unwrap();
    let other = dir.file("note", libc::O_RDONLY).unwrap();
    trace.push(json!(error(lock_exclusive(&other))));
    drop(file);
    lock_exclusive(&other).unwrap();
    drop(other);
    let cancel = dir.write_checked("note", b"new", false, TOKEN, || {
        let names = dir.names().unwrap();
        assert_eq!(names.len(), 2);
        let temp = names.iter().find(|x| x.starts_with(".tmp-")).unwrap();
        trace.push(json!([dir.read(temp).unwrap(), dir.read("note").unwrap()]));
        Err(refuse("cancel before commit"))
    });
    trace.push(json!(error(cancel)));
    assert_eq!(dir.names().unwrap(), ["note"]);
    trace.push(json!(dir.read_bounded("note", 5).unwrap()));
    trace.push(json!(error(dir.read_bounded("note", 4))));
    trace.push(json!(error(dir.read_bounded("note", 0))));
    let mut count = 0;
    let retry = dir
        .write_checked("note", b"new", false, TOKEN, || {
            count += 1;
            Ok(())
        })
        .unwrap();
    trace.push(json!([count, retry, dir.read("note").unwrap()]));
    dir.link("note", "alias").unwrap();
    assert_eq!(
        dir.kind("alias").unwrap().identity,
        dir.kind("note").unwrap().identity
    );
    let child = dir.child("sub", true).unwrap();
    dir.rename("alias", &child, "moved").unwrap();
    for name in [".DS_Store", "a", "b"] {
        child.write_cached(name, b"data", TOKEN, || Ok(())).unwrap();
    }
    for limit in [0, 1, 3, 4, usize::MAX] {
        trace.push(json!(child.names_bounded(limit).unwrap()));
    }
    let mut visits = Vec::new();
    dir.visit_files("app/", &mut |path, parent, leaf| {
        visits.push(json!([path, leaf, parent.read(leaf)?]));
        Ok(())
    })
    .unwrap();
    trace.push(json!(visits));
    let cancel = dir.visit_files("", &mut |p, _, _| Err(refuse(format!("cancel at {p}"))));
    trace.push(json!(error(cancel)));
    trace.push(json!(error(dir.remove_dir("sub"))));
    for name in child.names().unwrap() {
        child.unlink(&name).unwrap()
    }
    dir.remove_dir("sub").unwrap();
    let parent = dir.parent("nested/value", true).unwrap();
    fs::rename(path.join("nested"), path.join("held")).unwrap();
    std::os::unix::fs::symlink(path.join("sub"), path.join("nested")).unwrap();
    parent.0.write(&parent.1, b"public", false, TOKEN).unwrap();
    trace.push(json!([
        fs::read(path.join("held/value")).unwrap(),
        error(dir.parent("nested/secret", false))
    ]));
    let ancestor = path.join("ancestor");
    fs::create_dir_all(ancestor.join("app")).unwrap();
    fs::write(ancestor.join("app/notes"), "hello").unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&ancestor, fs::Permissions::from_mode(0o111)).unwrap();
    let app = Directory::root(ancestor.join("app").to_str().unwrap(), false);
    fs::set_permissions(&ancestor, fs::Permissions::from_mode(0o755)).unwrap();
    // Search-only ancestors are opened with O_PATH on Linux. Darwin
    // uses O_RDONLY. Compare the host's actual outcome with stock Rust.
    match app {
        Ok(app) => {
            app.0.sync_all().unwrap();
            trace.push(json!(app.names().unwrap()));
        }
        Err(e) => {
            assert!(cfg!(target_os = "macos") && e.kind() == io::ErrorKind::PermissionDenied);
            trace.push(json!([e.raw_os_error(), e.to_string()]));
        }
    }
    fs::write(
        std::env::var("API_RECORD").unwrap(),
        serde_json::to_vec_pretty(&trace).unwrap(),
    )
    .unwrap();
    fs::remove_dir_all(path).unwrap();
}
