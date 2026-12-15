#![allow(dead_code, unused_imports)]
use exact_session_host::BuildRecord;
use serde_json::{json, Value};
use std::{ffi::OsStr, hint::black_box, os::unix::ffi::OsStrExt};
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
#[cfg(typed)]
mod parse;
mod why;
fn read(data: &[u8], fail: bool) -> std::io::Result<Vec<u8>> {
    if fail {
        return Err(std::io::Error::other(
            String::from_utf8(data.to_vec()).unwrap(),
        ));
    }
    Ok(data.to_vec())
}
fn main() {
    let roots: Vec<&[u8]> = vec![
        b"",
        b".",
        b"./",
        b"..",
        b"/",
        b"//",
        b"/.",
        b"/..",
        b"root",
        b"root/",
        b"root/.",
        b"root//./",
        b"./a//b/./.",
        b"a/b/..",
        b"../name",
        b"aa/.hidden",
        b".x",
        b"a\\b",
        b"bad/\xff",
        b"bad/\xff/ok",
        b"\xf0\x9f",
        b"tool/\xf0\x9f\x8e\x89",
    ];
    let mut revisions: Vec<(Option<&[u8]>, Option<&str>, Vec<u8>, bool)> = roots
        .iter()
        .map(|&p| (Some(p), Some("source"), vec![], false))
        .collect();
    revisions.push((None, Some(""), vec![], false));
    revisions.push((None, Some("revision"), vec![], false));
    for n in [0, 1, 55, 56, 63, 64, 65, 129, 256] {
        revisions.push((None, None, (0..n).map(|i| i as u8).collect(), false));
    }
    revisions.push((None, None, b"read error".to_vec(), true));
    let subjects = [
        "",
        "/",
        "/x",
        "//subject",
        "./",
        "../",
        "./out",
        "../out",
        "..//",
        "x/y",
        "a/../b",
        ".",
        "..",
        ".../x",
        ".hidden/out",
        "..a/x",
        "file",
        "property",
        "\\root",
        "./café",
        "./a\0b",
    ];
    let routes: Vec<_> = subjects
        .into_iter()
        .flat_map(|s| (0..4).map(move |mask| (s, mask & 1 != 0, mask & 2 != 0)))
        .collect();
    let mut results = vec![
        Err("The output has no build record".to_owned()),
        Err("bad\n\"😀\"".to_owned()),
    ];
    for i in 0..32 {
        let mut steps = vec![];
        for j in 0..i % 4 {
            steps.push(
                json!({"name":format!("stage {j}"),"status":if i&4==0{"rebuilt"}else{"reused"},
                "inputs":[{"file":"app.contract","range":[1,3,1,8]},{"file":"a\nλ","range":null}],
                "elapsed_ms":j+1,"reason":if i&8==0{None}else{Some("after change")}}),
            )
        }
        let publication=(i&16!=0).then(||json!({"selection":{"swift":"x","SDK":"☃"},"cache_key":"key","executable_bytes":8032,
            "bundle_bytes":123456,"open_reused":i&1==0,"reinstalled":i&2!=0,"live_plan_revision":42}));
        let record:BuildRecord=serde_json::from_value(json!({"target":"./out/⚡","key":"123","previous_key":(i&1!=0).then_some("old"),"steps":steps,"publication":publication})).unwrap();
        results.push(Ok(record));
    }
    if let Some(task) = std::env::args().nth(1) {
        let mut count = 0;
        let start = std::time::Instant::now();
        for _ in 0..128 {
            if task == "revision" {
                for (r, s, data, fail) in &revisions {
                    let _ = black_box(why::select(black_box(*r), *s, || read(data, *fail)));
                    count += 1;
                }
            } else if task == "route" {
                for &(s, h, p) in &routes {
                    let _ = black_box(why::route(black_box(s), h, p));
                    count += 1;
                }
            } else {
                for result in &results {
                    let _ = black_box(why::emit("./out", black_box(result.clone())));
                    count += 1;
                }
            }
        }
        println!("{} {count}", start.elapsed().as_nanos());
        return;
    }
    for (root, src, data, fail) in revisions {
        let mut reads = 0;
        let result = why::select(root, src, || {
            reads += 1;
            read(&data, fail)
        });
        if let Some(p) = root {
            std::env::set_var("EXACT_TOOLCHAIN_ROOT", OsStr::from_bytes(p));
            assert_eq!(exact_cli::build_why::revision(), result);
        }
        println!(
            "{}",
            json!(["revision", root, src, data, fail, reads, result])
        )
    }
    for (s, h, p) in routes {
        println!("{}", json!(["route", s, h, p, why::route(s, h, p)]));
    }
    for result in results {
        let subject = "./out/λ\"";
        let o = why::emit(subject, result.clone());
        let data = result.map(|r| serde_json::to_string(&r).unwrap());
        assert!(o.artifacts.is_empty() && o.next.is_empty());
        println!(
            "{}",
            json!(["answer", subject, data, o.result, o.text, o.findings])
        )
    }
}
