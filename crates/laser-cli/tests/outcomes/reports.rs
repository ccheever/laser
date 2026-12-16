//! @ref LLP 0041#exact3-correctness-reports — cases from the port at 4c2a6677.
use super::{LASER, Trial};
use std::fs;

#[test]
fn duplicate_declarations_keep_the_first_signature_and_report_both_lines() {
    let t = Trial::new("duplicate");
    for (kind, a, b) in [
        (
            "function",
            "fn pick(x: u32) -> u32:\n  return x",
            "fn pick() -> bool:\n  return true",
        ),
        ("constant", "const KEY: u32=1", "const KEY: u32=2"),
        (
            "type",
            "record Row:\n  key: u32",
            "record Row:\n  value: u64",
        ),
    ] {
        let source = format!("{a}\n{b}\nfn ready() -> bool:\n  return true\n");
        t.write("joined.lsrk", &source);
        let report = t.run(LASER, &["check", "joined.lsrk"], false);
        for msg in [
            "LSR0102",
            &format!("duplicate {kind}"),
            "first declaration",
            "line 1:",
            &format!("line {}:", a.lines().count() + 1),
        ] {
            assert!(report.contains(msg), "{report}");
        }
    }
}

#[test]
fn keyword_members_advance_the_parser() {
    let t = Trial::new("keyword");
    for (kind, body) in [
        ("field", "record Row:\n  out: u32\n"),
        ("variant", "sum State:\n  out\n"),
    ] {
        t.write(
            "member.lsrk",
            &format!("{body}fn ready() -> bool:\n  return true\n"),
        );
        let report = t.run(LASER, &["check", "member.lsrk"], false);
        assert!(
            report.contains("LSR0002") && report.contains(kind) && report.contains("out"),
            "{report}"
        );
    }
}

#[test]
fn refuse_inexact_rust_bindings_but_keep_the_c_export() {
    let t = Trial::new("arena-binding");
    t.build(
        "@export_abi
pub fn refresh(edit rows: Arena[u32], id: u32) -> bool:
  facets no_gc
  return rows.push(id)
@export_abi
pub fn other(x: u64) -> u64:
  return x
",
        true,
    );
    let h = fs::read_to_string(t.0.join("decision.h")).unwrap();
    let rs = fs::read_to_string(t.0.join("decision.rs")).unwrap();
    assert!(h.contains("laser_refresh(LaserArena *"), "{h}");
    assert!(
        !rs.contains("fn laser_refresh(") && !rs.contains("fn refresh("),
        "{rs}"
    );
    assert!(rs.contains("C only") && rs.contains("fn other("), "{rs}");
    t.run(
        "rustc",
        &["--crate-type=lib", "--edition=2024", "decision.rs"],
        true,
    );
}

#[test]
fn a_visibility_only_edit_changes_the_cached_object() {
    let t = Trial::new("visibility");
    let src = "fn value(x: u32) -> u32:\n  facets no_gc\n  return x\n";
    let build = |s: &str| {
        t.write("decision.lsrk", s);
        t.run(
            LASER,
            &[
                "build",
                "decision.lsrk",
                "--release",
                "--target=native64",
                "--lean",
                "--emit-abi",
                ".",
                "--static-lib",
                "./libdecision.a",
            ],
            true,
        )
    };
    build(src);
    let exported = format!("@export_abi\npub {src}");
    build(&exported);
    t.write(
        "call.c",
        "#include \"decision.h\"\nint main(void){uint32_t r;return laser_value(31,&r)||r!=31;}\n",
    );
    t.run("cc", &["-c", "call.c", "-o", "call.o"], true);
    let link = |ok| t.run("cc", &["call.o", "libdecision.a", "-o", "caller"], ok);
    link(true);
    t.run("./caller", &[], true);
    build(src);
    assert!(link(false).contains("laser_value"));
    let cached = build(&exported);
    assert!(cached.contains("CAS HIT"), "{cached}");
    link(true);
    t.run("./caller", &[], true);
}

