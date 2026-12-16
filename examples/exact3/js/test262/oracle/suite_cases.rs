fn suite_cases() {
    use exact_js_test262::suite::*;
    let path = "test/language/module-code/a.js";
    for (i, spec) in [
        "./b_FIXTURE.js",
        "../x/c_FIXTURE.js",
        "bare",
        "../../../../x.js",
        "./",
        "./u/../x",
        "./a//b/./c",
        "..",
        "../..",
        "../../../",
        "../é",
        "/x",
        ".",
    ]
    .iter()
    .enumerate()
    {
        let answer = resolve(path, spec);
        let n = answer.as_ref().map_or(-1, |p| p.len() as i64);
        println!("pub fn test_resolve_{i}() -> bool:\n\tvar d: FixedArray[u8,128]=fixed_new()\n\tlet n=t262_resolve(path:{},spec:{},edit dst:d.as_mut_slice())\n\treturn n=={n} and d.as_slice().eq_at(0,{})",bytes(path),bytes(spec),bytes(&answer.unwrap_or_default()));
    }
    for (i, line) in [
        "",
        "github.com/",
        "github.com/tc39/",
        "github.com/tc39/a github.com/X",
        "V8",
        "// Copyright V8",
        "x_V8x",
        "JavaScriptCore",
        "SpiderMonkey",
        "JSC",
        "Chakra",
        "ChakraCore",
        "/pull/",
        "/issues/",
        "bugzilla",
        "show_bug",
        "crbug.com",
        "atlassian.net/browse",
        "172.15.0.1",
        "172.16.0.1",
        "172.31.0.1",
        "172.32.0.1",
        "192.168.0.1",
        "127.0.0.1",
        "10.0.0.1",
        "10.1.2",
        "10.0.0.4294967296",
        "10..0.1",
        ".10.0.0.1",
        "ABC 010.01.02.03.4 123",
        "192.169.0.1",
        "192.167.0.1",
        "10.0.0.4294967295",
        "Copyright JSC /issues/",
        "x 127.0.0.1 x",
    ]
    .iter()
    .enumerate()
    {
        println!(
            "pub fn test_line_{i}() -> bool:\n\treturn t262_flagged({})=={}",
            bytes(line),
            flagged(line)
        );
    }
    for (i, entries) in [vec![], vec![("test/a".into(), u64::MAX, "abc".into())]]
        .iter()
        .enumerate()
    {
        println!("pub fn test_hash_{i}() -> bool:\n\tvar d: FixedArray[u8,64]=fixed_new()\n\tvar b: FixedArray[u8,64]=fixed_new()");
        if entries.is_empty() {
            println!("\tlet n:u32=0");
        } else {
            println!("\tlet n=t262_entry(path:b\"test/a\",size:18446744073709551615,hash:b\"abc\",edit dst:b.as_mut_slice())");
        }
        println!("\tif not t262_digest(s:b.as_slice().take(n),edit dst:d.as_mut_slice()): return false\n\treturn t262_verify(found:d.as_slice(),want:{},count:1,files:1)",bytes(&digest(entries)));
    }
}
mod suite_bridge {
    include!("adapter/suite.rs");
}
fn diff_suite(s: &str, i: usize) {
    let path = ["", "a.js", "test/dir/x.js", "test//", "/a/b", "test/a/b/"][i % 6];
    let spec = format!(
        "{}{s}",
        ["./", "../", "../../", "./a//b/../", "/", ""][i % 6]
    );
    assert_eq!(
        suite_bridge::resolve(path, &spec),
        exact_js_test262::suite::resolve(path, &spec),
        "{path:?} {spec:?}"
    );
    let t = format!(
        "{}{s}",
        [
            "github.com/",
            "10.1.2.",
            "V8",
            "  // Copyright ",
            "172.16.2.0",
            ""
        ][i % 6]
    );
    assert_eq!(
        suite_bridge::flagged(&t),
        exact_js_test262::suite::flagged(&t),
        "{t:?}"
    );
}
