use std::{fs, process::Command};

const SAMPLE: &str = "// αβγ
fn append(edit data: Arena[u32], value: u32) -> bool:
  facets no_gc
  if value>0:
    return data.push(value)
  return false

fn longer(edit data: Arena[u32], value: u32) -> bool:
  facets no_gc
  return append(edit data: data, value: value)

pub fn process(edit data: Arena[u32], value: u32) -> bool:
  facets no_gc
  certify no_alloc
  if value>1: return longer(edit data: data, value: value)
  return append(edit data: data, value: value)
";

#[test]
fn explain_shortest_chain_at_original_k_statement() {
    let root = std::env::temp_dir().join(format!("laser-query-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let query = |cmd: &[&str], code: i32| {
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&root)
            .args(cmd)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{cmd:?} {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    for source in [
        SAMPLE.to_owned(),
        SAMPLE.replace('\n', "\r\n").replace("  ", "\t"),
    ] {
        fs::write(root.join("x.lsrk"), &source).unwrap();
        let start = source.find("return data.push").unwrap();
        let end = start + "return data.push(value)".len();
        for text in [
            query(&["query", "effects", "x.lsrk", "process"], 0),
            query(&["verify", "x.lsrk"], 1),
        ] {
            assert!(
                text.contains(r#""path":["process","append","Arena.push"]"#),
                "{text}"
            );
            assert!(
                text.contains(&format!(r#""span":[{start},{end}]"#)),
                "{text}"
            );
            assert!(text.contains(r#""parent_line":4"#));
        }
        let facts = query(&["query", "facts", "x.lsrk:5"], 0);
        assert!(facts.contains("value in [1,"), "{facts}");
    }
    fs::write(
        root.join("o.lsrk"),
        include_str!("../../../examples/scroll_owner.lsrk"),
    )
    .unwrap();
    let trace = query(&["query", "effects", "o.lsrk", "test_live_stores"], 0);
    assert!(
        trace.contains(r#""expansion":"owner""#) && !trace.contains(r#""declaration_line":null"#),
        "{trace}"
    );
    let trace = query(&["query", "effects", "o.lsrk", "Store.request"], 0);
    assert!(
        trace.contains(r#""path":["Store.request","Arena.push"]"#),
        "{trace}"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unknown_provider_and_tail_calls_cannot_hide_allocations() {
    for call in [
        "tailcall other()",
        "tailcall provider()",
        "let x: u32 = provider()\n  return x",
    ] {
        let source = format!(
            "fn other() -> u32
{{
  var a: Arena[u32] = arena_new(0)
  return a.len
}}
pub fn run() -> u32
  certify: no_alloc
{{
  {call}
}}
"
        );
        let mut m = laser_ir::elaborate_source("opaque", &source);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let report = laser_verify::verify_module(&mut m);
        assert!(
            !report.certify_ok && !report.functions[1].certified_no_alloc,
            "{call}"
        );
    }
}

// @ref LLP 0035#single-lookup-and-typed-results — each counter update needs
// its own proof. An allocation-free result alone does not establish no_trap.
#[test]
fn release_plans_prove_all_three_updates_and_fail_without_the_guards() {
    let source = include_str!("../../../examples/fragment_refs.lsrk");
    let scratch = Scratch::new("release");
    let root = &scratch.0;
    let checker = laser_verify::find_lean_check_bin()
        .expect("release plan proofs require laser-lean-check")
        .canonicalize()
        .unwrap();
    let run = |command: &str| {
        Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(root)
            .env("LASER_LEAN_CHECK", &checker)
            .env("LASER_CACHE_DIR", root.join("cache"))
            .args([command, "refs.lsrk", "--lean", "--json"])
            .output()
            .unwrap()
    };
    let path = root.join("refs.lsrk");
    fs::write(&path, source).unwrap();
    let out = run("verify");
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains(r#""lean_approved_sites":3,"lean_total_sites":3"#),
        "{text}"
    );
    for hit in [false, true] {
        let out = run("build");
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(text.contains(&format!(r#""cache_hit":{hit}"#)), "{text}");
        assert!(
            text.contains(r#""checks_elided":3,"checks_emitted":0"#),
            "{text}"
        );
    }
    for (guard, replacement, name) in [
        ("if refs.count>=4294967295: return false", "", "try_acquire"),
        ("if refs.count>1:", "if refs.count>=0:", "plan_release"),
        (
            "if refs.count==0 or (deferred and not refs.queued):",
            "if deferred and not refs.queued:",
            "plan_finish",
        ),
    ] {
        assert_eq!(source.matches(guard).count(), 1);
        fs::write(&path, source.replace(guard, replacement)).unwrap();
        let out = run("verify");
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(
            text.contains(&format!("{name} failed certify no_trap")),
            "{text}"
        );
        let out = run("build");
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("certify gate failed"),
            "{out:?}"
        );
    }
}

// @ref LLP 0034.002#certified-k-in-programs — changing the entry or the body
// must not reuse a success, even for a private helper with no callers.
#[test]
fn certified_programs_check_private_claims_and_keep_entry_guards() {
    let scratch = Scratch::new("native");
    let root = &scratch.0;
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let source = "fn dec(n: u32) -> u32:
  facets no_gc
  certify no_alloc, no_trap
  requires n>0
  return n-1
pub fn main(n: u32) -> u32:
  facets no_gc
  return dec(n:)
";
    let build = |src: &str, lean: &std::path::Path, ok: bool| {
        fs::write(root.join("a.lsrk"), src).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&root)
            .env("LASER_LEAN_CHECK", lean)
            .env("TSC", "absent")
            .env("LASER_IBEX_SDK", "absent")
            .args(["build", "a.lsrk", "--exe", "a", "--release", "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{out:?}");
        assert_eq!(root.join("a").exists(), ok);
        String::from_utf8(out.stdout).unwrap()
    };
    let entry = source
        .split_once("pub fn main")
        .unwrap()
        .0
        .replace("fn dec", "pub fn main");
    for input in [source, entry.as_str()] {
        let msg = build(input, &checker, true);
        assert!(msg.contains("\"ibex\":false"), "{msg}");
        let exe = root.join("a");
        let valid = Command::new(&exe).arg("8").output().unwrap();
        assert!(
            valid.status.success() && valid.stdout == b"7\n",
            "{valid:?}"
        );
        let invalid = Command::new(&exe).arg("0").output().unwrap();
        assert!(
            !invalid.status.success()
                && String::from_utf8_lossy(&invalid.stderr).contains("Native(4)"),
            "{invalid:?}"
        );
        fs::remove_file(exe).unwrap();
    }
    // Build checks the explicit effects. Source postcondition proofs are
    // requested with verify/audit and never advertised by the launcher.
    let no_proof = entry.replace("return n-1", "ensures result==n\n  return n-1");
    let msg = build(&no_proof, &checker, true);
    assert!(
        !msg.contains("ensures") && !msg.contains("postconditions"),
        "{msg}"
    );
    fs::remove_file(root.join("a")).unwrap();
    let missing = root.join("absent");
    assert!(build(source, &missing, false).contains("laser-lean-check"));
    let unguarded = source.replace("  requires n>0\n", "");
    assert!(build(&unguarded, &checker, false).contains("no_trap"));
    let extra = format!("{SAMPLE}\npub fn main() -> u32:\n  facets no_gc\n  return 0\n");
    assert!(build(&extra, &checker, false).contains("no_alloc"));
    assert!(build(&source.replace("n>0", "n<0"), &checker, false).contains("LSR4002"));
    build("pub fn main() -> u32:\n  return 1\n", &missing, true);
}

struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new(label: &str) -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("laser-{label}-{}-{nonce}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn k_verdict_requires_every_goal_of_each_source_postcondition() {
    let scratch = Scratch::new("contracts");
    let file = scratch.0.join("dec.lsrk");
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    for (post, body, want) in [
        ("result==n-1", "return n-1", "Proved"),
        ("result==n-1", "return n", "Unproved"),
        ("result==n-1", "if n==3: return n\n  return n-1", "Unproved"),
        ("result==n-1\n  ensures result<n", "return n-1", "Proved"),
        ("result==n-1\n  ensures result==n", "return n-1", "Unproved"),
        ("result<n and result%2==0", "return n-1", "Unsupported"),
        ("n+1==n+1", "return n-1", "Unproved"),
        ("2*(n+1)==2*(n+1)", "return n-1", "Unsupported"),
        ("result<n and result==n", "return n-1", "Unproved"),
        ("result<n and result==n-1", "return n-1", "Proved"),
        ("result<n", "if n==3: return 0\n  return n-1", "Proved"),
        ("result<n", "if n==3: return n\n  return n-1", "Unproved"),
        ("result<n", "if n==3: return 0\n  return n", "Unproved"),
    ] {
        let src = format!("pub fn dec(n: u32) -> u32:\n  facets no_gc\n  certify no_trap, no_alloc\n  requires n>0\n  ensures {post}\n  {body}\n");
        fs::write(&file, &src).unwrap();
        let ok = want == "Proved";
        let clause = post.lines().count();
        for cmd in ["verify", "audit"] {
            for json in [true, false] {
                let mut c = Command::new(env!("CARGO_BIN_EXE_laser"));
                c.args([cmd, file.to_str().unwrap(), "--lean"])
                    .env("LASER_LEAN_CHECK", &checker);
                if json {
                    c.arg("--json");
                }
                let out = c.output().unwrap();
                let msg = String::from_utf8(out.stdout).unwrap();
                assert_eq!(
                    out.status.code(),
                    Some(i32::from(!ok)),
                    "{src} {msg} {:?}",
                    out.stderr
                );
                if json {
                    assert!(
                        msg.contains(&format!(r#""ok":{ok}"#))
                            && msg.contains(r#""certify_ok":true"#),
                        "{msg}"
                    );
                    assert!(
                        msg.contains(&format!(r#""postconditions_ok":{ok}"#)),
                        "{msg}"
                    );
                    assert!(
                        msg.contains(&format!(r#""clause":{clause},"status":"{want}""#)),
                        "{msg}"
                    );
                } else {
                    assert!(msg.contains(&format!("ensures #{clause}: {want}")), "{msg}");
                    if !ok {
                        assert!(!msg.contains("PROVED"), "{msg}");
                    }
                }
            }
        }
    }
}

#[test]
fn imported_postcondition_cannot_discharge_unsigned_subtraction() {
    let scratch = Scratch::new("provider");
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    fs::write(
        scratch.0.join("dep.lsr"),
        "pub fn wrong() -> u32
  facets: no_gc
  certify: no_trap
  ensures: result > 0
{
  return 0
}
",
    )
    .unwrap();
    let entry = "use dep.{wrong}
pub fn caller() -> u32
  facets: no_gc
  certify: no_trap
{
  let n: u32 = wrong()
  return n-1
}
";
    fs::write(scratch.0.join("entry.lsr"), entry).unwrap();
    for cmd in ["verify", "audit"] {
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&scratch.0)
            .env("LASER_LEAN_CHECK", &checker)
            .args([cmd, "entry.lsr", "--lean", "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let msg = String::from_utf8(out.stdout).unwrap();
        assert!(msg.contains(r#""certify_ok":false"#), "{msg}");
        assert!(
            msg.contains(r#""module":"dep","fn":"wrong","clause":1,"status":"Unproved""#),
            "{msg}"
        );
    }
}

#[test]
fn a_k_use_line_must_never_select_a_sibling_beam_entry() {
    let scratch = Scratch::new("identity");
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    fs::write(
        scratch.0.join("entry.lsr"),
        "pub fn unrelated() -> u32\n{\n  return 42\n}\n",
    )
    .unwrap();
    fs::write(
        scratch.0.join("entry.lsrk"),
        "use dep.{wrong}\npub fn caller() -> u32:\n  return wrong()\n",
    )
    .unwrap();
    for cmd in ["verify", "audit", "check", "build"] {
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&scratch.0)
            .env("LASER_LEAN_CHECK", &checker)
            .args([cmd, "entry.lsrk"])
            .output()
            .unwrap();
        assert!(!out.status.success(), "{cmd}: {out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("K line 1"),
            "{cmd}: {out:?}"
        );
    }
}

#[test]
fn unsupported_or_overflowing_requires_cannot_be_erased_at_calls() {
    let scratch = Scratch::new("requires");
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    for (req, assume, ok) in [
        ("n%2==0", "", false),
        ("n>=0 and n%2==0", "", false),
        ("n+1==n+1", "", false),
        ("n+1==n+1", "  requires n<4294967295\n", true),
        ("n>0", "  requires n>0\n", true),
    ] {
        let src = format!(
            "fn need(n: u32) -> u32:
  facets no_gc
  requires {req}
  return n
pub fn main(n: u32) -> u32:
  facets no_gc
  certify no_trap
{assume}  return need(n:)
"
        );
        fs::write(scratch.0.join("entry.lsrk"), &src).unwrap();
        for args in [
            vec!["verify", "entry.lsrk", "--lean", "--json"],
            vec!["audit", "entry.lsrk", "--lean", "--json"],
            vec!["build", "entry.lsrk", "--lean", "--json"],
            vec![
                "build",
                "entry.lsrk",
                "--exe",
                "launcher",
                "--release",
                "--json",
            ],
        ] {
            let out = Command::new(env!("CARGO_BIN_EXE_laser"))
                .current_dir(&scratch.0)
                .env("LASER_LEAN_CHECK", &checker)
                .env("LASER_CACHE_DIR", scratch.0.join("cache"))
                .args(&args)
                .output()
                .unwrap();
            assert_eq!(
                out.status.code(),
                Some(i32::from(!ok)),
                "{src} {args:?} {out:?}"
            );
            if !ok {
                assert!(
                    String::from_utf8_lossy(&out.stdout).contains("no_trap")
                        || String::from_utf8_lossy(&out.stderr).contains("no_trap"),
                    "{args:?} {out:?}"
                );
            }
        }
        let exe = scratch.0.join("launcher");
        assert_eq!(exe.exists(), ok);
        if ok {
            fs::remove_file(exe).unwrap();
        }
    }
}

// @ref LLP 0034.007#source-contract-verdicts — a clean helper certificate
// should justify callers' accesses, including a direct nested result.
#[test]
fn scalar_contracts_compose_across_two_calls_but_stale_hints_fail_closed() {
    let scratch = Scratch::new("compose");
    let root = &scratch.0;
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let source = "fn dec(n: u32) -> u32:
  facets no_gc
  requires n>0
  ensures result==n-1
  return n-1
fn step(count: u32) -> u32:
  facets no_gc
  requires count>0
  ensures result<count
  return dec(n: count)
@export_abi
pub fn read(bytes: Slice[u8]) -> u32:
  facets no_gc
  certify no_alloc, no_trap, bounds_eliminated
  requires bytes.len>0
  return as_u32(bytes[step(count: bytes.len)])
";
    let run = |src: &str, cmd: &str, ok: bool| {
        fs::write(root.join("access.lsrk"), src).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(root)
            .args([cmd, "access.lsrk", "--lean", "--json"])
            .env("LASER_LEAN_CHECK", &checker)
            .env("LASER_DUMP_LSRW", root.join("proof.lsrw"))
            .env("LASER_CACHE_DIR", root.join("cache"))
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(i32::from(!ok)),
            "{cmd} {src} {out:?}"
        );
        String::from_utf8(out.stdout).unwrap()
    };
    let msg = run(source, "verify", true);
    assert!(
        msg.contains(r#""lean_approved_sites":4,"lean_total_sites":4"#)
            && msg.contains(r#""repair_queue":[]"#)
            && msg.contains(r#""errors":0"#),
        "{msg}"
    );
    // Keep the caller's original witness while changing the callee to
    // return the length itself. Lean must revoke the dependent access.
    let proof = fs::read_to_string(root.join("proof.lsrw")).unwrap();
    let forged = proof.replacen(
        "(ret (bin 0 sub (var 0 u32) (lit 1 u32) u32))",
        "(ret (bin 0 sub (var 0 u32) (lit 0 u32) u32))",
        1,
    );
    assert_ne!(proof, forged);
    let path = root.join("edited.lsrw");
    fs::write(&path, forged).unwrap();
    let mask = laser_verify::run_lean_check(&checker, &path, 4, None).unwrap();
    assert_eq!(mask.fn_masks[0].approved_sites, [0]);
    assert!(!mask.fn_masks[0].certified_ens.contains(&0));
    assert!(!mask.fn_masks[2].approved_sites.contains(&3));
    for hit in [false, true] {
        let build = run(source, "build", true);
        assert!(
            build.contains(&format!(r#""cache_hit":{hit}"#))
                && build.contains(r#""checks_emitted":0"#),
            "{build}"
        );
    }
    // A fresh compilation can preserve the unrelated call obligations.
    // A forged witness above deliberately fails its entire required cut.
    let msg = run(&source.replace("return n-1", "return n-0"), "verify", false);
    assert!(msg.contains(r#""lean_approved_sites":3,"lean_total_sites":4"#), "{msg}");
    let mixed = format!("{source}pub fn unrelated(x: u32) -> u32:\n  facets no_gc\n  certify no_trap\n  return x-1\n");
    for cmd in ["verify", "audit"] {
        let msg = run(&mixed, cmd, false);
        assert!(msg.contains(r#""certification_errors":["access.unrelated failed certify no_trap"]"#), "{msg}");
        assert!(!msg.contains(r#""kind":"bounds_check""#), "{msg}");
    }
    for bad in [
        source.replace("return n-1", "return n"),
        source.replace("return n-1", "if n==1: return n\n  return n-1"),
        source.replace("result<count", "result<count and result%2==0"),
        source.replace("  requires bytes.len>0\n", ""),
    ] {
        let msg = run(&bad, "verify", false);
        assert!(msg.contains(r#""certify_ok":false"#), "{msg}");
        run(&bad, "audit", false);
        run(&bad, "build", false);
    }
}

#[test]
fn call_result_hints_respect_parameter_identity_and_mutation() {
    let scratch = Scratch::new("result-hints");
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let run = |source: &str, ok: bool| {
        fs::write(scratch.0.join("case.lsrk"), source).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&scratch.0)
            .env("LASER_LEAN_CHECK", &checker)
            .args(["verify", "case.lsrk", "--lean", "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(i32::from(!ok)), "{source} {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let src = "fn next(n: u32) -> u32:
  facets no_gc
  requires n<4294967295
  ensures n+1==n+1
  ensures result==n+1
  return n+1
pub fn caller(first: u32, second: u32) -> u32:
  facets no_gc
  certify no_trap
  requires second<4294967295
  ensures result==second
  let count=next(n: second)
  return count-1
";
    run(src, true);
    let msg = run(&src.replace("result==second", "result==first"), false);
    assert!(
        msg.contains(r#""certify_ok":true"#) && msg.contains(r#""postconditions_ok":false"#),
        "{msg}"
    );
    // A helper's guarantee cannot hide the caller's missing guard.
    let msg = run(
        "fn identity(n: u32) -> u32:
  facets no_gc
  requires n>0
  ensures result>0
  return n
pub fn caller(n: u32) -> u32:
  facets no_gc
  certify no_trap
  let v=identity(n:)
  return v-1
",
        false,
    );
    assert!(msg.contains(r#""lean_approved_sites":0,"lean_total_sites":2"#), "{msg}");
    let msg = run(
        "fn replace(edit x: u32) -> u32:
  facets no_gc
  ensures result==x
  x=0
  return 0
pub fn caller(n: u32) -> u32:
  facets no_gc
  certify no_trap
  requires n>0
  var i=n
  let v=replace(edit x: i)
  return v-1
",
        false,
    );
    assert!(msg.contains("failed certify no_trap"), "{msg}");
}

// @ref LLP 0034.007#guarded-record-reads — the first two guards exercise
// real reuse even in the negative cases. The third read must observe edits.
#[test]
fn guarded_field_facts_end_at_a_possible_write() {
    let dir = Scratch::new("guarded-fields");
    let checker = laser_verify::find_lean_check_bin().unwrap().canonicalize().unwrap();
    let run = |change: &str, read: &str, valid: bool| {
        let source = format!("record Counts:
  n: u32
  high: u32
fn clear(edit c: Counts) -> bool:
  facets no_gc
  c.n=0
  return true
pub fn subtract(edit c: Counts, other: Counts, flag: bool) -> u32:
  facets no_gc, fuel
  certify no_trap
  if c.n==0: return 100
  if c.n>20: return 200
  let first=c.n-1
  {change}
  return {read}-1
");
        fs::write(dir.0.join("case.lsrk"), &source).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir.0)
            .env("LASER_LEAN_CHECK", &checker)
            .args(["verify", "case.lsrk", "--lean", "--json"])
            .output().unwrap();
        let text = String::from_utf8(result.stdout).unwrap();
        assert_eq!(result.status.code(), Some(i32::from(!valid)), "{source} {text} {:?}", result.stderr);
        if !valid {
            let start = source.rfind("return ").unwrap();
            assert!(text.contains("LEAN_UNTRACKED_FIELD")
                && text.contains(&format!("field `{read}`"))
                && text.contains(&format!(r#""span":[{start},{}]"#, source.len()-1))
                && text.contains("subtract failed certify no_trap"), "{source} {text}");
        }
    };
    run("", "c.n", true);
    run("if flag: return c.n-1", "c.n", true);
    run("c.n=0\n  if c.n==0: return 100", "c.n", true);
    for change in [
        "c.n=0",
        "if flag: c.n=0",
        "if flag:\n    c.n=0\n    if c.n>20: return c.n-1",
        "if flag:\n    let ok=clear(edit c:)",
        "let ok=clear(edit c:)",
        "c=Counts(n: 0, high: 1)",
        "for i in 0..<1:\n    c.n=0",
    ] {
        run(change, "c.n", false);
    }
    run("", "c.high", false);
    run("", "other.n", false);
}

#[test]
fn field_snapshots_are_iteration_local_and_do_not_evict_user_values() {
    let dir = Scratch::new("field-budget");
    let run = |cmd: &str, src: &str, expected: i32| {
        fs::write(dir.0.join("case.lsrk"), src).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir.0)
            .env("LASER_CACHE_DIR", dir.0.join("cache"))
            .env("LASER_LEAN_CHECK", laser_verify::find_lean_check_bin().unwrap().canonicalize().unwrap())
            .args([cmd, "case.lsrk", "--json"])
            .output().unwrap();
        assert_eq!(output.status.code(), Some(expected), "{src} {output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    let text = run("test", "record Counter:
  n: u32
pub fn test_again() -> bool:
  facets no_gc, fuel
  var c=Counter(n: 1)
  for i in 0..<2:
    if c.n==0: return i==1
    c.n=c.n-1
  return false
", 0);
    assert!(text.contains(r#""passed":1"#), "{text}");

    let source = |n| {
        let locals: String = (0..n).map(|i| format!("  let x{i}: u32=1\n")).collect();
        format!("record Counter:
  n: u32
pub fn dec(a: Counter, b: Counter) -> u32:
  facets no_gc
  certify no_trap
{locals}  if a.n!=a.n: return 0
  if b.n==0: return 0
  return b.n-1
")
    };
    run("verify", &source(31), 0);
    let text = run("verify", &source(32), 1);
    assert!(text.contains("no free proof slot for `snapshot(b.n)`"), "{text}");
    // With one spare slot, b.low was the first independently guarded
    // arithmetic input even though a.high appeared earlier as a peer.
    let locals: String = (0..30).map(|i| format!("  let x{i}: u32=1\n")).collect();
    let crowded = format!("record Span:
  low: u32
  high: u32
pub fn dec(a: Span, b: Span) -> u32:
  facets no_gc
  certify no_trap
{locals}  if a.low>=a.high: return 0
  if b.low==0: return 0
  if a.high==0: return 0
  let safe=a.high-1
  return b.low-1
");
    let text = run("verify", &crowded, 1);
    assert!(text.contains("no free proof slot for `snapshot(a.high)`"), "{text}");
    assert!(!text.contains("no free proof slot for `snapshot(b.low)`"), "{text}");
    run("verify", &crowded.replace("  let x0: u32=1", ""), 0);
}

// @ref LLP 0034.002#flat-values — the same typed range should survive a
// module swap, including when a K caller imports the script using it.
#[test]
#[ignore = "requires a matching Ibex3 SDK, tsc and Lean checker"]
fn records_migrate_between_native_and_script_implementations() {
    use std::io::Write;
    use std::process::Stdio;
    let tmp = Scratch::new("script-ranges");
    let examples =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/script_ranges");
    for name in ["app.lsrk", "main.ts", "kernel.lsrk"] {
        fs::copy(examples.join(name), tmp.0.join(name)).unwrap();
    }
    let run = |entry: &str, success: bool| {
        let mut proc = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&tmp.0)
            .args(["run", entry, "--", "--lines", "1", "6", "101"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        proc.stdin
            .take()
            .unwrap()
            .write_all(b"abcdefg\neeeeee\ne\n")
            .unwrap();
        let out = proc.wait_with_output().unwrap();
        assert_eq!(out.status.success(), success, "{entry} {out:?}");
        if success {
            assert_eq!(out.stdout, b"5\n2\n0\n");
        } else {
            assert!(out.stdout.is_empty());
            assert!(
                String::from_utf8_lossy(&out.stderr).contains("Type"),
                "{out:?}"
            );
        }
    };
    run("kernel.lsrk", true);
    run("main.ts", true);
    run("app.lsrk", true);
    let script = tmp.0.join("main.ts");
    let good = fs::read_to_string(&script).unwrap();
    fs::write(
        &script,
        good.replace(
            "return find_byte(data, window, needle);",
            "return find_byte(data, { start: -1, end: window.end }, needle);",
        ),
    )
    .unwrap();
    run("app.lsrk", false);
    fs::write(&script, good).unwrap();
    fs::remove_file(tmp.0.join("kernel.lsrk")).unwrap();
    fs::copy(
        examples.join("typescript/kernel.ts"),
        tmp.0.join("kernel.ts"),
    )
    .unwrap();
    run("main.ts", true);
    run("app.lsrk", true);
}

#[test]
fn k_queries_use_source_names_and_preserve_distinct_facts() {
    let dir = Scratch::new("query-names");
    let run = |args: &[&str], code: i32| {
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir.0)
            .arg("query")
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?} {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let owner = include_str!("../../../examples/release_queue.lsrk");
    fs::write(dir.0.join("queue.lsrk"), owner).unwrap();
    let checks = run(&["checks", "queue.lsrk", "Pending.take"], 0);
    let effects = run(&["effects", "queue.lsrk", "Pending.take"], 0);
    let revision = laser_sunfish::blake3_hex(owner.as_bytes());
    for text in [&checks, &effects] {
        assert!(
            text.contains(&format!(r#""revision":"{revision}""#)),
            "{text}"
        );
        assert!(text.contains(r#""fn":"Pending.take""#), "{text}");
    }
    run(&["checks", "queue.lsrk", "Pending.missing"], 1);
    let n = owner
        .lines()
        .position(|s| s.contains("return unlink("))
        .unwrap()
        + 1;
    let facts = run(&["facts", &format!("queue.lsrk:{n}")], 0);
    assert!(facts.contains(r#""fn":"Pending.take""#), "{facts}");

    let sample = "pub fn f(n: u32) -> u32:\n\tif n>0: return n-1\n\treturn 0\n";
    fs::write(dir.0.join("if.lsrk"), sample).unwrap();
    let facts = run(&["facts", "if.lsrk:2"], 0);
    assert!(
        facts.contains("n in [0,") && facts.contains("n in [1,"),
        "{facts}"
    );
    run(&["facts", "if.lsrk:typo"], 2);
}

#[test]
fn k_queries_identify_a_missing_range_guard_without_changing_the_verdict() {
    let dir = Scratch::new("query-range");
    let path = dir.0.join("range.lsrk");
    let source = include_str!("../../../examples/script_ranges/kernel.lsrk");
    let run = |args: &[&str], code: i32| {
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir.0)
            .env(
                "LASER_LEAN_CHECK",
                laser_verify::find_lean_check_bin()
                    .unwrap()
                    .canonicalize()
                    .unwrap(),
            )
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?} {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let query = ["query", "checks", "range.lsrk", "find_byte", "--json"];
    let verify = ["verify", "range.lsrk", "--lean", "--json"];
    fs::write(&path, source).unwrap();
    let facts = run(&["query", "facts", "range.lsrk:17", "--json"], 0);
    assert_eq!(facts.matches(r#""fn":"find_byte""#).count(), 1, "{facts}");
    assert!(run(&query, 0).contains(r#""first_residual":null"#));
    assert!(run(&verify, 0).contains(r#""lean_approved_sites":3"#));

    let missing = source.replace("\tif window.end>data.len: return miss\n", "");
    for text in [
        missing.clone(),
        format!("// λ\n{missing}").replace('\n', "\r\n"),
    ] {
        fs::write(&path, &text).unwrap();
        let start = text.find("if as_u32(").unwrap();
        let end = start + text[start..].lines().next().unwrap().len();
        let parent = text[..start].bytes().filter(|b| *b == b'\n').count();
        let checks = run(&query, 0);
        assert!(
            checks.contains(&format!(r#""span":[{start},{end}]"#)),
            "{checks}"
        );
        assert!(
            checks.contains(&format!(r#""parent_line":{parent}"#)),
            "{checks}"
        );
        for answer in [checks, run(&query[..4], 0), run(&verify, 1)] {
            assert!(answer.contains("window.end <= data.len"), "{answer}");
            assert!(answer.contains("data[i]"), "{answer}");
        }
    }
    // A snapshot of an editable input is not a stable caller-side bound.
    let mutable = missing.split("pub fn main").next().unwrap()
        .replace("window: TextRange", "edit window: TextRange");
    fs::write(&path, mutable).unwrap();
    let checks = run(&query, 0);
    assert!(checks.contains("bounds_check"), "{checks}");
    assert!(!checks.contains("window.end <= data.len"), "{checks}");
    for other in ["data[needle]", "data[i+1]"] {
        fs::write(&path, missing.replace("data[i]", other)).unwrap();
        let checks = run(&query, 0);
        assert!(
            checks.contains("bounds_check") || checks.contains("arith_overflow"),
            "{checks}"
        );
        assert!(!checks.contains("window.end <= data.len"), "{checks}");
        assert!(!run(&verify, 1).contains("window.end <= data.len"));
    }
}

#[test]
fn k_queries_flag_reparenting_and_report_partial_matches() {
    let dir = Scratch::new("query-parents");
    let compare = |old: &str, new: &str, code: i32| {
        fs::write(dir.0.join("a.lsrk"), old).unwrap();
        fs::write(dir.0.join("b.lsrk"), new).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir.0)
            .args(["query", "parents", "a.lsrk", "b.lsrk", "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let queue = include_str!("../../../examples/release_queue.lsrk");
    let shifted = queue.replace("\t\tends.last=index", "\t\t\tends.last=index");
    let line = |fragment: &str| 1 + queue.lines().position(|s| s.contains(fragment)).unwrap();
    let write = line("ends.last=index");
    let method = line("fn append(");
    let otherwise = line("var tail=") - 1;
    let result = compare(queue, &shifted, 0);
    assert!(result.contains(&format!(r#""changes":[{{"old_line":{write},"new_line":{write},"old_parent":{method},"new_parent":{otherwise}}}]"#)), "{result}");
    let spaced = format!("// ☀\n\n{queue}")
        .replace('\t', "  ")
        .replace('\n', "\r\n");
    let result = compare(queue, &spaced, 0);
    assert!(
        result.contains(r#""unmatched_old":0,"unmatched_new":0,"unresolved":0,"changes":[]"#),
        "{result}"
    );
    let changed = "fn f(n: u32) -> u32:\n  if n>0:\n    return 1\n  return 0\n";
    let other = changed.replace("n>0", "n>1");
    let result = compare(changed, &other, 0);
    assert!(
        result.contains(r#""unmatched_old":1,"unmatched_new":1,"unresolved":1,"changes":[]"#),
        "{result}"
    );
    let duplicate = other.replace("return 0", "return 1");
    let result = compare(changed, &duplicate, 0);
    assert!(
        result.contains(r#""matched":1,"unmatched_old":3,"unmatched_new":3"#),
        "{result}"
    );
    compare(queue, "fn bad():\n    return true\n", 2);
}

// @ref LLP 0034.007#arena-loop-bounds — the hint must never waive a
// cutpoint failure or establish a bound after an edit.
#[test]
fn k_points_out_editable_counted_bounds_without_trusting_them() {
    let dir = Scratch::new("counted-arena");
    let verify = |text: &str, code: i32| {
        fs::write(dir.0.join("tokens.lsrk"), text).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir.0)
            .env(
                "LASER_LEAN_CHECK",
                laser_verify::find_lean_check_bin()
                    .unwrap()
                    .canonicalize()
                    .unwrap(),
            )
            .args(["verify", "tokens.lsrk", "--lean", "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let source = include_str!("../../../examples/break_tokens.lsrk");
    let direct = source.replace(
        "let count=tokens.len\n\tfor i in 0..<count:",
        "for i in 0..<tokens.len:",
    );
    let hint = "passes edit tokens to link.";
    let msg = verify(&direct, 1);
    assert!(msg.contains("LEAN_CUTPOINT_FAIL"));
    assert_eq!(msg.matches(hint).count(), 1);
    assert!(msg.contains("let count=tokens.len"));
    assert!(msg.contains("if the arena can shrink"));
    assert!(!verify(source, 0).contains(hint));

    let shrinking = "fn shrink(edit tokens: Arena[u32]) -> bool:
  facets no_gc
  return tokens.pop()

pub fn walk(edit tokens: Arena[u32]) -> u32:
  facets no_gc, fuel
  certify no_trap
  let count=tokens.len
  var n: u32=0
  for i in 0..<count:
    let removed=shrink(edit tokens:)
    n=tokens.at(i)
  return n
";
    let msg = verify(shrinking, 1);
    assert!(msg.contains("bounds_check"));
    assert!(!msg.contains("Try binding let"));
}

// @ref LLP 0034.007#paired-field-guards — test the same plans that run in
// the layout adapter, and mutations that would trap at an endpoint.
#[test]
fn paired_counts_prove_updates_but_not_a_weaker_guard() {
    let source = include_str!("../../../examples/fragment_counts.lsrk");
    let dir = Scratch::new("paired-counts");
    let checker = laser_verify::find_lean_check_bin().unwrap().canonicalize().unwrap();
    let verify = |program: &str, expected| {
        fs::write(dir.0.join("counts.lsrk"), program).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir.0)
            .env("LASER_CACHE_DIR", dir.0.join("cache"))
            .env("LASER_LEAN_CHECK", &checker)
            .args(["verify", "counts.lsrk", "--lean", "--json"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(expected), "{program} {result:?}");
        String::from_utf8(result.stdout).unwrap()
    };
    let json = verify(source, 0);
    assert!(json.contains(r#""lean_approved_sites":5,"lean_total_sites":5"#), "{json}");
    for (guard, weaker, name) in [
        ("refs.tickets>=refs.count", "refs.tickets>refs.count", "assign"),
        ("refs.count<=refs.tickets", "refs.count<refs.tickets", "release"),
        ("refs.tickets>refs.count or refs.tickets==0", "refs.tickets==0", "finish"),
        ("refs.tickets>refs.count or refs.tickets==0", "refs.tickets>refs.count", "finish"),
    ] {
        assert_eq!(source.matches(guard).count(), 1);
        let result = verify(&source.replace(guard, weaker), 1);
        assert!(result.contains(&format!("{name} failed certify no_trap")), "{result}");
    }
    let conditional = source.replace(
        "refs.tickets>refs.count or refs.tickets==0",
        "refs.tickets==0 or refs.tickets>refs.count",
    );
    let message = verify(&conditional, 1);
    assert!(message.contains("field `refs.count`"), "{message}");
    assert!(message.contains("compare the fields first"), "{message}");
    assert!(message.contains("safely run in either order"), "{message}");
    let edited = "record Range:
  n: u32
  limit: u32
pub fn increment(edit r: Range, flag: bool) -> u32:
  facets no_gc
  certify no_trap
  if r.limit<=r.n: return 0
  let first=r.n+1
  if flag: r.n=4294967295
  return r.n+1
";
    assert!(verify(edited, 1).contains("increment failed certify no_trap"));
    verify(&edited.replace("if flag: r.n=4294967295", "if flag: return first"), 0);
}

// @ref LLP 0035.001#borrowed-rows — the imported signature must select the
// same read-only view as a local helper, with access restored on return.
#[test]
fn import_lends_an_editable_slice_for_one_read() {
    let scratch = Scratch::new("slice-reborrow");
    let dir = &scratch.0;
    let provider = "pub fn read(in rows: Slice[u32]) -> u32
  facets: no_gc
  requires: rows.len > 0
{
  return rows.at(0)
}
";
    let entry = "use reader.{read}
@export_abi
pub fn consume(inout rows: MutSlice[u32]) -> u32
  facets: no_gc
{
  let n: u32 = read(rows: rows)
  rows.set(0, n + 1)
  return n
}
";
    fs::write(dir.join("reader.lsr"), provider).unwrap();
    let build = |src: &str| {
        fs::write(dir.join("consumer.lsr"), src).unwrap();
        Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(dir)
            .env("LASER_CACHE_DIR", dir.join("cache"))
            .env(
                "LASER_LEAN_CHECK",
                laser_verify::find_lean_check_bin()
                    .unwrap()
                    .canonicalize()
                    .unwrap(),
            )
            .args(["build", "consumer.lsr", "--release", "--lean", "--json"])
            .args(["--emit-abi", ".", "--static-lib", "./libborrow.a"])
            .output()
            .unwrap()
    };
    for hits in [0, 2] {
        let out = build(entry);
        assert!(out.status.success(), "{out:?}");
        let result = String::from_utf8(out.stdout).unwrap();
        assert!(
            result.contains(&format!(r#""modules":2,"cache_hits":{hits}"#)),
            "{result}"
        );
    }
    fs::write(
        dir.join("test.c"),
        r#"#include "consumer.h"
int main(void) {
    uint32_t x = 41, out = 0;
    if (laser_consume((LaserMutSliceU32){&x, 0}, &out) != LASER_TRAP_CONTRACT || x != 41) return 1;
    if (laser_consume((LaserMutSliceU32){&x, 1}, &out) != LASER_OK || out != 41 || x != 42) return 2;
    return 0;
}
"#,
    )
    .unwrap();
    let cc = Command::new("clang")
        .current_dir(dir)
        .args(["-std=c11", "test.c", "libborrow.a", "-o", "test-borrow"])
        .output()
        .unwrap();
    assert!(cc.status.success(), "{cc:?}");
    assert!(Command::new(dir.join("test-borrow"))
        .status()
        .unwrap()
        .success());

    let out = build(&entry.replace("inout rows: MutSlice", "in rows: Slice"));
    assert_eq!(out.status.code(), Some(1), "{out:?}");

    let msg = String::from_utf8_lossy(&out.stderr);
    assert!(msg.contains("LSR1003") && msg.contains("read-only"), "{out:?}");

    let overlap = provider
        .replace("Slice[u32])", "Slice[u32], inout dst: MutSlice[u32])")
        .replace(
            "  return rows.at(0)",
            "  dst.set(0, 13)\n  return rows.at(0)",
        );
    fs::write(dir.join("reader.lsr"), overlap).unwrap();
    let out = build(&entry.replace("read(rows: rows)", "read(rows: rows, dst: rows)"));
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("aliasing conflict"),
        "{out:?}"
    );
}

// @ref LLP 0035.002#checked-strides — preserve every independent check when
// scaling an index. A proved product cannot excuse a bad operand or access.
#[test]
fn checked_strides_require_both_bounds_and_safe_children() {
    let dir = Scratch::new("strides");
    let checker = laser_verify::find_lean_check_bin().unwrap().canonicalize().unwrap();
    let verify = |program: &str, expected| {
        fs::write(dir.0.join("step.lsrk"), program).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir.0)
            .env("LASER_CACHE_DIR", dir.0.join("cache"))
            .env("LASER_LEAN_CHECK", &checker)
            .args(["verify", "step.lsrk", "--lean", "--json"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(expected), "{program} {result:?}");
        let json = String::from_utf8(result.stdout).unwrap();
        if expected == 1 {
            assert!(json.contains("failed certify no_trap"), "{json}");
        }
        json
    };
    let src = include_str!("../../../examples/fragment_batch.lsrk");
    let json = verify(src, 0);
    assert!(json.contains(r#""lean_approved_sites":69,"lean_total_sites":69"#), "{json}");
    // @ref LLP 0035#one-row-completion — neither short path may rely on a partial row.
    for (guard, short) in [("rows.len==3:", "rows.len==2:"), ("rows.len==6 and", "rows.len==5 and")] {
        let (helpers, settle) = src.split_once("pub fn settle").unwrap();
        let weakened = settle.replacen(guard, short, 1);
        assert_ne!(weakened, settle);
        assert!(verify(&format!("{helpers}pub fn settle{weakened}"), 1).contains("bounds_check"));
    }
    let weaker = src.replacen("if at>last: break", "if at>rows.len: break", 1);
    assert!(verify(&weaker, 1).contains("bounds_check"));
    for (ty, body, expected) in [
        ("u32", "if x>1431655765: return 0\n  return x*3", 0),
        ("u32", "if x>1431655765: return 0\n  return 3*x", 0),
        ("u32", "if x>1431655766: return 0\n  return 3*x", 1),
        ("u64", "if x>6148914691236517205: return 0\n  return x*3", 0),
        ("u64", "if x>6148914691236517206: return 0\n  return x*3", 1),
        ("i32", "if x<0: return 0\n  if x>715827882: return 0\n  return x*3", 0),
        ("i32", "if x>715827882: return 0\n  return x*3", 1),
        ("u32", "if x>5: return 0\n  var i=x\n  i=y\n  return i*3", 1),
        ("u32", "return x*0", 0),
        ("u32", "return 0*(x+1-1)", 1),
        ("u32", "return x*y", 1),
        ("u32", "return x*%3", 0),
        ("u32", "return (x*%3)+1", 1),
    ] {
        let source = format!(
            "pub fn step(x: {ty}, y: {ty}) -> {ty}:\n  facets no_gc\n  certify no_trap\n  {body}\n"
        );
        verify(&source, expected);
    }
    // @ref LLP 0035.002#complete-rows — division drops the trailing words.
    // A kernel may independently choose to reject that remainder.
    let rows = "pub fn scan(rows, other: Slice[u32]) -> u32:
  facets no_gc, fuel
  certify no_trap, no_alloc
  let n=rows.len/3
  for i in 0..<n:
    let at=i*3
    if rows[at]!=1 or rows[at+1]!=1: return i
    if rows[at+2]==0: return i
  return n
";
    verify(rows, 0);
    verify(&rows.replace("let n=", "if rows.len%3!=0: return 0\n  let n="), 0);
    for (from, to) in [
        ("at+2", "at+3"), ("rows.len", "other.len"), ("/3", "/2"),
        ("i*3", "i*4"), ("i*3", "i*%4"), ("i*3", "(i+1)*3"),
        ("let n=rows.len/3", "var n=rows.len/3\n  if other.len>0: n=other.len"),
        ("let at=i*3", "var at=i*3\n    if other.len>0: at=rows.len"),
    ] {
        assert!(verify(&rows.replace(from, to), 1).contains("bounds_check"));
    }
    let cleared = rows.replace("rows, other: Slice", "edit rows: Arena")
        .replace("let at=", "rows.clear()\n    let at=");
    assert!(verify(&cleared, 1).contains("bounds_check"));
    let slots = rows.replace("rows, other: Slice[u32]", "rows: Slice[u32], edit next: FixedArray[u32, 6]")
        .replace("let n=", "if rows.len>18: return 0\n  let n=")
        .replace("let at=i*3", "let at=i*3\n    next[i]=rows[at]");
    verify(&slots, 0);
    assert!(verify(&slots.replace(">18", ">21"), 1).contains("bounds_check"));
}

// @ref LLP 0034.007#short-circuit-guards — facts from earlier tests must
// be sufficient for each load, and must expire at an intervening edit.
#[test]
fn indexed_conditions_preserve_only_live_bounds() {
    let scratch = Scratch::new("condition");
    let checker = laser_verify::find_lean_check_bin().unwrap().canonicalize().unwrap();
    let verify = |src: &str, pass: bool| {
        fs::write(scratch.0.join("condition.lsrk"), src).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&scratch.0)
            .env("LASER_CACHE_DIR", scratch.0.join("cache"))
            .env("LASER_LEAN_CHECK", &checker)
            .args(["verify", "condition.lsrk", "--lean", "--json"])
            .output()
            .unwrap();
        let json = String::from_utf8(result.stdout).unwrap();
        assert_eq!(result.status.code(), Some(if pass { 0 } else { 1 }), "{json}");
        if pass {
            assert!(json.contains(r#""lean_approved_sites":11,"lean_total_sites":11"#), "{json}");
        } else {
            assert!(json.contains("failed certify no_trap") && json.contains("bounds_check"), "{json}");
        }
    };
    let src = "pub fn read(rows: Slice[u32], i: u32) -> u32:
	facets no_gc
	certify no_trap, no_alloc
	if i<rows.len and rows[i]!=0: return rows[i]
	return 7

pub fn pair(rows: Slice[u32], i, j: u32) -> bool:
	facets no_gc
	certify no_trap, no_alloc
	return i<rows.len and j<rows.len and rows[i]==rows[j]

pub fn empty(rows: Slice[u32]) -> bool:
	facets no_gc
	certify no_trap, no_alloc
	return rows.len==0 or rows[0]==0

pub fn branch(rows: Slice[u32], i: u32) -> u32:
	facets no_gc
	certify no_trap, no_alloc
	if i<rows.len and rows[i]!=0:
		return 3
	else:
		return 4

pub fn refused(rows: Slice[u32], i: u32) -> u32:
	facets no_gc
	certify no_trap, no_alloc
	if i>=rows.len or rows[i]==0: return 9
	return rows[i]

pub fn nested(rows: Slice[u32], i, j: u32) -> u32:
	facets no_gc
	certify no_trap, no_alloc
	if ((i<rows.len and rows[i]!=0) and (j<rows.len and rows[j]!=0)):
		return rows[i]
	return 1
";
    verify(src, true);
    for (guard, weaker) in [
        ("i<rows.len and rows[i]!=0:", "i<=rows.len and rows[i]!=0:"),
        ("j<rows.len and rows[i]", "j<=rows.len and rows[i]"),
        ("rows.len==0 or", "rows.len==1 or"),
        ("i>=rows.len or", "i>rows.len or"),
        ("i<rows.len and rows[i]!=0", "rows[i]!=0 and i<rows.len"),
        ("j<rows.len and rows[j]", "i<rows.len and rows[j]"),
    ] {
        let bad = src.replacen(guard, weaker, 1);
        assert_ne!(bad, src);
        verify(&bad, false);
    }
    verify("fn shrink(edit rows: Arena[u32]) -> bool:
  facets no_gc
  rows.clear()
  return true

pub fn read(edit rows: Arena[u32], i: u32) -> u32:
  facets no_gc
  certify no_trap
  if i<rows.len and shrink(edit rows:) and rows[i]!=0: return rows[i]
  return 1
", false);
    verify(src, true);
}

#[test]
fn skipped_read_and_edit_operands_never_run() {
    let scratch = Scratch::new("edit-guard");
    let program = "fn tick(edit n: u32, test: bool) -> bool:
  facets no_gc
  n=n+1
  return test

fn work(edit n: u32, rows: Arena[u32], i: u32) -> u32:
  facets no_gc
  if i<rows.len and tick(edit n:, test: true) and rows[i]==5:
    return 3
  if i>=rows.len or tick(edit n:, test: false) or rows[i]==9: return 4
  return 5

pub fn test_calls() -> bool:
  facets no_gc
  var rows: Arena[u32]=arena_new(0)
  var n: u32=0
  if work(edit n:, rows:, i: 0)!=4: return false
  if n!=0: return false
  if not rows.push(5): return false
  if not rows.push(9): return false
  if not rows.push(7): return false
  if work(edit n:, rows:, i: 0)!=3: return false
  if n!=1: return false
  if work(edit n:, rows:, i: 1)!=4: return false
  if n!=3: return false
  if work(edit n:, rows:, i: 2)!=5: return false
  return n==5
";
    fs::write(scratch.0.join("order.lsrk"), program).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_laser"))
        .current_dir(&scratch.0)
        .args(["test", "order.lsrk"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

// @ref LLP 0034.007#short-circuit-guards — the shared expression
// lowering also handles a nested call and a repeated Beam condition.
#[test]
fn lifted_reads_and_calls_stay_on_their_execution_path() {
    let scratch = Scratch::new("logical-args");
    for (file, source) in [
        ("argument.lsrk", "fn keep(ok: bool) -> bool:
  facets no_gc
  return ok

pub fn test_argument() -> bool:
  facets no_gc
  var rows: Arena[u32]=arena_new(0)
  return keep(ok: rows.len==0 or rows[0]==13)
"),
        ("loop.lsr", "fn keep(in b: bool) -> bool
  facets: no_gc
{
  return b
}
fn inc(inout n: u32) -> bool
  facets: no_gc
{
  n = n + 1
  return true
}
pub fn test_loop() -> bool
  facets: no_gc, fuel
{
  var n: u32 = 0
  var i: u32 = 0
  while (i < 3) && inc(inout n: n) {
    i = i + 1
    if i > 3 { return false }
    continue
  }
  if n != 3 { return false }
  let short = keep(b: true || inc(inout n: n))
  let skip = keep(b: false && inc(inout n: n))
  return short && !skip && (n == 3)
}
"),
    ] {
        fs::write(scratch.0.join(file), source).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&scratch.0)
            .args(["test", file])
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
    }
}

// @ref LLP 0034.002#checking-mixed-programs — selecting the executable
// frontend must neither change library checks nor need a native linker.
#[test]
fn check_routes_programs_and_keeps_machine_readable_errors() {
    let dir = Scratch::new("check-program");
    let check = |args: &[&str], ok: bool| {
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir.0)
            .env("TSC", dir.0.join("missing"))
            .env("LASER_IBEX_SDK", dir.0.join("absent"))
            .env("PATH", &dir.0)
            .arg("check")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(text.contains(&format!("\"ok\":{ok}")), "{text}");
        text
    };
    let src = "pub fn score(x: u32) -> u32:\n\treturn x\n";
    fs::write(dir.0.join("a.lsrk"), src).unwrap();
    let lib = check(&["a.lsrk", "--json"], true);
    assert!(lib.contains("\"checks_total\"") && !lib.contains("program_frontend"));
    let exe = check(&["--json", "a.lsrk", "--entry", "score"], true);
    assert!(exe.contains("program_frontend") && exe.contains("\"ibex\":false"));
    let bad = check(&["a.lsrk", "--entry", "missing", "--json"], false);
    assert!(bad.contains("missing public K entry"));
    let script = "from \"policy.ts\" import act\npub fn main() -> u32:\n\treturn act()\n";
    fs::write(dir.0.join("app.lsrk"), script).unwrap();
    fs::write(dir.0.join("policy.ts"), "export function act(): number { return 1; }").unwrap();
    for name in ["app.lsrk", "policy.ts"] {
        let err = check(&[name, "--json"], false);
        assert!(err.contains("running tsc") && err.contains("\"diagnostics\""), "{err}");
    }
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 3);
}
