#![allow(dead_code)]
use std::{
    collections::BTreeMap,
    io,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    sync::Arc,
};
mod sources;
#[path = "policy_reference.rs"]
mod workspace_policy;
mod root {
    pub fn sdk_root() -> &'static std::path::Path {
        std::path::Path::new("/sdk")
    }
}
mod resolver_virtual;
#[cfg(sweep)]
mod resolver_virtual_k;
#[cfg(sweep)]
extern crate self as cli_k;
#[cfg(sweep)]
include!("resolve_bindings.rs");

fn bytes(p: &Path) -> &[u8] {
    p.as_os_str().as_bytes()
}
fn add(dst: &mut Vec<u8>, s: &[u8]) {
    dst.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    dst.extend(s);
}
mod host {
    use super::*;
    use std::cell::{Cell, RefCell};
    thread_local! {pub static CASE:Cell<u32>=const{Cell::new(0)};pub static OPS:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};}
    fn record(op: u8, path: &Path, base: &Path, ok: bool, res: &[u8]) {
        OPS.with_borrow_mut(|out| {
            out.extend([op, u8::from(ok)]);
            add(out, bytes(path));
            add(out, bytes(base));
            add(out, res);
        });
    }
    fn empty() -> &'static Path {
        Path::new("")
    }
    pub trait Operations {
        fn trace_canon(&self) -> io::Result<PathBuf>;
        fn trace_file(&self) -> bool;
        fn trace_link(&self) -> bool;
    }
    impl Operations for Path {
        fn trace_canon(&self) -> io::Result<PathBuf> {
            let c = CASE.get();
            let raw = self.to_str().unwrap();
            let manifest = raw.ends_with("/package.json");
            let install = raw.contains("/node_modules/");
            let sdk = raw.starts_with("/sdk");
            let result = if (c == 1 && install && manifest)
                || (c == 2 && !manifest && !sdk)
                || (c == 11 && sdk)
                || (c == 13 && !install && manifest)
            {
                Err(io::Error::from(io::ErrorKind::NotFound))
            } else if c == 3 && !manifest {
                Err(io::Error::from(io::ErrorKind::PermissionDenied))
            } else if c == 4 && !manifest {
                Ok(PathBuf::from("/other/a.contract"))
            } else if matches!(c, 5 | 6 | 7) && install {
                Ok(Path::new("/linked").join(self.file_name().unwrap()))
            } else if c == 8 && !install && manifest {
                Ok(PathBuf::from("/outside/package.json"))
            } else if c == 9 && !manifest && sdk && raw != "/sdk" {
                Ok(PathBuf::from("/else/p.json"))
            } else {
                Ok(self.components().collect())
            };
            let reply = match &result {
                Ok(key) => bytes(key).to_vec(),
                Err(e) => e.to_string().into_bytes(),
            };
            record(2, self, empty(), result.is_ok(), &reply);
            result
        }
        fn trace_file(&self) -> bool {
            let c = CASE.get();
            let ok = if self.starts_with("/sdk") {
                c != 12
            } else if c == 15 {
                self.starts_with("/w/node_modules")
            } else if c == 2 {
                self.ends_with("package.json")
            } else {
                !matches!(c, 10 | 13 | 14)
            };
            record(3, self, empty(), ok, b"");
            ok
        }
        fn trace_link(&self) -> bool {
            let ok = matches!(CASE.get(), 16 | 17);
            record(4, self, empty(), ok, b"");
            ok
        }
    }
    pub fn missing(p: &Path) -> Option<PathBuf> {
        let key = p.file_name().map(|name| Path::new("/w/app").join(name));
        record(
            5,
            p,
            empty(),
            key.is_some(),
            key.as_deref().map_or(b"".as_slice(), bytes),
        );
        key
    }
    fn get(op: u8, root: &Path, path: &Path) -> io::Result<String> {
        let c = CASE.get();
        let data = if path.to_str().unwrap().contains("/node_modules/")
            || path.starts_with("/linked")
        {
            match c {
                18 => None,
                19 => Some("{"),
                20 => Some(r#"{"exports":{"./x":"./y.contract"}}"#),
                21 => Some(r#"{"exports":"./a/../x"}"#),
                22 => Some(r#"{"exports":"./a.js"}"#),
                23 => Some(r#"{"exports":"./exact.json"}"#),
                24 => Some(
                    r#"{"version":"2","exports":{".":"./dir/main.contract","./x":"./x.contract"}}"#,
                ),
                _ => Some("{}"),
            }
        } else if path == Path::new("/w/package.json") {
            Some(r#"{"workspaces":["app"]}"#)
        } else if path == Path::new("/w/app/package.json") {
            match c {
                5 => Some(r#"{"dependencies":{"a":"file:/linked"}}"#),
                6 => Some(r#"{"dependencies":{"a":"file:/other"}}"#),
                25 => Some(r#"{"dependencies":{"a":false}}"#),
                15 | 10 => Some(r#"{"devDependencies":{"a":"1"}}"#),
                16 => Some(r#"{"dependencies":{"@exact/a":"workspace:*"}}"#),
                17 => Some(r#"{"dependencies":{"@exact/a":"file:/else"}}"#),
                _ => Some("{}"),
            }
        } else {
            None
        };
        let result = data
            .map(str::to_owned)
            .ok_or_else(|| io::Error::other("read failed"));
        record(
            op,
            path,
            root,
            result.is_ok(),
            data.unwrap_or("read failed").as_bytes(),
        );
        result
    }
    pub fn read(p: impl AsRef<Path>) -> io::Result<String> {
        get(5, empty(), p.as_ref())
    }
    pub fn under(
        _: Option<&mut workspace_policy::ActivePolicy>,
        base: &Path,
        key: &Path,
        _: bool,
    ) -> io::Result<String> {
        get(1, base, key)
    }
}
#[derive(Debug, PartialEq)]
struct Answer {
    kind: u32,
    id: u32,
    key: String,
    name: String,
    version: String,
    root: String,
    manifest: String,
    watch: Vec<u8>,
    unread: String,
    ops: Vec<u8>,
}
impl Answer {
    fn new() -> Self {
        Self {
            kind: 0,
            id: 0,
            key: String::new(),
            name: String::new(),
            version: String::new(),
            root: String::new(),
            manifest: String::new(),
            watch: Vec::new(),
            unread: String::new(),
            ops: Vec::new(),
        }
    }
}
macro_rules! run {
    ($module:ident,$tag:expr,$spec:expr,$mode:expr,$case:expr) => {{
        use $module as r;
        let app = Path::new("/w/app");
        let mut a = Answer::new();
        host::CASE.set($case);
        let mut p = workspace_policy::ActivePolicy {
            root: app.into(),
            max_file_bytes: 10000,
            max_total_read_bytes: 100000,
            total_read_bytes: 0,
        };
        let policy = ($mode == 2).then_some(&mut p);
        let mut watched = Vec::new();
        let mut unreadable = None;
        let overlays = BTreeMap::from([(app.join("held.contract"), Arc::from("body"))]);
        let origin = match $tag {
            1 => r::Origin::Package {
                name: "owner".into(),
                version: "v".into(),
                root: app.into(),
                manifest: app.join("package.json"),
            },
            2 => r::Origin::Builtin,
            3 => r::Origin::Pinned("@exact/n".into()),
            _ => r::Origin::App,
        };
        let res = if $tag == 4 {
            r::resolve_view_in(policy, $spec, app, &mut watched, $mode == 1)
        } else {
            let inputs = r::ResolveInputs {
                policy,
                contract_overlays: Some(&overlays),
            };
            r::resolve_reading_in(
                inputs,
                $spec,
                app,
                &origin,
                app,
                &mut watched,
                $mode == 1,
                &mut unreadable,
            )
        };
        a.ops = host::OPS.take();
        match res {
            Err((id, why)) => {
                a.id = [
                    "contract-use-path",
                    "contract-use-builtin",
                    "contract-use-local",
                    "contract-use-unreadable",
                    "contract-use-package",
                    "contract-use-standard-unavailable",
                    "contract-use-package-outside",
                ]
                .iter()
                .position(|v| *v == id)
                .unwrap() as u32;
                a.key = why;
            }
            Ok(res) => {
                a.key = res.key.into_os_string().into_string().unwrap();
                a.kind = match res.origin {
                    r::Origin::Builtin => {
                        if a.key == "exact:motion" {
                            1
                        } else {
                            2
                        }
                    }
                    r::Origin::App => 3,
                    r::Origin::Pinned(name) => {
                        a.name = name;
                        8
                    }
                    r::Origin::Package {
                        name,
                        version,
                        root,
                        manifest,
                    } => {
                        if name == "owner" {
                            3
                        } else {
                            a.name = name;
                            a.version = version;
                            a.root = root.to_str().unwrap().into();
                            a.manifest = manifest.to_str().unwrap().into();
                            9
                        }
                    }
                }
            }
        }
        for item in watched {
            add(&mut a.watch, bytes(&item));
        }
        a.unread = match unreadable {
            Some(r::Unreadable::Path(p)) => p.into_os_string().into_string().unwrap(),
            Some(r::Unreadable::Export(s)) => s,
            None => String::new(),
        };
        a
    }};
}
#[cfg(not(sweep))]
fn main() {
    fn hex(s: &[u8]) -> String {
        if s.is_empty() {
            return "-".into();
        }
        s.iter().map(|b| format!("{b:02x}")).collect()
    }
    let mut cases = Vec::new();
    for spec in [
        "",
        "/a",
        "a\\b",
        "file.contract",
        "file.contract/sub",
        "exact:",
        "exact:n",
        "exact:motion",
        "exact:content",
        "./",
        "./a/./b",
        "./a//b",
        "./file.ext",
        "./file.contract",
        "./exact.json",
        "./.contract",
        "../a.contract",
        "./d/../ok.contract",
        "./é.contract",
        "./held.contract",
    ] {
        for tag in [0, 1, 2, 3] {
            cases.push((tag, spec, 0, 0));
        }
    }
    for tag in [0, 1, 2, 3] {
        for case in [2, 3, 4] {
            for spec in [
                "./held.contract",
                "./gone.contract",
                "./held.js",
                "../x.contract",
            ] {
                cases.push((tag, spec, 2, case));
            }
        }
    }
    for spec in ["a", "a/x", "@exact/a", "a/yes.contract"] {
        for case in 0..25 {
            cases.push((0, spec, 1, case));
            cases.push((4, spec, 0, case));
        }
    }
    for spec in [
        "@",
        "@scope",
        "@scope/name",
        "@s/x/y.contract",
        "a/",
        "a//x",
        "a/../x",
        "a/.",
        "a/z/",
        "@exact/a/z",
        "@exact/a",
        "a",
        "a/x",
        "pkg.contract",
        "local/",
        "@exact/",
        "../x",
        "",
    ] {
        for tag in [1, 2, 3, 4] {
            if tag != 2 || spec != "local/" {
                cases.push((tag, spec, 2, 0));
            }
        }
    }
    for case in [5, 6, 7, 10, 13, 14, 15, 16, 17, 18] {
        for mode in 0..3 {
            cases.push((0, "a", mode, case));
        }
    }
    for case in [0, 8, 10, 13, 25] {
        cases.push((5, "a", 1, case));
    }
    for (tag, spec, mode, case) in cases {
        let a = if tag == 5 {
            let mut answer = Answer::new();
            host::CASE.set(case);
            answer.kind =
                10 + u32::from(resolver_virtual::member_declares(Path::new("/w/app"), spec));
            answer.ops = host::OPS.take();
            answer
        } else {
            run!(resolver_virtual, tag, spec, mode, case)
        };
        let class = if tag == 4
            || matches!(a.kind, 8 | 9)
            || !a.ops.is_empty() && !spec.starts_with('.')
            || a.key.ends_with("is not a package name")
            || a.id >= 4
        {
            "package"
        } else {
            "resolve"
        };
        println!(
            "{class}\t{tag}\t{mode}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            hex(spec.as_bytes()),
            a.kind,
            a.id,
            hex(a.key.as_bytes()),
            hex(a.name.as_bytes()),
            hex(a.version.as_bytes()),
            hex(a.root.as_bytes()),
            hex(a.manifest.as_bytes()),
            hex(&a.watch),
            hex(a.unread.as_bytes()),
            hex(&a.ops)
        );
    }
}
#[cfg(sweep)]
fn main() {
    let mut seed = 0x187ef92au64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let mut refused = 0;
    let mut ops = 0;
    let mut total = 0;
    let parts = [
        "a",
        "..",
        ".",
        "",
        "é",
        "\0",
        "foo.contract",
        "exact.json",
        "a.js",
        "@scope",
        "β",
        "𐐷",
        "a\\b",
        "\n",
        "/",
        ".contract",
        "index.contract",
        "x",
        "local",
    ];
    for i in 0..1_000_000 {
        let start = [
            "a",
            "a/",
            "./",
            "../",
            "@exact/a",
            "@exact/",
            "@",
            "@s/",
            "exact:",
            "exact:motion",
            "exact:content",
            "./held.contract",
            "x/",
            "a.contract",
            "local/",
            "",
        ];
        let mut spec = start[next(start.len())].to_string();
        for j in 0..next(7) {
            if j > 0 {
                spec.push('/')
            }
            spec.push_str(parts[next(parts.len())]);
        }
        let spec = &*spec;
        let mut tag = next(5) as u32;
        // Real app-local calls go through exact_module_schema in the
        // separate filesystem run and need a real app manifest.
        if tag == 0 && spec.starts_with("local/") {
            tag = 4;
        }
        let mode = next(3) as u32;
        let case = next(25) as u32;
        let want = run!(resolver_virtual, tag, spec, mode, case);
        let got = run!(resolver_virtual_k, tag, spec, mode, case);
        assert_eq!(got, want, "input {i} {spec:?} {tag} {mode} {case}");
        total += 1;
        refused += usize::from(got.kind == 0);
        ops += usize::from(!got.ops.is_empty());
    }
    println!("seed 187ef92a resolve {total} refused {refused} io {ops}");
}
