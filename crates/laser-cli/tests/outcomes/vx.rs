//! @ref LLP 0043.043#second-rfc-review — report source-level facts only.
use super::{LASER, Trial};

#[test]
fn local_payload_follows_named_extent_and_binding() {
    let t = Trial::new("payload");
    let src = "const COUNT: u32=128\npub fn fresh(x: u32) -> u32:\n  var scratch: FixedArray[u32, COUNT]=fixed_new()\n  return x\n";
    let query = |ok| {
        t.run(
            LASER,
            &[
                "query",
                "layout",
                "m.lsrk",
                "fresh",
                "--local",
                "scratch",
                "--target=wasm32",
                "--json",
            ],
            ok,
        )
    };
    t.write("m.lsrk", src);
    let first = query(true);
    for expected in [
        r#""target":"wasm32""#,
        r#""loc":"line 3:"#,
        r#""element":"u32""#,
        r#""count":128"#,
        r#""kind":"local_array""#,
        r#""payload_bytes":512"#,
        "Excludes stack frames",
        "simultaneous liveness",
    ] {
        assert!(first.contains(expected), "{first}");
    }
    t.write("m.lsrk", &src.replace("128", "129"));
    assert!(query(true).contains(r#""payload_bytes":516"#));
    t.write("m.lsrk", &format!("\n{src}"));
    assert!(query(true).contains("line 4:"));
    t.write("m.lsrk","fn fresh(x:u32) -> u32:\n  if x==1:\n    var scratch: FixedArray[u32,8]=fixed_new()\n    return scratch[0]\n  else:\n    let scratch=x\n    return scratch\n");
    t.run(LASER, &["check", "m.lsrk"], true);
    assert!(query(false).contains("expected one binding"));
    t.write("m.lsrk", &src.replace("FixedArray[u32", "FixedArray[usize"));
    for target in [
        "--target=wasm32",
        if usize::BITS == 64 {
            "--target=native64"
        } else {
            "--target=native32"
        },
    ] {
        t.run(
            LASER,
            &[
                "query", "layout", "--local", "scratch", "m.lsrk", "fresh", target,
            ],
            false,
        );
    }
    t.run(
        LASER,
        &["query", "layout", "m.lsrk", "fresh", "--local=scratch"],
        false,
    );
    t.write("m.lsrk", src);
    let line = t.run(
        LASER,
        &[
            "query",
            "layout",
            "--local",
            "scratch",
            "m.lsrk",
            "fresh",
            "--target=wasm32",
        ],
        true,
    );
    assert!(line.contains("512 bytes"), "{line}");
    assert!(
        t.run(
            LASER,
            &["query", "layout", "--local=scratch", "m.lsrk", "fresh"],
            true
        )
        .contains("512 bytes")
    );
    for bad in [
        src.replace("128", "0"),
        src.replace("128", "1048577"),
        src.replace("return x", "return missing()"),
        src.replace("scratch", "temp"),
        src.replace(
            "  return x",
            "  if x==0:\n    let scratch=x\n    return scratch\n  return x",
        ),
    ] {
        t.write("m.lsrk", &bad);
        let log = query(false);
        assert!(!log.contains("payload_bytes"), "{log}");
    }
    t.write("m.lsrk", src);
    assert_eq!(query(true), first);
    for extra in [
        &["--local"][..],
        &["--local", "scratch", "--local", "scratch"],
        &["--local", "x"],
    ] {
        let mut command = vec!["query", "layout", "m.lsrk", "fresh"];
        command.extend_from_slice(extra);
        t.run(LASER, &command, false);
    }
    t.run(
        LASER,
        &["query", "effects", "m.lsrk", "fresh", "--local", "scratch"],
        false,
    );
}

#[test]
fn slice_return_hint_uses_the_callers_language() {
    let t = Trial::new("return-hint");
    for (params, body, hint) in [
        ("a: Slice[u8]", "a.take(1)", "data.tail(start).take(length)"),
        ("", "b\"yes\"", "byte literal"),
        ("a: Slice[u8]", "b\"yes\"", "byte literal"),
        ("edit a: Slice[u8]", "a", "caller-supplied"),
    ] {
        t.write(
            "get.lsrk",
            &format!("fn get({params}) -> Slice[u8]:\n  return {body}\n"),
        );
        let k = t.run(LASER, &["check", "get.lsrk"], false);
        assert!(
            k.contains("LSR1002") && k.contains(hint) && !k.contains("`project`"),
            "{k}"
        );
    }
    for (source, reason) in [
        (
            "fn get(project a: Slice[u8]) -> Slice[u8]:\n  return a.take(1)\n",
            "expected parameter",
        ),
        (
            "fn get() -> Slice[u8]:\n  var x: FixedArray[u8,2]=fixed_new()\n  return x.as_slice()\n",
            "caller-supplied",
        ),
    ] {
        t.write("get.lsrk", source);
        let msg = t.run(LASER, &["check", "get.lsrk"], false);
        assert!(msg.contains(reason), "{msg}");
    }
    t.write(
        "get.lsr",
        "fn get(in a: Slice[u8]) -> Slice[u8] { return a }\n",
    );
    let beam = t.run(LASER, &["check", "get.lsr"], false);
    assert!(
        beam.contains("LSR1002") && beam.contains("`project`"),
        "{beam}"
    );
}

#[test]
fn count_range_is_inclusive_and_belongs_only_to_the_builtin() {
    let t = Trial::new("count-range");
    for w in [32, 64] {
        let f = format!(
            "@export_abi\npub fn rank(x: u{w}, a: Slice[u32]) -> u32:\n  if a.len<{}: return 0\n  let i=popcnt{w}(x)\n  return a[i]\n",
            w + 1
        );
        let short = f.replace(&format!("len<{}", w + 1), &format!("len<{w}"));
        let shadow = format!("fn popcnt{w}(x: u{w}) -> u32:\n  return 99\n{f}");
        for (s, remaining) in [(&f, 0), (&short, 1), (&shadow, 1), (&f, 0)] {
            t.write("counts.lsrk", s);
            let log = t.run(
                LASER,
                &[
                    "build",
                    "counts.lsrk",
                    "--release",
                    "--lean",
                    "--target=wasm32",
                    "-o",
                    "count.wasm",
                    "--json",
                ],
                true,
            );
            assert!(
                log.contains(&format!("\"checks_emitted\":{remaining},")),
                "{log}"
            );
        }
    }
}

#[test]
fn joined_diagnostics_preserve_the_beam_provider() {
    let m = laser_ir::elaborate_joined_k(
        "joined",
        "fn local(in x: Slice[u8]) -> Slice[u8] { return x }",
        "fn provider(in x: Slice[u8]) -> Slice[u8] { return x }",
        None,
    );
    let hints: Vec<_> = m
        .diagnostics
        .iter()
        .filter(|d| d.code == "LSR1002")
        .map(|d| d.hint.as_deref().unwrap_or_default())
        .collect();
    assert_eq!(hints.len(), 2, "{hints:?}");
    assert!(
        hints[0].contains("caller") && hints[1].contains("`project`"),
        "{hints:?}"
    );
}

#[test]
fn portable_counts_execute_and_imported_shadows_keep_their_checks() {
    let t = Trial::new("count-exec");
    t.write(
        "bits.lsrk",
        r#"@export_abi
pub fn test_counts() -> bool:
  if popcnt32(0)!=0 or popcnt64(0)!=0: return false
  if popcnt32(0xffffffff)!=32 or popcnt64(0xffffffffffffffff)!=64: return false
  for i in 0..<32:
    if popcnt32(1<<i)!=1: return false
  for i in 0..<64:
    if popcnt64(as_u64(1)<<as_u64(i))!=1: return false
  return true
"#,
    );
    t.run(LASER, &["test", "bits.lsrk", "--json"], true);
    t.write(
        "other.lsrk",
        "pub fn popcnt32(x:u32) -> u32:\n  return 98\n",
    );
    t.write("entry.lsrk","from \"other.lsrk\" import popcnt32\n@export_abi\npub fn rank(x:u32,a:Slice[u32]) -> u32:\n  if a.len<33: return 0\n  let i=popcnt32(x)\n  return a[i]\n");
    let log = t.run(
        LASER,
        &["build", "entry.lsrk", "--lean", "--release", "--json"],
        true,
    );
    assert!(log.contains("\"checks_emitted\":1,"), "{log}");
}
