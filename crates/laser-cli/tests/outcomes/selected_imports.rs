//! @ref LLP 0049.009.001#revision — only the requested sibling, even
//! when two islands use the same private machine function.
use super::{LASER, Trial};
use std::fs;

const STEP: &str = r#"fn step(x:u64)->u64:
  unsafe asm arm64 fixed "add x0, x0, x0" "ret"
  facets no_gc
  certify no_alloc
  return x+%x

"#;
const RIGHT: &str = "pub fn other(x:u64)->u64:
  facets no_gc
  return step(x:)

pub fn constant()->u32:
  ensures result==7
  return 7
";
const LEFT: &str = "pub fn both(x:u64)->u64:
  facets no_gc
  let y=other(x:)
  return step(x:y)
";
const ENTRY: &str = r#"from "left.lsrk" import both

pub fn run_it(x:u64)->u64:
  facets no_gc
  return both(x:)
"#;

fn quadruple() -> String {
    STEP.replace("\"ret\"", "\"add x0, x0, x0\" \"ret\"")
        .replace("return x+%x", "let y=x+%x\n  return y+%y")
}

fn project() -> Trial {
    let t = Trial::new("selection-imports");
    t.write("right.lsrk", &format!("{}{RIGHT}", quadruple()));
    t.write(
        "left.lsrk",
        &format!("from \"right.lsrk\" import other\n\n{STEP}{LEFT}"),
    );
    t.write("entry.lsrk", ENTRY);
    t
}

fn build(t: &Trial, dir: &str, flags: &[&str]) -> String {
    let lib = format!("{dir}/lib.a");
    let mut args = vec![
        "build",
        "entry.lsrk",
        "--release",
        "--emit-abi",
        dir,
        "--static-lib",
        &lib,
        "--json",
    ];
    args.extend_from_slice(flags);
    let expect = dir != "fail";
    let output = t.run(LASER, &args, expect);
    assert_eq!(t.0.join(dir).exists(), expect);
    if expect {
        assert_eq!(
            fs::read_to_string(t.0.join(dir).join("selection.json")).unwrap(),
            output.trim()
        );
    }
    output
}

