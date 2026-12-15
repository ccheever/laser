fn lo_commands() -> Vec<String> {
    let source = [
        "cargo test&",
        "cargo test && cargo test&",
        "&",
        "CARGO_BUILD_JOBS=: cargo test",
        "CARGO_BUILD_JOBS=/ cargo test",
        "CARGO_BUILD_JOBS=1/ cargo test",
        "bun test ./.test.ts",
        "bun test ./_spec.jsx",
        "bun test ./.js",
        "bun test ./.test.js ./_test.ts",
        "bun test .//.spec.mjs",
        "bun test ./_test.ts && bun test ./_spec.js",
        "",
        " ",
        "&&",
        "&&&",
        "cargo test",
        "cargo test&&",
        "&&cargo test",
        "cargo test&&&cargo test",
        "cargo test&&cargo test",
        "cargo test & cargo test",
        "cargo test &&\nbun test ./a.test.js && cargo test",
        "bun install --frozen-lockfile",
        "bun  install --frozen-lockfile",
        "bun web/tests/routes/model/check.mjs --blocking",
        "cargo check -p exact-collection-host --target wasm32-unknown-unknown",
        "cargo check -p exact-collection-host --target wasm32-unknown-unknown --",
        "cargo",
        "bun",
        "test",
        "cargo check",
        "Cargo test",
        "cargo_test",
        "cargo test\n--lib",
        "cargo\rtest",
        "cargo test; echo hi",
        "a=b",
        "=x cargo test",
        "CARGO_BUILD_JOBS=1",
        "CARGO_INCREMENTAL=+001",
        "CARGO_INCREMENTAL=1 CARGO_BUILD_JOBS=3 cargo test --offline -- --exact",
        "CARGO_BUILD_JOBS= cargo test --$",
        "bad=a foo | x",
        "cargo test -p unit -- --skip s",
        "cargo test --profile=release",
        "cargo test --profile dev",
        "cargo test --bad",
        "cargo test -- --bad",
        "cargo test -- --skip",
        "cargo test -- --skip one --",
        "cargo test -p -- --exact",
        "cargo test --lib --",
        "cargo test --lib -- --exact",
        "cargo test -- --ignored && cargo test --profile release",
        "cargo test --lib&&bun test",
        "bun test",
        "bun test --timeout 5",
        "bun test --bad",
        "bun test --bad ./a.spec.ts",
        "bun test false --bogus",
        "bun test --timeout=0 ./a.test.js -t name b/b.spec.ts",
        "bun test a/a.test.js b/b.spec.ts c/c_spec.cts && cargo test -p x",
        "bun test ./a.test.js && bun test ./b.test.js && cargo test --illegal",
        "bun test /foo_test.js",
        "bun test ./foo.test.txt",
        "bun test name.test.ts",
        "bun test a.js/",
        "bun test .test/js",
        "bun test ./test.js",
        "bun test ./x.spec.js/",
        "bun test /",
        "bun test a/x.test.js a/file.ts",
        "bun test ./a.test.js &&",
        "bun test ./a.test.js && echo a",
        "bun test x/x.spec.ts&&bun install --frozen-lockfile&&bun test x/a.test.js",
        "bun test ./a.test.js && bun test --",
        "bun test ./a.test.js && cargo test -- --skip",
        "bun test ./a.test.js && CARGO_INCREMENTAL=-2 cargo test",
    ];
    let mut cases: Vec<_> = source.iter().map(|s| s.to_string()).collect();
    for ws in [
        " ", "  ", "\t", "\r", "\n", "\x0b", "\x0c", "\0", "\u{85}", "\u{a0}", "\u{1680}",
        "\u{2003}", "\u{200b}", "\u{2028}", "\u{3000}", "\u{feff}", "é",
    ] {
        cases.push(format!("{ws}cargo test{ws}"));
        cases.push(format!("cargo{ws}test"));
        cases.push(format!("cargo test{ws}&&{ws}cargo test"));
    }
    for k in [
        "CARGO_BUILD_JOBS",
        "CARGO_INCREMENTAL",
        "CARGO_PROFILE",
        "CARGO_BUILD_JOB",
        "CARGO_BUILD_JOBS0",
        "",
    ] {
        for v in [
            "",
            "0",
            "00",
            "1",
            "-1",
            "+1",
            "+",
            "++1",
            "--",
            "1=",
            "9.1",
            "0a",
            "000000000000000000000000000001",
            "4294967294",
            "4294967295",
            "4294967296",
            "4294967297",
            "18446744073709551616",
        ] {
            cases.push(format!("{k}={v} cargo test"));
        }
    }
    for kind in [
        ".test", "_test", ".spec", "_spec", "test", "spec", "_spEc", "_test.1", "",
    ] {
        for ext in [
            "mjs", "cjs", "mts", "cts", "js", "jsx", "ts", "tsx", "txt", "ts.x", "xjs", "",
        ] {
            cases.push(format!("bun test ./dir.t/thing{kind}.{ext}"));
        }
    }
    cases
}
