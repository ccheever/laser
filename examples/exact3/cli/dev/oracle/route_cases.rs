use serde_json::{json, Value};
use std::{fs, path::Path};
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
include!("row.rs");
mod old {
    use super::*;
    include!("old_route.rs");
    pub fn read(p: &Path) -> Vec<RouteRow> {
        read_routes(p)
    }
    pub fn loc(r: &RouteRow, s: &str, to: &str) -> Option<String> {
        r.orig_location(s, to)
    }
}
mod new {
    use super::*;
    include!("ad_route.rs");
    pub fn read(p: &Path) -> Vec<RouteRow> {
        read_routes(p)
    }
    pub fn loc(r: &RouteRow, s: &str, to: &str) -> Option<String> {
        r.location(s, to)
    }
}
fn values(rows: &[RouteRow]) -> Vec<Value> {
    rows.iter()
        .map(|r| json!([r.pattern, r.document, r.param_map, r.status, r.redirect]))
        .collect()
}
fn row(pattern: &str, map: &str, alias: bool) -> RouteRow {
    RouteRow {
        pattern: pattern.into(),
        document: alias.then(String::new),
        param_map: map.into(),
        status: None,
        redirect: None,
    }
}
fn main() {
    let patterns = [
        "/:id",
        "/a",
        "/a/",
        "//a",
        "/:x/b",
        "/a/:x",
        "/a/:x/:z",
        "//long//:a",
        "aa:b",
        "/a",
        "路/:p",
        "/",
    ];
    let rows = patterns
        .iter()
        .map(|s| row(s, "", false))
        .collect::<Vec<_>>();
    let paths = [
        "",
        "/",
        "///",
        "/a",
        "/a/",
        "a",
        "/b",
        "/a/b",
        "x/b",
        "/long/x",
        "long//x",
        "//aa:b",
        "路///字",
        "/a/b/c",
        "/a//b/c/d",
        "/a/é",
    ];
    if let Some(arm) = std::env::args().nth(1) {
        let r = row("/p/:x", "a=x", false);
        let start = std::time::Instant::now();
        let mut sum = 0;
        for i in 0..10000 {
            let s = std::hint::black_box(paths[i % paths.len()]);
            let (slot, location) = if arm == "k" {
                (
                    new::match_route(&rows, s),
                    new::loc(&r, "/p/abc?q=1", "/to/:a"),
                )
            } else {
                (
                    old::match_route(&rows, s),
                    old::loc(&r, "/p/abc?q=1", "/to/:a"),
                )
            };
            sum += slot.map_or(0, |r| r.pattern.len()) + location.unwrap().len();
        }
        println!("{} {sum}", start.elapsed().as_nanos());
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let p = temp.path();
    assert!(new::read(p).is_empty() && old::read(p).is_empty());
    for doc in [
        "[]",
        "{}",
        "null",
        "0",
        "no",
        "[",
        "[{}]",
        r#"{"z":"file","ignored":[],"a":"index","a":"last"}"#,
        r#"[["p","doc","",null,null],["a","doc"],["b","d",""],["c","d","",42],["e","doc","",4,null,3]]"#,
        r#"[{"url":"a","document":"file","extra":{"k":[]} },{"pattern":"a","redirect":"c","param_map":"z=w","status":308}]"#,
        r#"[{"pattern":"a","url":"b","document":"c"},{"pattern":"bad","param_map":null,"document":"def"},{"pattern":"x","document":null}]"#,
        r#"[{"url":"🌐","document":"a\nb","status":65535},{"url":"b","redirect":"","status":0},{"url":"c","redirect":"a","status":-1}]"#,
        r#"[null,{"pattern":"a","document":false},{"pattern":"a","redirect":"b","status":65536},{"pattern":"a","document":"x","status":200.0}]"#,
        r#"{"\u0061":"y","a":"z","b":false,"":"0"}"#,
        r#"[{"url":"x","url":"y","document":"old","document":"path","status":null},2,["/","x",null,3,null]]"#,
        r#"[{"pattern":"a","redirect":"c","document":"d","param_map":"x=1","status":300,"more_fields_which_are_long":[1,2]}]"#,
        r#"[{"url":"a","document":"b","extra":"x"},{"url":"b","document":"c","status":"201"}]"#,
    ] {
        fs::write(p.join("routes.json"), doc).unwrap();
        let expected = values(&old::read(p));
        assert_eq!(expected, values(&new::read(p)), "{doc}");
        println!("{}", json!(["rows", doc, expected]));
    }
    for path in paths {
        let slot = |r: Option<&RouteRow>| {
            r.map_or(0, |x| {
                rows.iter().position(|y| std::ptr::eq(x, y)).unwrap() + 1
            })
        };
        let expected = slot(old::match_route(&rows, path));
        assert_eq!(expected, slot(new::match_route(&rows, path)), "{path}");
        println!("{}", json!(["path", patterns, path, expected]));
    }
    for (from, to, map) in [
        ("/p/:x", "/v/:a", "a=x"),
        ("/p/:x", "/v/:a", "a=x,a=y"),
        ("/p/:x", "/v/:a", "bad,a=y"),
        ("/p/:x", "/v/:a", ""),
        ("/p/:x", "/v/:a", "a=x=y"),
        ("/p/:x", "/", ""),
        ("/p/:x", "abc///new", ""),
        ("/p/:x", "/q/:x/:x", "x=x"),
        ("/p/:x/:x", "/q/:z", "z=x"),
        ("/", "/next", ""),
        ("/p/:x/:y", "/q/:a/:b", "a=x,b=y"),
        ("/p/:x/:x/:x", "/q/:z", "z=x"),
    ] {
        for raw in [
            "/",
            "/p/a",
            "/p/a/b",
            "/p/%4A",
            "/p/%2F",
            "/p/é?q=1#2",
            "/p/a#x",
            "/p/..",
            "/p//a/",
            "/x",
            "p/a",
            "/p/%zz",
            "/p/hello%20world",
        ] {
            for alias in [true, false] {
                let r = row(from, map, alias);
                let expected = old::loc(&r, raw, to);
                assert_eq!(
                    expected,
                    new::loc(&r, raw, to),
                    "{from} {raw} {to} {map} {alias}"
                );
                println!(
                    "{}",
                    json!(["redirect", from, to, map, raw, alias, expected])
                );
            }
        }
    }
}