#[test]
fn exact_choice_inside_a_transitive_import() {
    let t = project();
    let selected = build(&t, "chosen", &["--prove-asm", "--asm-only", "left.step"]);
    assert!(selected.contains(r#""selected":["left.step"]"#));
    assert!(t.0.join("chosen/left.selection.lean").is_file());
    assert!(!t.0.join("chosen/right.selection.lean").exists());
    for f in ["left", "right", "entry"] {
        for ext in [
            "h",
            "c",
            "rs",
            "portable.lsrw",
            "portable.json",
            "selection.json",
        ] {
            assert!(t.0.join(format!("chosen/{f}.{ext}")).is_file());
        }
    }
    let right = build(&t, "other", &["--prove-asm", "--asm-only", "right.step"]);
    assert!(right.contains(r#""selected":["right.step"]"#));
    let all = build(&t, "all", &["--prove-asm"]);
    assert!(all.contains(r#""selected":["left.step", "right.step"]"#));
    let control = build(&t, "control", &["--portable-blocks", "--force-all-checks"]);
    assert!(control.contains(r#""selected":[]"#));
    t.write(
        "test.c",
        r#"#include "entry.h"
int main(void) {
    uint64_t out = 0;
    return laser_run_it(12,&out) || out != 96;
}
"#,
    );
    for (dir, count) in [("chosen", 1), ("other", 1), ("all", 2), ("control", 0)] {
        let symbols = t.run("nm", &["-A", &format!("{dir}/lib.a")], true);
        let fixed: Vec<_> = symbols
            .lines()
            .filter(|l| l.contains("laser___k_fixed_step"))
            .collect();
        assert_eq!(fixed.len(), count, "{symbols}");
        assert_eq!(
            fixed.iter().any(|s| s.contains("left.o")),
            matches!(dir, "chosen" | "all")
        );
        assert_eq!(
            fixed.iter().any(|s| s.contains("right.o")),
            matches!(dir, "other" | "all")
        );
        assert!(fixed.iter().all(|s| s.contains(" t ")), "{symbols}");
        t.run(
            "clang",
            &["-I", dir, "test.c", &format!("{dir}/lib.a"), "-o", "go"],
            true,
        );
        t.run("./go", &[], true);
    }
    let changed = RIGHT.replace("return step(x:)", "return x");
    t.write("right.lsrk", &format!("{}{changed}", quadruple()));
    let other = build(&t, "changed", &["--portable-blocks", "--force-all-checks"]);
    fn digest(report: &str) -> &str {
        report
            .split_once("graph_blake3\":\"")
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap()
    }
    assert_ne!(digest(&control), digest(&other));
    let interface = |dir: &str| {
        fs::read_to_string(t.0.join(dir).join("right.selection.json"))
            .unwrap()
            .split_once("interface_blake3\":\"")
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap()
            .to_owned()
    };
    assert_eq!(interface("control"), interface("changed"));
    t.write(
        "right.lsrk",
        &format!(
            "{}{}",
            quadruple(),
            changed.replace("result==7", "result<=8")
        ),
    );
    build(&t, "weaker", &["--portable-blocks", "--force-all-checks"]);
    assert_ne!(interface("changed"), interface("weaker"));
}

#[test]
fn refusal_never_publishes_the_earlier_objects() {
    let t = project();
    for name in [
        "step",
        "entry.step",
        "right.both",
        "left.step,left.step",
        "left.step,entry.run_it",
    ] {
        let log = build(&t, "fail", &["--prove-asm", "--asm-only", name]);
        assert!(log.contains("--asm-only"), "{log}");
    }
    let flags = &["--prove-asm", "--asm-only", "left.step"];
    let bad = STEP.replace("x+%x", "x-%x");
    t.write(
        "left.lsrk",
        &format!("from \"right.lsrk\" import other\n\n{bad}{LEFT}"),
    );
    assert!(build(&t, "fail", flags).contains("Lean did not prove"));
    t.write(
        "left.lsrk",
        &format!("from \"right.lsrk\" import other\n\n{STEP}{LEFT}"),
    );
    t.write(
        "right.lsrk",
        &format!("{STEP}{}", RIGHT.replace("result==7", "result==8")),
    );
    assert!(build(&t, "fail", flags).contains("failed ensures"));
    t.write("right.lsrk", &format!("{STEP}{RIGHT}"));
    for (entry, why) in [
        (
            format!("{ENTRY}\npub fn wrong()->u32:\n  ensures result==8\n  return 7\n"),
            "failed ensures",
        ),
        (
            format!("{ENTRY}\npub fn constant()->u32:\n  return 0\n"),
            "duplicate native export",
        ),
        (ENTRY.replace("both", "step"), "does not export"),
        (ENTRY.replace("return both(x:)", "return x"), "unused"),
    ] {
        t.write("entry.lsrk", &entry);
        let log = build(&t, "fail", flags);
        assert!(log.contains(why), "{log}");
    }
}

#[test]
fn edits_of_imported_parameters_invalidate_the_guard() {
    let t = Trial::new("guarded-imports");
    let src = include_str!("../../../../examples/crossing/storage/modules/batch.lsrk");
    let keys = include_str!("../../../../examples/crossing/storage/modules/keys.lsrk");
    let counts = include_str!("../../../../examples/crossing/storage/modules/counts.lsrk");
    t.write("keys.lsrk", keys);
    t.write("counts.lsrk", counts);
    t.write("entry.lsrk", src);
    let flags = &["--portable-blocks"];
    build(&t, "ok", flags);
    build(
        &t,
        "selected",
        &["--prove-asm", "--asm-only", "counts.advance"],
    );
    t.write(
        "entry.lsrk",
        &src.replace("    if not fits(keys:): return 0\n", ""),
    );
    for body in [keys, &keys.replace("  keys[0]=replacement\n", "")] {
        t.write("keys.lsrk", body);
        let log = build(&t, "fail", flags);
        assert!(
            log.contains("needs successful validation") && log.contains("possible edit"),
            "{log}"
        );
    }
    t.write(
        "keys.lsrk",
        &keys
            .replace("  keys[0]=replacement\n", "")
            .replace("edit keys:", "keys:"),
    );
    t.write(
        "entry.lsrk",
        &src.replace("    if not fits(keys:): return 0\n", "")
            .replace("revise_key(edit keys:", "revise_key(keys:"),
    );
    build(&t, "readonly", flags);
}

#[test]
fn machine_computations_stay_closed_even_when_portable() {
    let t = project();
    let reverse = include_str!("../../../../examples/direct/reverse.lsrk");
    let fixed = STEP.replace("return x+%x", "return other(x:)");
    let block = fixed.replace(
        "fixed \"add x0, x0, x0\" \"ret\"",
        "block inputs x0 output x9 \"add x9, x0, x0\"",
    );
    for (body, reason) in [
        (format!("{fixed}{LEFT}"), "fixed body"),
        (format!("{block}{LEFT}"), "fixed body"),
        (reverse.replace("var p=a", "var p=other(x:a)"), "reverse"),
    ] {
        // Isolate body eligibility from the imported no_alloc check.
        let body = body.replace("  certify no_alloc\n", "");
        t.write(
            "entry.lsrk",
            &format!("from \"right.lsrk\" import other\n\n{body}"),
        );
        for flags in [
            &["--portable-blocks"][..],
            &["--prove-asm", "--asm-only", "right.step"],
        ] {
            let refusal = build(&t, "fail", flags);
            assert!(
                refusal.contains("entry.lsrk") && refusal.contains(reason),
                "{refusal}"
            );
        }
    }
}

#[test]
fn no_assumed_foreign_return_facts() {
    // @ref LLP 0049.010.000#revision — the ordinary witness stays
    // opaque. The supplemental proof needs a strong enough guarantee.
    let t = project();
    t.write("entry.lsrk","from \"right.lsrk\" import constant\n\npub fn run_it()->u32:\n  ensures result==7\n  return constant()\n");
    for predicate in ["result==7", "result<=8"] {
        let provider = RIGHT.replace("result==7", predicate);
        t.write("right.lsrk", &format!("{STEP}{provider}"));
        if predicate == "result==7" {
            let report = build(&t, "constant", &["--portable-blocks"]);
            assert!(report.contains("entry.return-0.lsrw"));
        } else {
            let refusal = build(&t, "fail", &["--portable-blocks"]);
            assert!(refusal.contains("run_it failed ensures"), "{refusal}");
        }
    }
}

// The Rust binding check happens after discovery. Edit a dependency
// during that check, leaving the entry and public signature unchanged.
#[test]
fn changed_sibling_cancels_publication() {
    use std::{os::unix::fs::PermissionsExt, process::Command};
    let t = project();
    let rustc = t.run("sh", &["-c", "command -v rustc"], true);
    let checker = t.0.join("rustc");
    t.write("rustc", "#!/bin/sh\necho '// changed during build' >> right.lsrk\nexec \"$ORIGINAL_RUSTC\" \"$@\"\n");
    fs::set_permissions(&checker, fs::Permissions::from_mode(0o755)).unwrap();
    let out = Command::new(LASER)
        .current_dir(&t.0)
        .env(
            "LASER_LEAN_CHECK",
            laser_verify::find_lean_check_bin()
                .unwrap()
                .canonicalize()
                .unwrap(),
        )
        .env(
            "PATH",
            format!("{}:{}", t.0.display(), std::env::var("PATH").unwrap()),
        )
        .env("ORIGINAL_RUSTC", rustc.trim())
        .args([
            "build",
            "entry.lsrk",
            "--portable-blocks",
            "--release",
            "--emit-abi",
            "out",
            "--static-lib",
            "out/lib.a",
        ])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && err.contains("right.lsrk changed during machine proof"),
        "{err}"
    );
    assert!(!t.0.join("out").exists());
}

// @ref LLP 0049.010.000#revision — scalar-only project, without a dummy
// machine body. Two disposable call sites become one proof each.
#[test]
fn replay_checks_substitution_without_eliding_anything() {
    let t = Trial::new("proof-edges");
    let leaf = "pub fn pick(a,b:u32)->u32:
  requires a>0
  ensures result==a
  return a
";
    let caller = r#"from "leaf.lsrk" import pick

pub fn ask(x,y:u32)->u32:
  requires x>0
  requires y>0
  ensures result==x
  return pick(a:x,b:y)
"#;
    let flags = &["--portable-blocks"];
    t.write("leaf.lsrk", leaf);
    t.write("entry.lsrk", caller);
    let ok = build(&t, "ok", flags);
    assert!(ok.contains(r#""claim":"normal_return","elision":false"#));
    assert!(ok.contains(r#""replay_site":0,"k_line":7"#), "{ok}");
    let read = |dir: &str, ext: &str| {
        fs::read_to_string(t.0.join(dir).join(format!("entry.{ext}"))).unwrap()
    };
    assert!(read("ok", "return-0.json").contains(r#""approved_sites":[0]"#));
    assert!(read("ok", "portable.json").contains(r#""approved_sites":[]"#));
    t.write("entry.lsrk", &caller.replace("  ensures result==x\n", ""));
    build(&t, "control", flags);
    assert_eq!(read("ok", "c"), read("control", "c"));
    assert_eq!(
        read("ok", "portable.json"),
        read("control", "portable.json")
    );
    for bad in [
        caller.replace("a:x,b:y", "a:y,b:x"),
        caller.replace("  requires x>0\n", ""),
        caller.replace("x>0", "x!=0"),
    ] {
        t.write("entry.lsrk", &bad);
        let log = build(&t, "fail", flags);
        assert!(log.contains("ask failed ensures"), "{log}");
    }
    t.write("entry.lsrk", caller);
    for bad in [
        leaf.replace("result==a", "result>0"),
        leaf.replace("result==a", "result<=a"),
        leaf.replace("result==a", "result>=a"),
        leaf.replace("return a", "return b"),
    ] {
        t.write("leaf.lsrk", &bad);
        assert!(build(&t, "fail", flags).contains("failed ensures"));
    }
    t.write(
        "leaf.lsrk",
        &leaf.replace("  ensures", "  requires b>0\n  ensures"),
    );
    t.write("entry.lsrk", &caller.replace("  requires y>0\n", ""));
    assert!(build(&t, "fail", flags).contains("failed ensures"));
    t.write("leaf.lsrk", leaf);
    t.write("middle.lsrk", caller);
    t.write(
        "entry.lsrk",
        &caller
            .replace("leaf.lsrk", "middle.lsrk")
            .replace("import pick", "import ask")
            .replace("fn ask", "fn final_answer")
            .replace("pick(a:x,b:y)", "ask(x:,y:)"),
    );
    let log = build(&t, "again", flags);
    assert!(
        log.contains(r#""replay_id":2"#) && log.contains(r#""replay_site":1"#),
        "{log}"
    );
}

// @ref LLP 0049.010.002#revision — use the returned implementation,
// never a decoy or an unrelated declaration with the same name.
#[test]
fn operation_follows_only_a_direct_return() {
    let t = project();
    let flags = &["--prove-asm", "--asm-for", "run_it"];
    let entry = r#"from "right.lsrk" import other

pub fn run_it(x:u64)->u64:
  facets no_gc
  return other(x:)

pub fn alias(x:u64)->u64:
  facets no_gc
  return other(x:)
"#;
    t.write("entry.lsrk", entry);
    let report = build(&t, "first", flags);
    assert!(report.contains(r#""terminal":"right.step""#));
    assert!(report.contains(r#""callee":"right.other""#));
    let alias = build(&t, "alias", &["--prove-asm", "--asm-for", "alias"]);
    fn graph(report: &str) -> &str {
        report
            .split_once("graph_blake3\":\"")
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap()
    }
    assert_ne!(graph(&report), graph(&alias));
    t.write(
        "moved.lsrk",
        &format!("{}{}", quadruple(), RIGHT).replace("step", "renamed"),
    );
    t.write("entry.lsrk", &entry.replace("right.lsrk", "moved.lsrk"));
    let moved = build(&t, "moved", flags);
    assert!(moved.contains(r#""terminal":"moved.renamed""#));
    for body in [
        "return x",
        "let v=other(x:)\n  return x",
        "let v=other(x:)\n  return 0",
        "if x==1: return x\n  return other(x:)",
        "return other(x:)+%1",
    ] {
        t.write("entry.lsrk", &entry.replacen("return other(x:)", body, 1));
        let log = build(&t, "fail", flags);
        assert!(log.contains("--asm-for"), "{log}");
    }
    t.write("entry.lsrk", entry);
    for bad in [
        &["--prove-asm", "--asm-for", "other"][..],
        &[
            "--prove-asm",
            "--asm-for",
            "alias",
            "--asm-only",
            "right.step",
        ],
        &["--portable-blocks", "--asm-for", "run_it"],
        &["--prove-asm", "--asm-for", "run_it", "--asm-for", "alias"],
    ] {
        build(&t, "fail", bad);
    }
}

#[test]
fn all_three_rules_on_the_ibex_count_path() {
    let t = Trial::new("across");
    let request = include_str!("../../../../examples/crossing/boundaries/request.lsrk");
    t.write("entry.lsrk", request);
    t.write(
        "parts.lsrk",
        include_str!("../../../../examples/crossing/boundaries/parts.lsrk"),
    );
    t.write(
        "words.lsrk",
        include_str!("../../../../examples/ibex3/bytecode/words.lsrk"),
    );
    let flags = &["--prove-asm", "--asm-for", "cardinality"];
    let report = build(&t, "result", flags);
    assert!(report.contains(r#""selected":["words.count"]"#));
    assert!(report.contains(r#""function":"parts.pick""#));
    // Downstream local callers retain their ordinary approvals and
    // guards. The second proof established width's equality in isolation.
    t.write(
        "entry.lsrk",
        &request.replace("  ensures result==cut\n", ""),
    );
    build(&t, "ordinary", flags);
    for file in [
        "entry.portable.json",
        "entry.c",
        "parts.portable.json",
        "parts.c",
    ] {
        assert_eq!(
            fs::read(t.0.join("result").join(file)).unwrap(),
            fs::read(t.0.join("ordinary").join(file)).unwrap(),
            "{file}"
        );
    }
    let code = fs::read_to_string(t.0.join("result/entry.c")).unwrap();
    assert_eq!(code.matches("return LASER_TRAP_BOUNDS").count(), 2);
    t.write(
        "entry.lsrk",
        &request.replace("edit data:,delta:", "edit data:keys,delta:"),
    );
    let err = build(&t, "fail", flags);
    assert!(err.contains("possible edit"), "{err}");
}

// @ref LLP 0049.010.003#revision — removing a call must leave the ABI,
// the proofs and error precedence intact, including on bad raw arguments.
fn transaction() -> Trial {
    let t = Trial::new("joint");
    t.write(
        "entry.lsrk",
        include_str!("../../../../examples/crossing/boundaries/request.lsrk"),
    );
    t.write(
        "parts.lsrk",
        include_str!("../../../../examples/crossing/boundaries/parts.lsrk"),
    );
    t.write(
        "words.lsrk",
        include_str!("../../../../examples/ibex3/bytecode/words.lsrk"),
    );
    t
}

#[test]
fn joint_build_preserves_checked_bindings() {
    let t = transaction();
    let pair = "entry.cardinality,words.length,entry.width";
    let flags = [
        "--prove-asm",
        "--asm-for",
        "cardinality",
        "--value-result",
        pair,
    ];
    let first = build(&t, "separate", &flags);
    let leaves = "entry.process,entry.cardinality,entry.value_cardinality,entry.value_width,words.value_length";
    let full = build(
        &t,
        "full",
        &[
            &flags[..],
            &[
                "--codegen-group",
                "words,parts,entry",
                "--require-object-leaf",
                leaves,
            ],
        ]
        .concat(),
    );
    for name in ["cardinality", "value_cardinality"] {
        let field = format!(r#""function":"entry.{name}","symbol":"#);
        let leaf = full
            .split_once(&field)
            .unwrap()
            .1
            .split('}')
            .next()
            .unwrap();
        let offset = leaf
            .split_once(r#""selected_offset":"#)
            .unwrap()
            .1
            .parse::<usize>()
            .unwrap();
        assert_eq!(offset % 4, 0);
        let listing = fs::read_to_string(t.0.join(format!("full/entry.{name}.leaf.txt"))).unwrap();
        let words = listing
            .lines()
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                usize::from_str_radix(fields.next()?.strip_suffix(':')?, 16).ok()?;
                fields.next()
            })
            .collect::<Vec<_>>();
        assert_eq!(
            &words[offset / 4..offset / 4 + 6],
            &[
                "ad400520", "4e205800", "4e205821", "4e218400", "6e303800", "0e023c0a"
            ]
        );
    }
    assert!(full.contains(r#""linked_verified":false"#));
    for name in ["words", "entry", "parts"] {
        for ext in ["portable.json", "portable.lsrw", "c", "h", "rs"] {
            let file = format!("{name}.{ext}");
            assert_eq!(
                fs::read(t.0.join("separate").join(&file)).unwrap(),
                fs::read(t.0.join("full").join(file)).unwrap()
            );
        }
    }
    for key in ["graph_blake3", "native_blake3"] {
        let value =
            |s: &str| s.split_once(&format!("\x22{key}\x22:\x22")).unwrap().1[..64].to_string();
        assert_eq!(value(&first) == value(&full), key == "graph_blake3");
    }
    // Public pointer entry, new pair entry, and downstream client.
    t.write(
        "abi.c",
        r#"#include "entry.h"
#include "words.h"
#include <assert.h>
int main(void) {
    uint64_t w[5]={UINT64_MAX,UINT64_MAX,UINT64_MAX,UINT64_MAX,0};
    for(unsigned i=0;i<=5;i++){
        LaserSliceU64 data={w,i};
        uint64_t result=123;
        assert(laser_cardinality(data,&result)==(i<4?1:0));
        assert(result==(i<4?123:256));
        assert(laser_cardinality(data,w)==(i?4:1) && w[0]==UINT64_MAX);
        laser_k_pair_cardinality pair=laser_value_cardinality(data);
        assert(pair.status==(i<4?1:0) && pair.value==(i<4?0:256));
        laser_k_pair_length other=laser_value_length(data);
        assert(pair.value==other.value && other.status==pair.status);
    }
    assert(laser_value_width(UINT32_MAX,UINT32_MAX).value==UINT32_MAX);
    laser_k_pair_width bad=laser_value_width(2,1);
    assert(bad.status==4 && bad.value==0);
    uint32_t a[3]={1,2,3};
    uint64_t result=99;
    LaserMutSliceU32 buf={a,3};
    assert(!laser_process(buf,(LaserSliceU64){w,4},4,3,&result) && !result && a[2]==3);
    assert(!laser_process(buf,(LaserSliceU64){w,3},1,3,&result) && !result && a[2]==3);
    assert(!laser_process(buf,(LaserSliceU64){w,4},2,3,&result) && result==265 && a[2]==6);
}"#,
    );
    for dir in ["separate", "full"] {
        t.run(
            "clang",
            &["abi.c", "-I", dir, &format!("{dir}/lib.a"), "-o", "abi"],
            true,
        );
        t.run("./abi", &[], true);
    }
}

#[test]
fn demand_refuses_missing_provider_and_unsupported_abi() {
    let t = transaction();
    for (options, why) in [
        (&["--codegen-group", "entry,entry"][..], "repeated"),
        (&["--codegen-group", "entry"], "two modules"),
        (&["--codegen-group", "entry,absent"], "unknown modules"),
        (
            &["--require-object-leaf", "entry.cardinality"],
            "relocation",
        ),
        (
            &[
                "--codegen-group",
                "entry,words",
                "--require-object-leaf",
                "entry.process",
            ],
            "--require-object-leaf",
        ),
        (&["--require-object-leaf", "entry.sample"], "unknown public"),
        (&["--value-result", "entry.process"], "read-only"),
        (&["--value-result", "absent.no"], "unknown"),
        (&["--value-result", "words.count"], "public function"),
    ] {
        let err = build(&t, "fail", &[&["--portable-blocks"][..], options].concat());
        assert!(err.contains(why), "{options:?} {err}");
    }
    build(
        &t,
        "forced",
        &[
            "--portable-blocks",
            "--force-all-checks",
            "--codegen-group",
            "entry,words",
            "--value-result",
            "words.length",
        ],
    );
}

#[test]
fn generated_pair_alias_conflicts_across_headers() {
    let t = transaction();
    let words = fs::read_to_string(t.0.join("words.lsrk")).unwrap();
    for prefix in ["k_pair_", "value_"] {
        t.write(
            "words.lsrk",
            &format!("{words}\n\npub fn {prefix}cardinality(x:u64)->u64:\n  return x\n"),
        );
        let err = build(
            &t,
            "fail",
            &["--portable-blocks", "--value-result", "entry.cardinality"],
        );
        assert!(err.contains("name collision"), "{err}");
    }
}

#[test]
fn joint_private_names_do_not_merge() {
    let t = project();
    build(
        &t,
        "together",
        &["--prove-asm", "--codegen-group", "entry,left,right"],
    );
    t.write(
        "main.c",
        r#"#include "entry.h"
int main(void){uint64_t out=0; return laser_run_it(12,&out) || out!=96;}"#,
    );
    t.run(
        "clang",
        &["-Itogether", "main.c", "together/lib.a", "-o", "check"],
        true,
    );
    t.run("./check", &[], true);
}

// @ref LLP 0049.011.000#final-experiment — use the same fixtures for
// ordinary calls, routed copies, and the unchanged pointer ABI.
#[test]
fn routed_calls_preserve_failures_and_write_only_on_success() {
    let t = Trial::new("value-calls");
    t.write(
        "right.lsrk",
        r#"pub fn guard(x:u32)->u32:
  facets no_gc
  requires x!=2
  return x
"#,
    );
    t.write(
        "entry.lsrk",
        r#"from "right.lsrk" import guard

pub fn relay(x:u32)->u32:
  facets no_gc
  let answer=guard(x:)
  return answer

pub fn choose(x:u32)->u32:
  facets no_gc
  var y:u32=1
  y=relay(x:)
  return y
"#,
    );
    let list = "entry.choose,entry.relay,right.guard";
    let flags = ["--portable-blocks", "--value-calls", "--value-result", list];
    let report = build(&t, "full", &flags);
    assert!(
        report.contains(r#"[["entry.choose", "entry.relay"], ["entry.relay", "right.guard"]]"#)
    );
    let partial = build(
        &t,
        "partial",
        &[&flags[..3], &["entry.choose,entry.relay"]].concat(),
    );
    assert!(partial.contains(r#""value_edges":[["entry.choose", "entry.relay"]]"#));
    let c = fs::read_to_string(t.0.join("partial/entry.c")).unwrap();
    assert!(c.contains("laser_guard(") && !c.contains("laser_value_guard("));
    t.write(
        "test.c",
        r#"#include "entry.h"
#include <assert.h>
int main(void) {
    uint32_t args[] = {0,1,2,UINT32_MAX};
    for (int i=0;i<4;i++) {
        uint32_t x=args[i], out=99;
        laser_k_pair_choose p=laser_value_choose(x);
        assert(p.status==(x==2?4:0) && p.value==(x==2?0:x));
        assert(laser_choose(x,&out)==p.status && out==(x==2?99:x));
    }
}"#,
    );
    for dir in ["full", "partial"] {
        t.run(
            "clang",
            &["test.c", "-I", dir, &format!("{dir}/lib.a"), "-o", "test"],
            true,
        );
        t.run("./test", &[], true);
    }
    for bad in [
        flags[..2].to_vec(),
        [&flags[..], &["--force-all-checks"]].concat(),
        [&flags[..], &["--value-calls"]].concat(),
        [&flags[..3], &["entry.choose,right.guard"]].concat(),
        [&flags[..3], &["entry.choose"]].concat(),
    ] {
        build(&t, "fail", &bad);
    }
    for name in [
        "entry.choose=right.guard@0",
        "entry.choose=right.guard@01",
        "entry.choose=right.guard@+1",
        "entry.choose",
        "choose=right.guard",
    ] {
        build(&t, "fail", &["--prove-asm", "--require-loop-words", name]);
    }
}

// @ref LLP 0049.011.001#cycle-budget — this is the same kernel as the
// workload. Avoid hardwiring a particular Clang's instruction count.
#[test]
fn demand_a_returning_cycle_in_the_public_caller() {
    let t = Trial::new("loop-words");
    t.write(
        "entry.lsrk",
        include_str!("../../../../examples/crossing/boundaries/batch/read.lsrk"),
    );
    t.write(
        "words.lsrk",
        include_str!("../../../../examples/crossing/boundaries/batch/words.lsrk"),
    );
    let flags = [
        "--prove-asm",
        "--asm-for",
        "score",
        "--codegen-group",
        "words,entry",
        "--value-result",
        "entry.batch,entry.score,words.length,words.local",
        "--value-calls",
        "--require-loop-words",
    ];
    let ask = |dir: &str, name: &str| build(&t, dir, &[&flags[..], &[name]].concat());
    let report = ask("good", "entry.value_batch=words.count@60");
    assert!(report.contains(
        r#""loop_words":{"caller":"entry.value_batch","provider":"words.count","instructions":"#
    ));
    assert!(report.contains(r#""limit":60,"byte_offsets":["#));
    assert!(ask("fail", "entry.value_batch=words.count@1").contains("exceeds 1"));
    assert!(ask("fail", "entry.value_score=words.count").contains("cycle"));
    assert!(ask("fail", "entry.value_batch=words.wide").contains("selected inline"));
    t.write(
        "test.c",
        r#"#include "entry.h"
#include "words.h"
#include <assert.h>
int main(void) {
    uint64_t w[5]={UINT64_MAX,UINT64_MAX,UINT64_MAX,UINT64_MAX,0};
    for (int i=0;i<=5;i++) {
        LaserSliceU64 data={w,i};
        laser_k_pair_batch p=laser_value_batch(data);
        laser_k_pair_local q=laser_value_local(data);
        assert(p.status==(i%4?4:0) && p.value==(i==4?256:0));
        assert(p.value==q.value && p.status==q.status);
        laser_k_pair_score r=laser_value_score(data);
        assert(r.status==(i<4?1:0) && r.value==(i<4?0:256));
        assert(laser_length(data,w)==(i?4:1) && w[0]==UINT64_MAX);
    }
}"#,
    );
    t.run(
        "clang",
        &["test.c", "-Igood", "good/lib.a", "-o", "test"],
        true,
    );
    t.run("./test", &[], true);
}

// @ref LLP 0049.011.002#revision — portable slots and physical
// parameters are independent. Reassociation is fine, a changed sum is not.
#[test]
fn reduction_proof_uses_the_real_step_and_lane_tree() {
    let t = Trial::new("width");
    t.write(
        "entry.lsrk",
        include_str!("../../../../examples/crossing/boundaries/batch/read.lsrk"),
    );
    let code = include_str!("../../../../examples/crossing/boundaries/batch/words.lsrk");
    let flags = ["--prove-asm", "--asm-only", "words.wide"];
    let balanced = r#""add v2.16b, v2.16b, v3.16b" "add v0.16b, v0.16b, v2.16b""#;
    let linear = r#""add v0.16b, v0.16b, v2.16b" "add v0.16b, v0.16b, v3.16b""#;
    let alternative = code.replace(balanced, linear).replace(
        "ldp q0, q1, [x0]\" \"ldp q2, q3, [x0, #32]",
        "ldp q2, q3, [x0]\" \"ldp q0, q1, [x0, #32]",
    );
    assert_ne!(alternative, code);
    for (dir, source) in [("balanced", code), ("linear", alternative.as_str())] {
        t.write("words.lsrk", source);
        build(&t, dir, &flags);
        let script = fs::read_to_string(t.0.join(dir).join("words.selection.lean")).unwrap();
        assert!(script.contains("theorem count_loop") && !script.contains("theorem four_loop"));
    }
    t.write(
        "words.lsrk",
        &code.replace("var h=data[7]", "var h=data[6]"),
    );
    assert!(build(&t, "fail", &flags).contains("prefix order"));
    let large = code.replace("h=h>>1", &format!("h=h>>1\n{}", "    h=h+%h\n".repeat(210)));
    t.write("words.lsrk", &large);
    let err = build(&t, "fail", &flags);
    assert!(err.contains("256 nodes"), "{err}");
    let extra = r#""add v0.16b, v0.16b, v0.16b" "#.repeat(3);
    for bad in [
        code.replace("h=h>>1", "h=h>>2"),
        code.replace("+%(h&1)", "+%(g&1)"),
        code.replace("h=h>>1\n  return t", "h=h>>1\n  return h"),
        code.replace(balanced, &format!("{balanced} {extra}")),
    ] {
        assert_ne!(bad, code);
        t.write("words.lsrk", &bad);
        let err = build(&t, "fail", &flags);
        assert!(
            err.contains("Lean did not prove the selected computation"),
            "{err}"
        );
    }
}

// @ref LLP 0049.011.000#revision — an unrelated private declaration
// must not redirect an imported call or leak through generated headers.
#[test]
fn value_calls_check_aliases_before_emission_and_preserve_live_cleanup() {
    let t = Trial::new("value-graph");
    let entry = r#"from "provider.lsrk" import guard

pub fn apply(x:u32)->u32:
  facets no_gc
  var live:Arena[u32]=arena_new(1024)
  let y=guard(x:)
  let z=guard(x:y)
  return z+%live.len
"#;
    let provider = r#"pub fn guard(x:u32)->u32:
  facets no_gc
  return x+1
"#;
    t.write("entry.lsrk", entry);
    let flags = [
        "--portable-blocks",
        "--value-calls",
        "--value-result",
        "entry.apply,provider.guard",
    ];
    t.write(
        "provider.lsrk",
        &format!("record laser_k_pair_apply:\n  field:u32\n\n{provider}"),
    );
    let err = build(&t, "fail", &flags);
    assert!(err.contains("type name collision"), "{err}");
    for stem in ["k_pair_", "value_", "k_local_result_"] {
        t.write(
            "provider.lsrk",
            &format!("{provider}\npub fn {stem}apply(x:u32)->u32:\n  return x\n"),
        );
        assert!(build(&t, "fail", &flags).contains("name collision"));
    }
    t.write(
        "provider.lsrk",
        &format!("{provider}\nfn apply(x:u32)->u32:\n  return 0\n"),
    );
    let report = build(&t, "full", &flags);
    assert_eq!(report.matches("\"result_local\":").count(), 2);
    let c = fs::read_to_string(t.0.join("full/entry.c")).unwrap();
    let error = c
        .split_once("static uint32_t laser_k_local_result_apply(")
        .unwrap()
        .1
        .split_once("_laser_error_0:")
        .unwrap()
        .1;
    assert!(error.trim_start().starts_with("laser_arena_drop("));
    t.write(
        "main.c",
        r#"#include "entry.h"
#include "provider.h"
#include <assert.h>
int main(void) {
    assert(laser_value_apply(1).value==3);
    for (int i=0; i<=1; i++) {
        uint32_t x=UINT32_MAX-i;
        laser_k_pair_apply p=laser_value_apply(x);
        assert(p.status==2 && p.value==0);
        uint32_t out=111;
        assert(laser_apply(x,&out)==2 && out==111);
    }
}"#,
    );
    t.run(
        "clang",
        &["main.c", "-Ifull", "full/lib.a", "-o", "test"],
        true,
    );
    t.run("./test", &[], true);
    t.write(
        "entry.lsrk",
        &entry.replace("let y=guard(x:)", "guard(x:)\n  let y=x"),
    );
    assert!(build(&t, "fail", &flags).contains("call statement must return unit"));
}

// @ref LLP 0049.012.000#revision — an arbitrary seed makes the byte
// result observable even when its horizontal sum would not change.
#[test]
fn packed_words_preserve_every_lane_and_widen_at_flush() {
    let t = Trial::new("packed-words");
    t.write(
        "entry.lsrk",
        include_str!("../../../../examples/crossing/boundaries/lanes/read.lsrk"),
    );
    let code = include_str!("../../../../examples/crossing/boundaries/lanes/lanes.lsrk");
    let composition = r#"fn combined(a,b,c,d:u64)->u64:
  unsafe asm arm64 block inline inputs v0.d[0] v0.d[1] v1.d[0] v1.d[1] output x1 "bic v1.16b, v1.16b, v0.16b" "cnt v1.16b, v1.16b" "add v0.16b, v0.16b, v1.16b" "uaddlv h2, v0.16b" "umov w1, v2.h[0]"
  facets no_gc, fuel
  certify no_alloc
  let x=u8x8_add_wrap(a,u8x8_popcnt(c&(a^0xffffffffffffffff)))
  let y=u8x8_add_wrap(b,u8x8_popcnt(d&(b^0xffffffffffffffff)))
  return u8x8_sum(x)+%u8x8_sum(y)

pub fn composed(a,b,c,d:u64)->u64:
  facets no_gc, fuel
  certify no_alloc
  return combined(a:,b:,c:,d:)"#;
    t.write("lanes.lsrk", &format!("{code}\n{composition}\n"));
    build(&t, "packed", &["--prove-asm"]);
    for (name, bad) in [
        ("duo", code.replace("ldp q4, q5", "ldp q5, q4")),
        (
            "duo",
            code.replace("v2.16b, v2.16b, v4", "v2.16b, v2.16b, v5"),
        ),
        ("duo", code.replace("c:cc,d:dd)", "c:dd,d:cc)")),
        (
            "split",
            code.replace("v1.16b, v1.16b, v3", "v1.16b, v1.16b, v2"),
        ),
        ("split", code.replace("a:aa,b:bb", "a:bb,b:aa")),
        ("split", code.replace("u8x8_popcnt(x)", "u8x8_sum(x)")),
        (
            "mix",
            code.replace("u8x8_add_wrap(lo,x)", "u8x8_add_wrap(lo,y)"),
        ),
        (
            "finish",
            code.replacen("uaddlv h2", "addv b2", 1)
                .replacen("v2.h[0]", "v2.b[0]", 1),
        ),
    ] {
        assert_ne!(bad, code);
        t.write("lanes.lsrk", &bad);
        let err = build(
            &t,
            "fail",
            &["--prove-asm", "--asm-only", &format!("lanes.{name}")],
        );
        assert!(
            err.contains("Lean did not prove the selected computation"),
            "{err}"
        );
    }
}

#[path = "caller_equations.rs"]
mod caller_equations;

#[path = "caller_reference.rs"]
mod caller_reference;

#[path = "fixed_view.rs"]
mod fixed_view;

#[path = "regroup.rs"]
mod regroup;

#[path = "observations.rs"]
mod observations;

#[path = "steps.rs"]
mod steps;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[path = "linked_fold.rs"]
mod linked_fold;
#[path = "widen.rs"]
mod widen;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[path = "linked_entries.rs"]
mod linked_entries;

#[path = "vector_bank.rs"]
mod vector_bank;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[path = "value_edges.rs"]
mod value_edges;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[path = "open_calls.rs"]
mod open_calls;
