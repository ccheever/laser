// The same filesystem contents and service modules are supplied to both
// resolvers. Keep PathBuf spellings, exact refusal strings and debit totals.
#![allow(dead_code)]
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    sync::Arc,
};
extern crate self as cli_k;
#[path = "abi/exports.rs"]
mod exports;
#[path = "abi/builtins.rs"]
mod builtins;
use builtins::cli_builtin_bytes;
#[path = "abi/overlay_lookup.rs"]
mod overlay_lookup;
use overlay_lookup::cli_overlay_lookup;
#[path = "abi/missing.rs"]
mod missing;
use missing::cli_missing;
#[path = "abi/manifest.rs"]
mod manifest;
#[path = "abi/package.rs"]
mod package;
#[path = "abi/resolve.rs"]
mod resolution;
#[path = "abi/workspace_policy.rs"]
mod wp;
use exports::{cli_namespace, cli_package_target};
use manifest::cli_inspect_manifest;
use package::cli_package;
use resolution::{cli_local_module, cli_registry_path, cli_builtin_read_error, cli_relative, cli_source, cli_specifier};
use wp::cli_lexical;
mod cx;
mod local_fixture;
mod sources;
#[path = "policy_reference.rs"]
mod workspace_policy;
mod root {
    use std::{path::Path, sync::OnceLock};
    pub static SDK: OnceLock<&'static Path> = OnceLock::new();
    pub fn sdk_root() -> &'static Path {
        SDK.get().copied().unwrap_or(Path::new("/sdk"))
    }
}
mod resolver;
mod resolver_ref;
fn policy(root: &Path, mode: usize) -> Option<workspace_policy::ActivePolicy> {
    if mode == 0 {
        return None;
    }
    Some(workspace_policy::ActivePolicy {
        root: root.into(),
        max_file_bytes: if mode == 2 { 8 } else { 16384 },
        max_total_read_bytes: if mode == 3 { 130 } else { 262144 },
        total_read_bytes: 0,
    })
}

