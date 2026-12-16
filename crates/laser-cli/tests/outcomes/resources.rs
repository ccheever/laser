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

// @ref LLP 0043.044.000#source-of-each-finding — retain the shortest
// path while explaining repeated causes and incomplete traversal.
#[test]
fn effects_show_all_memory_sites_and_stop_at_the_interface() {
    let t = Trial::new("effect-sites");
    t.write(
        "entry.lsrk",
        r#"from "dep.lsrk" import value
pub fn run(x:u32) -> u32:
  var list: Arena[u32]=arena_new(0)
  if not list.push(x): return 0
  if not list.push(x): return 0
  return value(list.len)
"#,
    );
    let query = || {
        t.run(
            LASER,
            &["query", "effects", "entry.lsrk", "run", "--json"],
            true,
        )
    };
    let provider = "pub fn value(x:u32) -> u32:\n  return x\n";
    t.write("dep.lsrk", provider);
    let first = query();
    assert_eq!(
        first.matches("\"operation\":\"Arena.push\"").count(),
        2,
        "{first}"
    );
    for item in [
        r#""path":["run","Arena.new"]"#,
        "possible_release",
        "unbounded_import",
        "dep.value",
        r#""truncated":true"#,
    ] {
        assert!(first.contains(item), "{first}");
    }
    t.write(
        "dep.lsrk",
        &provider.replace("  return", "  certify no_alloc\n  return"),
    );
    let second = query();
    assert!(
        second.contains("\"truncated\":false") && !second.contains("unbounded_import"),
        "{second}"
    );
    t.write("dep.lsrk", provider);
    assert_eq!(first, query());
    t.write("entry.lsrk", "from \"dep.lsrk\" import value\npub fn run(x:u32) -> u32:\n  let y=value(x)\n  var list: Arena[u32]=arena_new(0)\n  return y+%list.len\n");
    let import_first = query();
    assert!(
        import_first.contains(r#""path":["run","dep.value"]"#),
        "{import_first}"
    );
    t.write(
        "release.lsrk",
        "fn pop(edit a:Arena[u32]) -> bool:\n  return a.pop()\n",
    );
    let release = t.run(
        LASER,
        &["query", "effects", "release.lsrk", "pop", "--json"],
        true,
    );
    assert!(
        release.contains("K_NO_ALLOC") && release.contains("Arena.pop"),
        "{release}"
    );
}

#[test]
fn caller_storage_avoids_the_reported_growth_site() {
    let t = Trial::new("growth-repair");
    t.write(
        "cap.lsrk",
        "pub fn put(edit a:Arena[u32], x:u32) -> bool:\n  return a.push(x)\n",
    );
    let report = || {
        t.run(
            LASER,
            &["query", "effects", "cap.lsrk", "put", "--json"],
            true,
        )
    };
    assert!(report().contains("caller-supplied slice"));
    t.write("cap.lsrk","pub fn put(edit a:Slice[u32], x:u32) -> bool:\n  certify no_alloc\n  if a.len==0: return false\n  a[0]=x\n  return true\n");
    assert!(report().contains("K_NO_ALLOC"));
    t.run(LASER, &["verify", "cap.lsrk"], true);
}

#[test]
fn recursion_visits_each_body_once() {
    let t = Trial::new("effects-cycle");
    t.write("cycle.lsrk","fn recur(x:u32) -> u32:\n  if x==0: return 0\n  var a:Arena[u32]=arena_new(0)\n  if not a.push(x): return 0\n  return recur(x-1)\n");
    let report = t.run(
        LASER,
        &["query", "effects", "cycle.lsrk", "recur", "--json"],
        true,
    );
    for op in ["Arena.new", "Arena.push"] {
        assert_eq!(
            report.matches(&format!(r#""operation":"{op}""#)).count(),
            1,
            "{report}"
        );
    }
}

// @ref LLP 0043.044.002#warm-follow-up — the trial is opt-in only and
// leaves the ordinary warm path independent of lock metadata.
#[test]
fn sharing_native_work_is_explicit_and_falls_back_on_io_errors() {
    let t = Trial::new("share-native");
    let cache = t.0.join("objects");
    let dir = cache.join("object-work");
    let build = |opt: &str, hit: bool| {
        let out = std::process::Command::new(LASER)
            .env("LASER_CACHE_DIR", &cache)
            .env("LASER_SHARE_NATIVE_BUILD", opt)
            .env(
                "LASER_LEAN_CHECK",
                laser_verify::find_lean_check_bin()
                    .unwrap()
                    .canonicalize()
                    .unwrap(),
            )
            .current_dir(&t.0)
            .args(["build", "item.lsrk", "--lean", "--release", "--json"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains(&format!("\"cache_hit\":{hit},")),
            "{out:?}"
        );
    };
    let item = |n| {
        t.write(
            "item.lsrk",
            &format!("@export_abi\npub fn add(x:u32) -> u32:\n  return x+{n}\n"),
        )
    };
    item(1);
    build("0", false);
    build("1", true);
    assert!(!dir.exists());
    item(2);
    std::fs::write(&dir, b"unavailable").unwrap();
    build("1", false);
    std::fs::remove_file(&dir).unwrap();
    item(3);
    build("1", false);
    assert!(dir.is_dir());
    build("0", true);
}
