#![allow(dead_code)]
use serde_json::Value;
use std::path::Path;
mod design_reference;
mod export_reference;
mod workspace_policy {
    use std::{cell::RefCell, path::Path};
    pub struct ActivePolicy;
    thread_local! {pub static TEXT:RefCell<Option<String>>=const{RefCell::new(None)};}
    pub fn read_for_diagnostics(_: Option<&mut ActivePolicy>, _: &Path) -> Option<String> {
        TEXT.take()
    }
}
#[derive(Debug, PartialEq)]
struct Answer(i64, String, String, u32);
fn want(mode: u32, s: &str, query: &str, root: &str) -> Answer {
    let v: Value = match serde_json::from_str(s) {
        Ok(x) => x,
        Err(e) => {
            let text = e.to_string();
            return Answer(-10 - text.len() as i64, text, String::new(), 0);
        }
    };
    let empty = |n| Answer(n, String::new(), String::new(), 0);
    match mode {
        0 => {
            let mut include = false;
            let ws = &v["workspaces"];
            let patterns = ws.as_array().or_else(|| ws["packages"].as_array());
            for pat in patterns.into_iter().flatten().filter_map(Value::as_str) {
                let (p, yes) = pat.strip_prefix('!').map_or((pat, true), |p| (p, false));
                let p = p.strip_prefix("./").unwrap_or(p).trim_end_matches('/');
                let options = glob::MatchOptions {
                    require_literal_separator: true,
                    ..Default::default()
                };
                if glob::Pattern::new(p)
                    .is_ok_and(|pat| pat.matches_path_with(Path::new(query), options))
                {
                    include = yes;
                }
            }
            empty(i64::from(include))
        }
        1 => {
            let Some(version) = [
                "dependencies",
                "devDependencies",
                "optionalDependencies",
                "peerDependencies",
            ]
            .iter()
            .find_map(|k| v[k].get(query)) else {
                return empty(-3);
            };
            let s = version.as_str().unwrap_or("");
            Answer(s.len() as i64, s.to_owned(), String::new(), 0)
        }
        2 => {
            let version = v["version"].as_str().unwrap_or("").to_owned();
            let entry = match export_reference::sub(&v["exports"], query) {
                Some(s) => s,
                None if !v["exports"].is_null() => return Answer(-3, String::new(), version, 0),
                None if query.is_empty() => "./index.contract".to_owned(),
                None => format!("./{query}"),
            };
            let ok = entry
                .strip_prefix("./")
                .is_some_and(|s| !s.split('/').any(|p| p.is_empty() || p == "." || p == ".."));
            Answer(if ok { entry.len() as i64 } else { -4 }, entry, version, 0)
        }
        3 => {
            workspace_policy::TEXT.set(Some(s.to_owned()));
            if let Some(design) =
                design_reference::package_design(None, Path::new(root), Path::new("x"))
            {
                let file = design.path.into_os_string().into_string().unwrap();
                Answer(
                    file.len() as i64,
                    file,
                    design.name,
                    u32::from(design.named),
                )
            } else {
                empty(-3)
            }
        }
        _ => panic!(),
    }
}
#[cfg(not(sweep))]
fn main() {
    fn hex(s: &str) -> String {
        if s.is_empty() {
            return "-".to_owned();
        }
        s.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
    }
    for doc in [
        r#"{"workspaces":{"packages":{"bogus":"**"}}}"#,
        r#"{"workspaces":false}"#,
        r#"{"workspaces":["*","apps/*","!apps/a"]}"#,
        r#"{"workspaces":{"packages":[null,"**","!apps/*","apps/a"]}}"#,
        r#"{"dependencies":{"x":2},"devDependencies":{"x":"file:wrong"}}"#,
        r#"{"optionalDependencies":{"x":"workspace:*"}}"#,
        r#"{"peerDependencies":{"x":"file:../x"}}"#,
        r#"{"devDependencies":{"x":"1.*"}}"#,
        r#"{"name":"@a/b","version":"2","exports":"./dir/main.contract"}"#,
        r#"{"name":"q","forma":"../style.forma","exports":{"./x":"./x.contract"}}"#,
        r#"{"name":"q","forma":"/absolute","exports":"./../a"}"#,
        r#"{"name":"q","exports":{".":"./","./x":{"default":"./a//b"}}}"#,
        r#"{"name":"β","exports":"no"}"#,
        r#"{"exports":null}"#,
        "null",
        "{}",
        "[1,",
        r#"{"name":"x","exports":"./a/./b"}"#,
    ] {
        for (mode, query) in [
            (0, "apps/a"),
            (0, "apps/b"),
            (1, "x"),
            (2, ""),
            (2, "x"),
            (3, ""),
        ] {
            let Answer(n, out, aux, flag) = want(mode, doc, query, "/w/root");
            println!(
                "{mode}\t{}\t{}\t{n}\t{}\t{}\t{flag}",
                hex(doc),
                hex(query),
                hex(&out),
                hex(&aux)
            );
        }
    }
}
#[cfg(sweep)]
#[path = "abi/manifest.rs"]
mod bindings;
#[cfg(sweep)]
fn main() {
    let mut seed = 0x75ee2093u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let mut nodes = Vec::new();
    let mut buf = Vec::new();
    let mut tmp = Vec::new();
    let mut aux = Vec::new();
    let mut dst = Vec::new();
    let mut total = 0;
    let mut rejected = 0;
    for i in 0..1_000_000 {
        let q = ["", "x", "apps/a", "pkg", "@a/q", "β"][next(6)];
        let root = ["/", "/s/..", "/a/b", "a", "/w/root", "//a//b/"][next(6)];
        let key = [
            "dependencies",
            "devDependencies",
            "optionalDependencies",
            "peerDependencies",
            "other",
        ][next(5)];
        let exports = [
            r#""./x""#,
            r#""./sub/file""#,
            r#""." "#,
            r#""./""#,
            r#""./a/../b""#,
            r#""./../a""#,
            r#"{".":"./dir/sub.contract","./x":"./pkg.contract"}"#,
            r#"{"contract":"./a","default":"./b"}"#,
            "null",
            "[]",
            "false",
            r#"{"default":{"contract":"./x"}}"#,
            r#""/""#,
            r#""/../""#,
        ][next(14)];
        let name = [r#""@a/b""#, r#""q""#, r#""é""#, "null", "false", r#""""#][next(6)];
        let forma = [
            r#""../design.forma""#,
            r#""/q""#,
            r#""./f/a/..""#,
            "null",
            "false",
        ][next(5)];
        let version = [
            r#""file:../dir""#,
            r#""workspace:*""#,
            r#""1.2.3""#,
            "true",
            "null",
        ][next(5)];
        let pat = [
            "!*", "!**", "?", "[A-Z]", "apps/*", "!apps/b", "!/", "./pkg", "β", "**/a",
        ][next(10)];
        let mut doc = format!(
            r#"{{"workspaces":{{"packages":["apps/**","{pat}"]}},"version":{version},"name":{name},"forma":{forma},"exports":{exports},"{key}":{{"{q}":{version}}}}}"#
        );
        if i % 31 == 0 {
            doc.pop();
        }
        let cap = doc.len() + q.len() + root.len() + 128;
        nodes.resize(7 * doc.len(), 0);
        buf.resize(cap, 0);
        tmp.resize(cap, 0);
        dst.resize(cap, 0);
        aux.resize(doc.len(), 0);
        let mode = next(4) as u32;
        let mut meta = [0; 3];
        let n = bindings::cli_inspect_manifest(
            mode,
            doc.as_bytes(),
            q.as_bytes(),
            root.as_bytes(),
            &mut nodes,
            &mut buf,
            &mut tmp,
            &mut aux,
            &mut dst,
            &mut meta,
        )
        .unwrap();
        let size = match n {
            n if n <= -10 => (-10 - n) as usize,
            -4 => meta[2] as usize,
            -3 => 0,
            n if n >= 0 && mode == 0 => 0,
            n if n >= 0 => n as usize,
            _ => panic!("{n} {doc}"),
        };
        let got = Answer(
            n,
            std::str::from_utf8(&dst[..size]).unwrap().into(),
            std::str::from_utf8(&aux[..meta[0] as usize])
                .unwrap()
                .into(),
            meta[1],
        );
        assert_eq!(
            got,
            want(mode, &doc, q, root),
            "{i} {mode} {q:?} {root:?} {doc}"
        );
        if n < 0 {
            rejected += 1;
        }
        total += 1;
    }
    println!("seed 75ee2093 manifest {total} negative {rejected}");
}