macro_rules! query {
    ($module:ident,$tag:expr,$spec:expr,$app:expr,$dir:expr,$mode:expr,$bounded:expr,$overlays:expr) => {{
        use $module as r;
        let app: &Path = $app;
        let mut policy = policy(app, $mode);
        let mut watched = Vec::new();
        let mut unreadable = None;
        let from = match $tag {
            0 | 4 => r::Origin::App,
            1 => r::Origin::Package {
                name: "owner".into(),
                version: "v0".into(),
                root: app.into(),
                manifest: app.join("package.json"),
            },
            2 => r::Origin::Builtin,
            _ => r::Origin::Pinned("@exact/a".into()),
        };
        let res = if $tag == 4 {
            r::resolve_view_in(policy.as_mut(), $spec, app, &mut watched, $bounded)
        } else {
            let inputs = r::ResolveInputs {
                policy: policy.as_mut(),
                contract_overlays: $overlays,
            };
            r::resolve_reading_in(
                inputs,
                $spec,
                $dir,
                &from,
                app,
                &mut watched,
                $bounded,
                &mut unreadable,
            )
        };
        let got = res.map(|resolved| {
            let read = resolved
                .read_in(policy.as_mut(), app)
                .map_err(|e| (e.kind(), e.to_string()));
            (
                resolved.key.into_os_string(),
                format!("{:?}", resolved.origin),
                resolved.builtin,
                read,
            )
        });
        (
            got,
            watched
                .into_iter()
                .map(PathBuf::into_os_string)
                .collect::<Vec<_>>(),
            unreadable.map(|u| match u {
                r::Unreadable::Path(p) => format!("path {p:?}"),
                r::Unreadable::Export(s) => format!("export {s}"),
            }),
            policy.map(|p| p.total_read_bytes),
        )
    }};
}
fn prepare() -> PathBuf {
    let dir = Path::new("resolution-fixture");
    if dir.exists() {
        fs::remove_dir_all(dir).unwrap();
    }
    fs::create_dir(dir).unwrap();
    let w = dir.canonicalize().unwrap();
    root::SDK
        .set(Box::leak(w.join("sdk").into_boxed_path()))
        .unwrap();
    let app = w.join("apps/demo");
    let write = |p: PathBuf, s: &str| {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, s).unwrap();
    };
    write(
        w.join("package.json"),
        r#"{"workspaces":{"packages":["apps/**","!apps/a"]}}"#,
    );
    write(w.join("sdk/modules/registry/declarations/a.json"), "{}");
    write(
        app.join("package.json"),
        r#"{"dependencies":{"top":"*","link":"file:../../lib","declared":"1.0","@exact/a":"workspace:*","@exact/b":"workspace:*"}}"#,
    );
    for f in [
        "src/a.contract",
        "src/é.contract",
        "src/a.ext",
        "src/.contract",
        "src/exact.json",
        "a.contract",
        "src/c/d.file",
    ] {
        write(app.join(f), "file contents");
    }
    write(w.join("escape.contract"), "escape");
    symlink(w.join("escape.contract"), app.join("src/out.contract")).unwrap();
    symlink("never", app.join("src/dangle.contract")).unwrap();
    symlink("loop.contract", app.join("src/loop.contract")).unwrap();
    for (name, doc) in [
        (
            "ok",
            r#"{"name":"@a/b","version":"1.2","exports":{".":{"default":"./main.contract"},"./sub":"./sub/exact.json","./a":"./not.here"}}"#,
        ),
        ("plain", r#"{"name":"plain","forma":"./dir/plain.forma"}"#),
        ("invalid", "{]"),
        ("bad", r#"{"exports":"../bad"}"#),
        ("empty", "{}"),
        ("wrong", r#"{"exports":"./a.js"}"#),
        ("away", "{}"),
        ("broken", "{}"),
        (
            "@scope/n",
            r#"{"name":"@scope/n","exports":"./index.contract"}"#,
        ),
        ("@exact/a", "{}"),
    ] {
        let d = app.join("node_modules").join(name);
        write(d.join("package.json"), doc);
        if name != "empty" && name != "away" {
            write(d.join("index.contract"), "contents");
        }
    }
    for f in [
        "ok/main.contract",
        "ok/sub/exact.json",
        "wrong/a.js",
        "plain/second.contract",
        "plain/exact.json",
    ] {
        write(app.join("node_modules").join(f), "export");
    }
    symlink(
        w.join("escape.contract"),
        app.join("node_modules/away/index.contract"),
    )
    .unwrap();
    write(w.join("lib/package.json"), r#"{"version":"2.2"}"#);
    write(w.join("lib/index.contract"), "linked");
    for name in ["link", "outside"] {
        symlink(w.join("lib"), app.join("node_modules").join(name)).unwrap();
    }
    symlink(
        app.join("node_modules/plain"),
        app.join("node_modules/@exact/b"),
    )
    .unwrap();
    write(w.join("node_modules/top/package.json"), "{}");
    write(w.join("node_modules/top/index.contract"), "top");
    app
}
fn main() {
    let app = prepare();
    if let Some(entry) = std::env::args().nth(1) {
        if entry == "control" {
            for name in include_str!("resolve_entries.txt").lines() {
                probe_entry(name, &app);
            }
        } else {
            probe_entry(&entry, &app);
        }
        return;
    }
    let dir = app.join("src");
    let overlays = BTreeMap::from([
        (dir.join("unsaved.contract"), Arc::<str>::from("unsaved")),
        (dir.join("dangle.contract"), Arc::<str>::from("unsaved")),
    ]);
    let mut count = 0;
    let mut refused = 0;
    let local = local_fixture::fixture();
    for spec in ["local/barcode", "local/scanner", "local/not-listed"] {
        let want = query!(resolver_ref, 0, spec, &local, &local, 0, false, None);
        let got = query!(resolver, 0, spec, &local, &local, 0, false, None);
        assert_eq!(got, want, "{spec}");
        if spec != "local/not-listed" {
            assert!(want.0.as_ref().unwrap().3.is_ok());
        }
        count += 1;
        refused += usize::from(got.0.is_err());
    }
    for spec in [
        "",
        "/",
        "\\",
        "@",
        "@scope",
        "@scope/",
        "@scope/n",
        "é",
        "a//b",
        "../",
        "./",
        "./a/.",
        "./a/./b",
        "./a.contract",
        "./é.contract",
        "./.contract",
        "./a.ext",
        "a.contract",
        "a.contract/z",
        "../a.contract",
        "../../escape.contract",
        "./c/../a.contract",
        "./dangle.contract",
        "./unsaved.contract",
        "./loop.contract",
        "./out.contract",
        "./exact.json",
        "exact:",
        "exact:n",
        "exact:content",
        "exact:motion",
        "local/x",
        "local/",
        "@exact/a",
        "@exact/a/sub",
        "@exact/b",
        "@exact/c",
        "ok",
        "ok/a",
        "ok/sub",
        "ok/no",
        "ok/../a",
        "plain",
        "plain/exact.json",
        "plain/second.contract",
        "empty",
        "wrong",
        "bad",
        "away",
        "link",
        "outside",
        "declared",
        "top",
        "invalid",
        "nothing",
        "./a\0.contract",
        "a\0b",
    ] {
        for tag in 0..5 {
            for mode in 0..4 {
                for bounded in [false, true] {
                    for overlay in [None, Some(&overlays)] {
                        let want =
                            query!(resolver_ref, tag, spec, &app, &dir, mode, bounded, overlay);
                        let got = query!(resolver, tag, spec, &app, &dir, mode, bounded, overlay);
                        assert_eq!(got, want, "{spec:?} {tag} {mode} {bounded}");
                        count += 1;
                        refused += usize::from(got.0.is_err());
                    }
                }
            }
        }
        assert_eq!(
            resolver::member_declares(&app, spec),
            resolver_ref::member_declares(&app, spec)
        );
        count += 1;
    }
    for d in ["ok", "plain", "bad", "@scope/n", "invalid", "missing"] {
        let dir = app.join("node_modules").join(d);
        let manifest = dir.join("package.json");
        for mode in 0..4 {
            let mut a = policy(&app, mode);
            let mut b = a.clone();
            let want = resolver_ref::package_design(a.as_mut(), &dir, &manifest)
                .map(|p| (p.path, p.name, p.named));
            let got = resolver::package_design(b.as_mut(), &dir, &manifest)
                .map(|p| (p.path, p.name, p.named));
            assert_eq!(got, want);
            assert_eq!(a.map(|p| p.total_read_bytes), b.map(|p| p.total_read_bytes));
            count += 1;
        }
    }
    println!("resolver comparisons {count} refused {refused}");
}

mod resolver_fault;
fn skip(name: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(name)
}
macro_rules! probe {
    ($module:ident,$entry:expr,$app:expr) => {{
        use $module as r;
        let app: &Path = $app;
        let mut watched = Vec::new();
        let spec = "ok";
        let from = r::Origin::App;
        let file = app.join("a.contract");
        let resolved = r::Resolved {
            key: file.clone(),
            builtin: None,
            origin: from.clone(),
        };
        let result = match $entry {
            "resolve" => r::resolve(spec, app, &from, app, &mut watched),
            "resolve_in" => r::resolve_in(None, spec, app, &from, app, &mut watched),
            "resolve_within" => r::resolve_within(spec, app, &from, app, &mut watched, true),
            "resolve_within_in" => {
                r::resolve_within_in(None, spec, app, &from, app, &mut watched, true)
            }
            "resolve_reading_in" => r::resolve_reading_in(
                r::ResolveInputs {
                    policy: None,
                    contract_overlays: None,
                },
                spec,
                app,
                &from,
                app,
                &mut watched,
                true,
                &mut None,
            ),
            "resolve_view" => r::resolve_view(spec, app, &mut watched, true),
            "resolve_view_in" => r::resolve_view_in(None, spec, app, &mut watched, true),
            _ => Ok(resolved),
        };
        let observed = match result {
            Err(e) => format!("{e:?}"),
            Ok(res) => match $entry {
                "read" => format!("{:?}", res.read(app)),
                "read_in" => format!("{:?}", res.read_in(None, app)),
                "read_under" => format!("{:?}", r::read_under(app, &file)),
                "read_under_in" => format!("{:?}", r::read_under_in(None, app, &file)),
                "root" => format!("{:?}", from.root(app)),
                "member_declares" => r::member_declares(app, "declared").to_string(),
                "pinned_declarations" | "skip_registry_call" | "replace_registry_answer" => format!("{:?}", r::pinned_declarations()),
                "package_design" => format!(
                    "{:?}",
                    r::package_design(None, app, &app.join("node_modules/ok/package.json"))
                        .map(|d| (d.path, d.named, d.name))
                ),
                _ => format!("{:?} {:?}", res.key, res.origin),
            },
        };
        (observed, watched)
    }};
}
fn probe_entry(entry: &str, app: &Path) {
    if matches!(entry, "skip_builtin_call" | "replace_builtin_answer") {
        let want = query!(resolver_ref, 0, "exact:motion", app, app, 0, false, None);
        let got = query!(resolver_fault, 0, "exact:motion", app, app, 0, false, None);
        assert!(want.0.is_ok());
        if want != got {
            println!("mismatch {entry}");
            std::process::exit(7);
        }
        return;
    }
    if matches!(entry, "skip_local_call" | "replace_local_answer") {
        let local = local_fixture::fixture();
        let want = query!(resolver_ref, 0, "local/scanner", &local, &local, 0, false, None);
        assert!(want.0.is_ok());
        let got = query!(resolver_fault, 0, "local/scanner", &local, &local, 0, false, None);
        if want != got {
            println!("mismatch {entry}");
            std::process::exit(7);
        }
        return;
    }
    if matches!(entry, "skip_overlay_call" | "replace_overlay_answer") {
        let dir = app.join("src");
        let overlays = BTreeMap::from([(dir.join("unsaved.contract"), Arc::<str>::from("body"))]);
        let want = query!(resolver_ref, 0, "./unsaved.contract", app, &dir, 0, false, Some(&overlays));
        assert!(want.0.is_ok());
        let got = query!(resolver_fault, 0, "./unsaved.contract", app, &dir, 0, false, Some(&overlays));
        if want != got {
            println!("mismatch {entry}");
            std::process::exit(7);
        }
        return;
    }
    if matches!(entry, "missing_file_key" | "skip_key_call" | "replace_key_answer") {
        let path = app.join("unwritten.contract");
        let want = cx::missing_file_key(&path).unwrap();
        if resolver_fault::missing_file_key(&path) != Some(want) {
            println!("mismatch {entry}");
            std::process::exit(7);
        }
        return;
    }
    let want = probe!(resolver_ref, entry, app);
    let got = probe!(resolver_fault, entry, app);
    if want != got {
        println!("mismatch {entry}");
        std::process::exit(7);
    }
}