#[test]
fn round_f32_literals_and_evaluate_boolean_bits_in_all_backends() {
    let t = Trial::new("f32-rounding");
    t.write("floats.lsrk",r#"const ONE: f32=1.0
fn constant(x: f32) -> u32:
  return f32_to_bits((ONE+x)-ONE)
fn literal(x: f32) -> bool:
  return (1.0+x)==1.0
@export_abi
pub fn test_round() -> bool:
  let half=f32_from_bits(0x33800000)
  let above=f32_from_bits(0x33800001)
  if constant(half)!=0 or not literal(half): return false
  if constant(above)!=0x34000000 or literal(above): return false
  let x: f64=1.0
  return x+0.000000059604644775390625!=x
fn bits(a,b: bool) -> bool:
  return (a|b)==(a or b) and (a&b)==(a and b) and (a^b)==(a!=b)
@export_abi
pub fn test_bits() -> bool:
  return bits(a:false,b:false) and bits(a:true,b:false) and bits(a:false,b:true) and bits(a:true,b:true)
"#);
    let log = t.run(LASER, &["test", "floats.lsrk", "--json"], true);
    assert!(log.contains("\"passed\":2"), "{log}");
    t.run(
        LASER,
        &[
            "build",
            "floats.lsrk",
            "--target=wasm32",
            "--release",
            "-o",
            "float.wasm",
        ],
        true,
    );
    t.write("run.cjs",r#"const assert=require('node:assert/strict');
const k=new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync('float.wasm'))).exports;
const p=k.memory.grow(1)*65536;
for(const test of [k.laser_test_round,k.laser_test_bits]){
  new Uint8Array(k.memory.buffer)[p]=0;
  assert.equal(test(p),0);
  assert.equal(new Uint8Array(k.memory.buffer)[p],1);
}"#);
    t.run("node", &["run.cjs"], true);
}

#[test]
fn wasm_checks_optimized_frames_and_checked_u64_products() {
    let t = Trial::new("wasm-arithmetic");
    t.write(
        "probe.lsrk",
        r#"@export_abi
fn frame(i: u32) -> u8:
  var a: FixedArray[u8,65545]=fixed_new()
  a[0]=49
  return a[i]
@export_abi
fn product(a,b: u64) -> u64:
  return a*b
"#,
    );
    let build = |args: &[&str], success| {
        let mut options = vec![
            "build",
            "probe.lsrk",
            "--target=wasm32",
            "--release",
            "--lean",
            "-o",
            "probe.wasm",
        ];
        options.extend_from_slice(args);
        t.run(LASER, &options, success)
    };
    for (args, expected) in [
        (&[][..], "frame-larger-than"),
        (
            &["--wasm-ld-arg", "--no-stack-first"],
            "requires --stack-first",
        ),
        (
            &["--wasm-ld-arg=-zstack-size=131072", "--no-such-flag"],
            "--no-such-flag",
        ),
        (&["--wasm-ld-arg=-zstack-size=131073"], "16 bytes"),
    ] {
        let log = build(args, false);
        assert!(log.contains(expected), "{log}");
        assert!(!t.0.join("probe.wasm").exists());
    }
    t.write(
        "check.cjs",
        r#"const assert=require('node:assert/strict');
const m = new WebAssembly.Module(require('node:fs').readFileSync('probe.wasm'));
assert.deepEqual(WebAssembly.Module.imports(m),[]);
const k=new WebAssembly.Instance(m).exports;
assert.equal(k.__stack_low.value,0);
assert.equal(k.__stack_high.value,Number(process.argv[2]));
const p=k.memory.grow(1)*65536, mem=new DataView(k.memory.buffer);
assert.equal(k.laser_frame(0,p),0);
assert.equal(mem.getUint8(p),49);
const max=(1n<<64n)-1n, half=1n<<32n;
function check(a,b){
  mem.setBigUint64(p,77n,true);
  const ok=a*b<=max;
  assert.equal(k.laser_product(a,b,p), ok ? 0 : 2);
  assert.equal(mem.getBigUint64(p,true),ok ? a*b : 77n);
}
const values=[0n,1n,2n,3n,half-1n,half,half+1n,max/3n,1n<<63n,max];
for(const a of values)for(const b of values)check(a,b);
let n=37n;
for(let i=0;i<1024;i++) {
  n=(n*6364136223846793005n+1n)&max;
  const a=(n>>32n)+1n;
  for(const b of [max/a,max/a+1n]){if(b<=max){check(a,b);check(b,a);}}
}"#,
    );
    for (args, n) in [
        (&["--wasm-ld-arg=-zstack-size=131072"][..], "131072"),
        (
            &["--wasm-ld-arg", "-z", "--wasm-ld-arg", "stack-size=262144"],
            "262144",
        ),
    ] {
        build(args, true);
        t.run("node", &["check.cjs", n], true);
    }
}

