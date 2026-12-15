//! @ref LLP 0044.000#refutations — distinguish layout from emitted ABI and certificates.
use super::{LASER, Trial};

#[test]
fn layout_rejects_invalid_sources_and_uses_the_selected_width() {
    let t = Trial::new("layout-width");
    let shape = "record Shape:\n  x:u8\n  y:usize\npub fn run() -> u32:\n  return 1\n";
    let layout = |target: &str, ok| {
        t.run(
            LASER,
            &[
                "query",
                "layout",
                "shape.lsrk",
                "Shape",
                "--target",
                target,
                "--json",
            ],
            ok,
        )
    };
    t.write("shape.lsrk", &shape.replace("return 1", "return missing()"));
    let invalid = layout("wasm32", false);
    assert!(!invalid.contains("\"size\""), "{invalid}");
    t.write("shape.lsrk", shape);
    for (target, bytes) in [
        ("wasm32", 4),
        (
            if usize::BITS == 64 {
                "native64"
            } else {
                "native32"
            },
            std::mem::size_of::<usize>(),
        ),
    ] {
        let log = layout(target, true);
        for s in [
            "\"stage\":\"source-ir\"".to_string(),
            format!("\"target\":\"{target}"),
            format!("\"size\":{},\"align\":{bytes}", bytes * 2),
            format!("\"name\":\"y\",\"offset\":{bytes}"),
        ] {
            assert!(log.contains(&s), "{log}");
        }
    }
    t.run(
        LASER,
        &[
            "query",
            "layout",
            "shape.lsrk",
            "Shape",
            "--target=wasm32",
            "--target=wasm32",
        ],
        false,
    );
}

#[test]
fn query_revision_tracks_uncommitted_provider_edits_and_reversal() {
    let t = Trial::new("layout-graph");
    let provider = "pub record Pair:\n  x:u32\n  y:u32\npub fn next(x:u32) -> u32:\n  certify no_alloc\n  return x+%1\n";
    t.write(
        "app.lsrk",
        "from \"types.lsrk\" import Pair, next\npub fn run(a:Pair) -> u32:\n  return next(a.x)\n",
    );
    let query = |kind: &str, name: &str, ok| {
        t.run(
            LASER,
            &["query", kind, "--target=wasm32", "app.lsrk", name, "--json"],
            ok,
        )
    };
    let both = |ok| [query("layout", "Pair", ok), query("effects", "run", ok)];
    t.write("types.lsrk", provider);
    let first = both(true);
    assert!(first[1].contains("K_NO_ALLOC"), "{first:?}");
    t.write("types.lsrk", &provider.replace("+%1", "+%2"));
    for (old, new) in first.iter().zip(both(true)) {
        assert_ne!(old, &new);
    }
    t.write(
        "types.lsrk",
        &provider.replace("x:u32\n  y:u32", "y:u32\n  x:u32"),
    );
    assert!(both(true)[0].contains("\"name\":\"x\",\"offset\":4"));
    t.write("types.lsrk", &provider.replace("x+%1", "missing()"));
    both(false);
    t.write("types.lsrk", provider);
    assert_eq!(first, both(true));
}
