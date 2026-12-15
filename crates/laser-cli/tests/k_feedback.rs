//! @ref LLP 0037.001#revised-trial — use the real checker and profile.
use std::{fs, process::Command};

const SERIES: &str = "fn intact(n: u32) -> u32:
  return n

@export_abi
fn write(edit dst: Slice[u64]) -> u32:
  facets no_gc, fuel
  certify no_alloc, no_trap, bounds_eliminated
  var n: u32=0
  for j in 0..<dst.len+n:
    dst[n]=as_u64(j)
    n+=1
  return n
";

#[test]
fn report_proof_and_profile_failures_separately() {
    let dir = std::env::temp_dir().join(format!("laser-feedback-{}", std::process::id()));
    let lean = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let abi = dir.join("abi");
    fs::create_dir_all(&abi).unwrap();
    let run = |source: &str, args: &[&str], ok: bool| {
        fs::write(dir.join("member.lsrk"), source).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir)
            .env("LASER_CACHE_DIR", dir.join("cache"))
            .env("LASER_LEAN_CHECK", &lean)
            .args(args)
            .args(["member.lsrk", "--lean", "--json"])
            .output()
            .unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        assert_eq!(out.status.success(), ok, "{args:?} {stderr} {stdout}");
        if args[0] == "build" && !ok {
            assert!(stdout.is_empty());
            assert_eq!(out.status.code(), Some(1));
            assert_eq!(fs::read_dir(&abi).unwrap().count(), 1);
            assert_eq!(fs::read(abi.join("member.c")).unwrap(), b"previous");
            return stderr;
        }
        stdout
    };
    let build = [
        "build",
        "--release",
        "--prefix-output",
        "write",
        "--emit-abi",
        "abi",
    ];
    fs::write(abi.join("member.c"), "previous").unwrap();
    // This mutable end now verifies. Its unchecked additions and writes
    // still prevent certifying the function. Fill the proof pack to test
    // the separate, genuine cutpoint failure on the same expression.
    let text = run(SERIES, &build, false);
    assert!(!text.contains("cutpoint") && text.contains("failed certify no_trap"), "{text}");
    let extra = (0..35).map(|i| format!("  let pad{i}: u32={i}\n")).collect::<String>();
    let crowded = SERIES.replace("  var n", &(extra + "  var n"));
    let text = run(&crowded, &build, false);
    assert!(text.starts_with("native K build: Lean certification failed\nmember.write (function 1), declared on K line 5: Lean cutpoint check failed"),"{text}");
    assert_eq!(text.matches("blocked by this function").count(), 2);
    assert!(!text.contains("intact"));
    let only = crowded.split_once("@export_abi").unwrap().1;
    let text = run(&format!("@export_abi{only}"), &build, false);
    assert!(
        text.contains("write (function 0), declared on K line 2"),
        "{text}"
    );
    for cmd in ["verify", "audit"] {
        let text = run(&crowded, &[cmd], false);
        assert!(text.contains(r#""certification_errors":["member.write failed certify bounds_eliminated","member.write failed certify no_trap","member.function 1 failed Lean cutpoint check"]"#),"{text}");
        assert!(text.contains(
            r#""fn":"write","fn_id":1,"kind":"cutpoint","claim":null,"k_declaration_line":5"#
        ));
        assert_eq!(text.matches(r#""blocked_by_cutpoint":true"#).count(), 2);
    }
    // The same read is valid on an initialized slice and invalid on spare storage.
    let source = "@export_abi\nfn write(edit dst: Slice[u64]) -> u32:\n  facets no_gc, fuel\n  certify no_alloc\n  // λ\n\n  if dst.len==0: return 0\n  dst[0]=dst[0]\n  return 1\n";
    assert!(run(source, &["verify"], true).contains(r#""certification_details":[]"#));
    for expr in ["dst[0]=dst[0]", "dst[0]+=1"] {
        let text = run(&source.replace("dst[0]=dst[0]", expr), &build, false);
        assert!(
            text.contains("member, K line 8: --prefix-output profile restriction"),
            "{text}"
        );
        assert!(text.contains("write-only") && text.contains("uninitialized"));
    }
    let valid = source.replace("dst[0]=dst[0]", "dst[0]=1");
    let bad = valid.replace("  certify no_alloc\n", "");
    assert!(run(&bad, &build, false).contains("K line 2"));
    let owner = "owner Stream:\n  n: u32=0\n  fn pass(input: Slice[u32]) -> u32:\n    certify no_trap\n    return input[n]\n\nfn client(x: Slice[u32]) -> u32:\n  var h: Stream=Stream()\n  return h.pass(input: x)\n";
    let text = run(owner, &["verify"], false);
    assert!(
        text.contains(r#""display_name":"Stream.pass""#)
            && text.contains(r#""k_declaration_line":null"#)
    );
    let text = run(
        owner,
        &[
            "build",
            "--release",
            "--owner",
            "Stream",
            "--emit-abi",
            "abi",
        ],
        false,
    );
    assert!(text.contains("member.Stream.pass (function 0)"), "{text}");
    assert!(!text.contains("K line") && !text.contains("__ko"));
    let good = SERIES.replace(", no_trap, bounds_eliminated", "").replace(
        "for j in 0..<dst.len+n:",
        "let limit=dst.len+n\n  for j in 0..<limit:",
    );
    assert!(run(&good, &build, true).contains("trusted_output"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn callee_effects_follow_identity_and_invalid_masks_fail_closed() {
    use laser_verify::{LeanCheckMask, LeanFnMask, apply_lean_mask_fail_closed, contracts::*};
    let src = "fn leaf(x: u32) -> u32:\n  return x+1\n\nfn caller(x: u32) -> u32:\n  certify no_trap\n  return leaf(x:)\n";
    let beam = laser_syntax::compact::lower(src).unwrap();
    let mut m = laser_ir::elaborate_source("pair", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let mut mask = LeanCheckMask {
        fn_masks: m
            .functions
            .iter()
            .map(|f| LeanFnMask {
                fn_id: f.id.0,
                cutpoints_ok: true,
                approved_sites: vec![],
                certified_ens: vec![],
            })
            .collect(),
        total_sites: laser_verify::build_module_lsrw(&m, "pair", "claims").1,
        approved_sites: 0,
    };
    apply_lean_mask_fail_closed(&mut m, &mask).unwrap();
    let expected = ["caller failed certify no_trap"];
    assert_eq!(strict_certification_errors(&m, &mask), expected);
    m.functions.reverse();
    apply_lean_mask_fail_closed(&mut m, &mask).unwrap();
    assert_eq!(strict_certification_errors(&m, &mask), expected);
    mask.fn_masks[0].fn_id = 999;
    assert!(apply_lean_mask_fail_closed(&mut m, &mask).is_err());
    mask.fn_masks.pop();
    assert!(apply_lean_mask_fail_closed(&mut m, &mask).is_err());
    assert!(strict_failures(&m, &mask).contains(&CertificationFailure::Incomplete));
}

// @ref LLP 0039.001#after-implementation — a site count and a cached
// object cannot supply this build with a mapped result verdict.
#[test]
fn standalone_labels_follow_the_invocation() {
    let dir = std::env::temp_dir().join(format!("laser-labels-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let build = |source: &str, flags: &[&str], ok| {
        fs::write(dir.join("item.lsrk"), source).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir)
            .env("LASER_CACHE_DIR", dir.join("cache"))
            .env("LASER_LEAN_CHECK", &checker)
            .args(["build", "item.lsrk", "--emit-abi", "out"])
            .args(flags)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let json = ["--json", "--lean"];
    let roots = include_str!("../../../examples/island_roots.lsrk");
    let source = roots.replace("return dst.len", "return 0");
    let cold = build(&source, &json, true);
    assert!(cold.contains(r#""output_writes":"completed""#));
    assert!(
        cold.contains(r#""clause":1,"source":"ensures result==dst.len","status":"NotEvaluated""#)
    );
    let header = || fs::read_to_string(dir.join("out/item.h")).unwrap();
    assert!(header().contains("1/1 CheckIr sites approved by Lean"));
    let warm = build(
        &source.replace("result==dst.len", "result == dst.len // comment"),
        &json,
        true,
    );
    assert!(
        warm.contains(r#""cache_hit":true"#)
            && warm.contains(r#""source":"ensures result == dst.len""#),
        "{warm}"
    );
    assert!(!warm.contains("comment") && !warm.contains("Proved"));
    let old = header();
    let bad = source
        .replace("certify no_alloc", "certify no_alloc, no_trap")
        .replace("return 0", "return 1/dst.len");
    assert!(build(&bad, &json, false).is_empty());
    assert_eq!(header(), old);

    let helper =
        "fn helper(n: u32) -> u32:\n  ensures result==n\n  ensures result%2==0\n  return n\n";
    let no_claim = "@export_abi\nfn value() -> u32:\n  return 0\n";
    let private = build(&format!("{helper}{no_claim}"), &json, true);
    assert!(private.contains(r#""fn":"helper","export_abi":false"#));
    assert!(
        private.contains(r#""clause":2,"source":"ensures result%2==0","status":"NotEvaluated""#)
    );
    assert!(private.contains(r#""lean_ensures":[]"#));
    assert!(header().contains("no sites") && !header().contains("0/0"));
    assert!(build(no_claim, &[], true).contains("no ensures requested"));
    let fallback = build(roots, &["--json", "--tier1-only"], true);
    assert!(fallback.contains("UNVERIFIED") && fallback.contains(r#""residual_sites":null"#));
    assert!(header().contains("UNVERIFIED --tier1-only"));

    // Existing exit policy ignores failed writes, including partial publication.
    fs::remove_file(dir.join("out/item.h")).unwrap();
    fs::create_dir(dir.join("out/item.h")).unwrap();
    assert!(build(roots, &json, true).contains(r#""output_writes":"incomplete""#));
    fs::remove_dir_all(dir).unwrap();
}

// @ref LLP 0038.007#entry-diagnostics — an argument error is visible
// even if every verification site succeeded. Keep both calls on one row.
#[test]
fn named_argument_diagnostics_survive_verification() {
    let dir = std::env::temp_dir().join(format!("laser-entry-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let src = "// λ before the row\nfn pick(a, b: u32) -> u32:\n  return a\n\nfn test(n: u32) -> u32:\n  return pick(n,n)&pick(n,n)\n";
    let path = dir.join("names.lsrk");
    let run = |mode: &str, text: &str, ok: bool| {
        fs::write(&path, text).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_laser"))
            .args(["verify", mode, "--json"])
            .arg(&path)
            .env("LASER_CACHE_DIR", dir.join("cache"))
            .env(
                "LASER_LEAN_CHECK",
                laser_verify::find_lean_check_bin().unwrap(),
            )
            .output()
            .unwrap();
        let out = String::from_utf8(result.stdout).unwrap();
        assert_eq!(ok, result.status.success(), "{out}");
        out
    };
    for mode in ["--tier1-only", "--lean"] {
        let bad = run(mode, src, false);
        let (_, entry) = bad.split_once("\"entry_diagnostics\":[").unwrap();
        assert_eq!(entry.matches("\"code\":\"LSR0108\"").count(), 4, "{entry}");
        let position = format!(
            "\"span\":[{},{}]",
            src.find("return pick").unwrap(),
            src.len() - 1
        );
        assert_eq!(entry.matches(&position).count(), 4, "{entry}");
        assert_eq!(entry.matches("\"source\":\"k\"").count(), 4);
        assert_eq!(entry.matches("missing `a:`").count(), 2);
        assert_eq!(entry.matches("missing `b:`").count(), 2);
        let good = run(mode, &src.replace("pick(n,n)", "pick(a: n, b: n)"), true);
        assert!(good.contains("\"entry_diagnostics\":[]"));
    }
    fs::remove_dir_all(dir).unwrap();
}