// @ref LLP 0044.002#refutations — a prior report never indicates success.
#[test]
fn listing_rejects_unhandled_builds_and_partial_outputs() {
    let t = Trial::new("listing-errors");
    t.write("f.lsrk", "pub fn f(a:u32) -> u32:\n  return a\n");
    t.write(
        "g.lsrk",
        "from \"f.lsrk\" import f\npub fn g(a:u32) -> u32:\n  return f(a:)\n",
    );
    t.write("occupied", "old");
    for arg in [
        "--asm",
        "--exe",
        "--target=wasm32",
        "--dev",
        "--check-asm",
        "--thin-lto",
        "--bad",
        "--emit-object-listing",
        "f.lsrk",
    ] {
        t.run(
            LASER,
            &[
                "build",
                "f.lsrk",
                "--release",
                "--emit-object-listing",
                "details",
                arg,
            ],
            false,
        );
    }
    for args in [
        &["check", "f.lsrk", "--emit-object-listing", "details"][..],
        &[
            "build",
            "g.lsrk",
            "--release",
            "--emit-object-listing",
            "details",
        ],
        &["build", "f.lsrk", "--emit-object-listing", "details"],
        &[
            "build",
            "f.lsrk",
            "--release",
            "--emit-object-listing=details",
        ],
        &[
            "build",
            "f.lsrk",
            "--release",
            "--emit-object-listing",
            "details",
            "--static-lib",
            "./details",
        ],
        &[
            "build",
            "f.lsrk",
            "--release",
            "--emit-object-listing",
            "details",
            "--emit-abi",
            "occupied",
        ],
    ] {
        t.run(LASER, args, false);
        assert!(!t.0.join("details").exists());
    }
    assert_eq!(fs::read_to_string(t.0.join("occupied")).unwrap(), "old");
}

