// Included in the temporary Rust harness after the original argument builders.
fn launch_vectors(mut emit: impl FnMut(Value)) {
    let sim = Device {
        id: "NAV-TEST".into(),
    };
    let product = Bundle {
        identifier: "org.exact.navigation".into(),
    };
    let pack = |args: &[String]| args.iter().map(|s| format!("{s}\0")).collect::<String>();
    let name = "phase-1.json".to_owned();
    let mut add = |kind: u32, a: &str, b: &str, extra: &[&str]| {
        let args = match kind {
            0 => exact_apple_tool::strings(extra),
            1 => walk_arguments(&name, a, b, extra),
            _ => resident_arguments(a, b),
        };
        let refs: Vec<_> = args.iter().map(String::as_str).collect();
        let launch = sim.arguments(&product, &refs);
        emit(json!([
            "launch",
            kind,
            sim.id,
            product.identifier,
            name,
            a,
            b,
            pack(&exact_apple_tool::strings(extra)),
            pack(&launch)
        ]));
    };
    for only in MODAL_ARGS {
        add(0, "", "", only);
    }
    for url in ["/", "/second", "/detail", "/r7"] {
        for seed in [
            "",
            "keeps-covered-backing",
            "installs-fallback-parent",
            "root-paint-clears-nonfill",
            "lifts-stack-outside-wrapper",
            "dialog-repeats-retirement-post",
            "repeats-cover-read",
            "root-paint-lifts-scroll",
        ] {
            add(1, url, seed, &[]);
        }
    }
    for args in [
        &["--delay-paint-at", "0"][..],
        &["--delay-paint-at", "2"],
        &["--paint-references"],
        &["--viewport-cover-work", "yes"],
    ] {
        add(1, "/", "", args);
    }
    add(2, "resident.sock", "witness", &[]);
}