#[test]
fn native_listing_follows_the_archive_across_cache_hits_and_edits() {
    use laser_sunfish::blake3_hex;
    use std::process::Command;
    let t = Trial::new("listing");
    let available = Command::new("llvm-objdump")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    let mut prior = Vec::new();
    for (dir, n, mode) in [
        ("first", 1, "--lean"),
        ("warm", 1, "--lean"),
        ("changed", 2, "--lean"),
        ("tier", 2, "--tier1-only"),
    ] {
        let src = format!("@export_abi\npub fn plus(a:u32) -> u32:\n  return a+%{n}\n");
        t.write("f.lsrk", &src);
        let args = [
            "build",
            "--emit-object-listing",
            dir,
            "f.lsrk",
            "--release",
            mode,
            "--json",
            "--static-lib",
            "./libf.a",
        ];
        let log = t.run(LASER, &args, available);
        let path = t.0.join(dir);
        if !available {
            assert!(log.contains("llvm-objdump"), "{log}");
            assert!(!path.join("report.json").exists());
            return;
        }
        let report = fs::read_to_string(path.join("report.json")).unwrap();
        let object = fs::read(path.join("module.o")).unwrap();
        let listing = fs::read_to_string(path.join("listing.txt")).unwrap();
        for item in [
            "native-object-before-link",
            "-ffp-contract=off",
            "llvm-objdump",
            if mode == "--lean" {
                "lean4"
            } else {
                "tier1-only"
            },
            &blake3_hex(src.as_bytes()),
            &blake3_hex(&object),
            &blake3_hex(listing.as_bytes()),
        ] {
            assert!(report.contains(item), "{report}");
        }
        assert!(listing.contains("laser_plus"));
        let member = blake3_hex(&object);
        let bytes = Command::new("ar")
            .current_dir(&t.0)
            .args(["-p", "libf.a", &member])
            .output()
            .unwrap();
        assert!(bytes.status.success());
        assert_eq!(bytes.stdout, object);
        if dir == "warm" {
            assert!(log.contains(r#""cache_hit":true"#), "{log}");
            assert_eq!(object, prior);
        } else if dir == "changed" {
            assert_ne!(object, prior);
        }
        prior = object;
        let retry = t.run(LASER, &args, false);
        assert!(retry.contains("fresh listing"), "{retry}");
        assert_eq!(
            report,
            fs::read_to_string(path.join("report.json")).unwrap()
        );
    }
}

#[test]
fn escaped_file_stems_and_failure_names() {
    let t = Trial::new("stem");
    let src = "const WORD:Slice[u8]=b\"range\"
pub fn test_word() -> bool:
  let input=b\"other\"
  return not input.eq_at(0,WORD)
pub fn test_small() -> u8:
  return 0
pub fn test_long() -> i64:
  return 0
";
    for path in ["33-test.lsrk", "33_test.lsrk", "a-b.lsrk", "a_b.lsrk"] {
        t.write(path, src);
        t.run(LASER, &["test", path, "--json"], true);
        t.run(
            LASER,
            &[
                "build",
                path,
                "--release",
                "--emit-abi",
                ".",
                "--emit-inline-header",
                "inline.h",
            ],
            true,
        );
        t.run(
            "cc",
            &[
                "-std=c11",
                "-Werror",
                "-x",
                "c",
                "-fsyntax-only",
                "inline.h",
            ],
            true,
        );
        let hdr = path.replace(".lsrk", ".h");
        t.run(
            "cc",
            &["-std=c11", "-Werror", "-x", "c", "-fsyntax-only", &hdr],
            true,
        );
    }
    let guard = |stem: &str| {
        fs::read_to_string(t.0.join(format!("{stem}.h")))
            .unwrap()
            .lines()
            .find(|x| x.starts_with("#ifndef "))
            .unwrap()
            .to_owned()
    };
    assert_ne!(guard("a-b"), guard("a_b"));
    assert_ne!(guard("33-test"), guard("33_test"));
    let bad = "pub fn test_false() -> bool:\n  return false\npub fn test_big() -> u64:\n  return 18446744073709551615\n";
    t.write("fails.lsrk", &format!("{src}{bad}"));
    let log = t.run(LASER, &["test", "fails.lsrk", "--json"], false);
    t.write("report.json", &log);
    t.write(
        "parse.cjs",
        r#"
const a=require("node:assert/strict"), report=require("./report.json")
a.equal(report.passed,3)
a.deepEqual(report.failures.map(item=>item.test),["test_false","test_big"])
for(const arm of ["native-o3","native-asan-ubsan"]){
  a.equal(report.failures[0][arm],"test_false 0 0")
  a.equal(report.failures[1][arm],"test_big 0 18446744073709551615")
}
a.equal(report.failures[1].pilot,"Ok(18446744073709551615)")
"#,
    );
    t.run("node", &["parse.cjs"], true);
}

// @ref LLP 0043#compiler-identity-during-the-port — run outside the compiler tree.
#[test]
fn version_and_generated_banners_share_the_build_revision() {
    let t = Trial::new("version");
    let head = env!("LASER_BUILD_REVISION");
    let output = t.run(LASER, &["--version"], true);
    assert_eq!(
        output.trim(),
        format!(
            "laser {} git={head} source={}",
            env!("CARGO_PKG_VERSION"),
            laser_sunfish::COMPILER_SRC_FINGERPRINT,
        )
    );
    t.run(LASER, &["--version", "extra.lsrk"], false);
    t.build("@export_abi\npub fn add_one(x:u32) -> u32:\n  return x+1\n", true);
    let tag = format!("generated by laserc (git {})", head.get(..12).unwrap_or(head));
    for file in ["decision.h", "decision.rs"] {
        let s = fs::read_to_string(t.0.join(file)).unwrap();
        assert!(s.lines().next().unwrap().contains(&tag), "{file}");
    }
}

// @ref LLP 0046.044#revision — source evidence stays distinct from a native choice.
#[test]
fn region_query_has_no_native_selection_and_keeps_the_bad_edge() {
    let t = Trial::new("region");
    let k = include_str!("../../../../examples/ibex3/bytecode/initial.lsrk");
    let graph = include_str!("../../../../examples/ibex3/bytecode/initial.lsrm");
    t.write("k.lsrk", k);
    t.write("g.lsrm", graph);
    t.write(
        "cases",
        "// high word\n[4294967296] [0] [0] => 4294967296\n",
    );
    let query = |extra: &[&str], ok| {
        let mut args = vec!["query", "region", "k.lsrk", "g.lsrm", "--json"];
        args.extend_from_slice(extra);
        t.run(LASER, &args, ok)
    };
    let result = query(&["--replay", "cases", "--budgets", "100", "1000"], true);
    for claim in [
        r#""proved":false,"linked":false,"selectable":false"#,
        r#""pilot_cases":1,"expected_cases":1"#,
        r#""graph_budget":100,"pilot_budget":1000"#,
        r#""zero_extends":["x3"]"#,
        r#""status":"conditional","rule":"counted""#,
        r#""input_locations":6,"result_locations":1,"moves":null"#,
        r#""span_analysis":"conditional on entry""#,
        r#""flag_origin":"+52""#,
        r#""diagnostics":[]"#,
    ] {
        assert!(result.contains(claim), "{claim}: {result}");
    }
    for extra in [
        &["--proof-input"][..],
        &["--budgets", "100", "1000"],
        &["--replay", "cases", "--budgets", "0", "1000"],
    ] {
        query(extra, false);
    }
    let log = query(&["--replay", "cases", "--budgets", "2", "1000"], false);
    assert!(
        log.contains(r#""error":"cases:2: instruction budget"#),
        "{log}"
    );
    t.write("g.lsrm", &graph.replace("lsr w3, w3, #0", ""));
    let report = query(&[], true);
    assert!(report.contains("undefined upper bits x3[63:32]"));
    assert_eq!(query(&["--strict"], false), report);
    query(&["--replay", "cases"], false);
    assert!(!t.0.join("selection.json").exists());
}

// @ref LLP 0047.001#follow-the-validated-field — emission never
// changes the report into selection or a successful proof.
#[test]
fn region_loan_selects_one_existing_claim() {
    let t = Trial::new("loan");
    t.write(
        "k.lsrk",
        include_str!("../../../../examples/direct/holdouts/swaps.lsrk"),
    );
    t.write(
        "g.lsrm",
        include_str!("../../../../examples/direct/holdouts/swaps.lsrm"),
    );
    let query = |args: &[&str], ok| {
        let mut cmd = vec!["query", "region", "k.lsrk", "g.lsrm"];
        cmd.extend_from_slice(args);
        t.run(LASER, &cmd, ok)
    };
    let report = query(&["--json"], true);
    assert!(report.contains(r#""reload":40,"lane":1,"add":48,"access":64"#));
    assert!(report.contains(r#""flag_origin":"+20","guard_offset":20"#));
    let unit = query(&["--loan-proof", "pairs", "40", "1", "a", "64"], true);
    t.write("empty", "[0] [] => 1 [0]\n");
    query(
        &["--loan-proof", "pairs", "40", "1", "a", "64", "--replay", "empty"],
        false,
    );
    assert!(unit.contains("def claim : Claim") && unit.contains("#print axioms checkedLoan"));
    for args in [
        &["--loan-proof"][..],
        &["--loan-proof", "pairs", "40", "1", "a"],
        &["--loan-proof", "pairs", "40", "0", "a", "64"],
        &["--loan-proof", "pairs", "40", "1", "a", "64", "--json"],
        &[
            "--loan-proof",
            "pairs",
            "40",
            "1",
            "a",
            "64",
            "--loan-proof",
            "pairs",
            "40",
            "1",
            "a",
            "64",
        ],
    ] {
        query(args, false);
    }
    assert!(!t.0.join("selection.json").exists());
}

// @ref LLP 0047.001#compose-a-validated-interval-with-a-field-loan
#[test]
fn interval_claim_strength_is_explicit_and_replay_is_separate() {
    let t = Trial::new("interval");
    let graph = include_str!("../../../../examples/direct/holdouts/buckets.lsrm");
    t.write(
        "k.lsrk",
        include_str!("../../../../examples/direct/holdouts/buckets.lsrk"),
    );
    t.write("g.lsrm", graph);
    t.write(
        "cases",
        "[0,2,2,4] [2,7,0,5] [7,11,9223372036854775827] => 161\n",
    );
    let query = |flag, reload, access, ok| {
        t.run(
            LASER,
            &[
                "query", "region", "k.lsrk", "g.lsrm", "--replay", "cases", flag, "parts", "items",
                reload, "0", "values", access,
            ],
            ok,
        )
    };
    let unit = query("--interval-proof", "192", "200", true);
    assert!(unit.contains("access visits 2"));
    assert!(unit.contains("example : plan.layout.full = true"));
    assert!(unit.contains("#print axioms checkedInterval"));
    t.write(
        "g.lsrm",
        &graph.replace("    cmp w7, w4\n    b.ne bad\n", ""),
    );
    query("--interval-proof", "184", "192", false);
    let prefix = query("--interval-bounds", "184", "192", true);
    assert!(prefix.contains("example : plan.layout.full = false"));
    assert!(!t.0.join("selection.json").exists());
}

// @ref LLP 0046.044#a-bounded-hardware-trial
#[test]
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
fn hardware_trial_requires_matching_outputs_and_never_selects() {
    let t = Trial::new("hardware");
    t.write(
        "k.lsrk",
        include_str!("../../../../examples/direct/holdouts/leb128.lsrk"),
    );
    let args = ["test-region", "k.lsrk", "g.lsrm", "--replay", "cases", "--json"];
    let mut reports = vec![];
    for graph in [
        include_str!("../../../../examples/direct/holdouts/leb128.lsrm"),
        include_str!("../../../../examples/direct/holdouts/varints.lsrm"),
    ] {
        t.write("g.lsrm", graph);
        t.write(
            "cases",
            "// includes a truncated value after an edit\n[7,128] [4,9] => 18446744073709551615 [7,9]\n[] []\n",
        );
        let report = t.run(LASER, &args, true);
        for key in [
            "\"test_only\":true",
            "\"selectable\":false",
            "\"proved\":false",
            "\"cases\":2",
            "\"expected_cases\":1",
        ] {
            assert!(report.contains(key), "{report}");
        }
        reports.push(report.split("\"linked_trial_blake3\":\"").nth(1).unwrap()[..64].to_owned());
        t.write("cases", "[] []\n[7,128] [4,9] => 18446744073709551615 [4,9]\n");
        assert!(t.run(LASER, &args, false).contains("cases:2:"));
        t.write("cases", "// empty\n");
        assert!(t.run(LASER, &args, false).contains("empty replay"));
    }
    assert_ne!(reports[0], reports[1]);
    assert!(!t.0.join("selection.json").exists());
}
