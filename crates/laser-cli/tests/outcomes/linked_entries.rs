//! @ref LLP 0049.016.001#revision — all edits to a linked image are
//! comparison inputs only. Only run the original clang outputs.
use super::{Trial, build, fs};

const ENTRY: &str = include_str!("../../../../examples/crossing/audio/lanes/entry.lsrk");
const OPS: &str = include_str!("../../../../examples/crossing/audio/lanes/ops.lsrk");
const SECOND: &str = include_str!("../../../../examples/crossing/audio/lanes/second.in");
const SHUFFLE: &str = include_str!("../../../../examples/crossing/audio/lanes/shuffle.in");
const CHECK: &str = include_str!("../../../../examples/crossing/audio/lanes/check.c");
const STORE: &str = include_str!("../../../../examples/crossing/audio/lanes/store.lsrk");
const LANES: &[&str] = &[
    "--prove-asm",
    "--asm-only",
    "ops.fold",
    "--codegen-group",
    "ops,entry",
    "--require-object-leaf",
    "ops.run",
    "--require-loop-words",
    "entry.apply=ops.fold",
];

fn demand(t: &Trial, dir: &str, base: &[&str], image: &str, additional: &[&str]) -> String {
    let mut args = base.to_vec();
    args.extend(["--require-linked-entries", image]);
    args.extend_from_slice(additional);
    build(t, dir, &args)
}

// Read the file offset of a word using an independent tool.
fn change(t: &Trial, image: &str, symbol: &str, call: bool) {
    let text = t.run(
        "llvm-objdump",
        &["-d", &format!("--disassemble-symbols={symbol}"), image],
        true,
    );
    let rows = text.split_once(&format!("<{symbol}>:")).unwrap().1;
    let word = rows
        .lines()
        .filter_map(|s| s.split_once(':'))
        .find(|(_, s)| !call || s.split_whitespace().nth(1) == Some("bl"))
        .unwrap();
    let pc = u64::from_str_radix(word.0.trim(), 16).unwrap();
    let headers = t.run(
        "llvm-objdump",
        &["--macho", "--private-headers", image],
        true,
    );
    let section = headers.split_once("sectname __text\n").unwrap().1;
    let number = |name: &str| {
        section
            .split_once(name)
            .unwrap()
            .1
            .split_whitespace()
            .next()
            .unwrap()
    };
    let addr = u64::from_str_radix(number("addr").trim_start_matches("0x"), 16).unwrap();
    let offset = number("offset").parse::<u64>().unwrap();
    let mut file = fs::read(t.0.join(image)).unwrap();
    let i = (offset + pc - addr) as usize;
    assert_eq!(
        u32::from_le_bytes(file[i..i + 4].try_into().unwrap()),
        u32::from_str_radix(word.1.split_whitespace().next().unwrap(), 16).unwrap()
    );
    file[i] ^= 1;
    fs::write(t.0.join("changed"), file).unwrap();
}

fn schedule(asm: &str) -> String {
    OPS.replace(
        OPS.lines().find(|l| l.contains("unsafe asm")).unwrap(),
        asm.trim_end(),
    )
}

#[test]
fn authorized_packet_is_not_enough_when_a_linked_caller_changes() {
    let t = Trial::new("linked-lanes");
    t.write("entry.lsrk", ENTRY);
    t.write("main.c", CHECK);
    for (dir, src) in [("first", OPS.to_owned()), ("second", schedule(SECOND))] {
        t.write("ops.lsrk", &src);
        build(&t, dir, LANES);
        let image = format!("{dir}.exe");
        t.run(
            "clang",
            &[
                "-O2",
                &format!("-I{dir}"),
                "main.c",
                &format!("{dir}/lib.a"),
                "-o",
                &image,
            ],
            true,
        );
        let status = demand(&t, &format!("checked-{dir}"), LANES, &image, &[]);
        assert_eq!(status.matches(r#""policy":"call_free""#).count(), 2);
        assert!(
            status.contains(r#""caller_verified":false"#)
                && status.contains(r#""linked_verified":false"#)
        );
        assert_eq!(
            fs::read(t.0.join(format!("{dir}/lib.a"))).unwrap(),
            fs::read(t.0.join(format!("checked-{dir}/lib.a"))).unwrap()
        );
        t.run(&format!("./{image}"), &[], true);
    }
    change(&t, "second.exe", "_laser_apply", false);
    assert!(demand(&t, "fail", LANES, "changed", &[]).contains("differs from object at byte 0"));
    for (src, image) in [
        (schedule(SECOND), "first.exe"),
        (OPS.to_owned(), "second.exe"),
    ] {
        t.write("ops.lsrk", &src);
        assert!(demand(&t, "fail", LANES, image, &[]).contains("--require-linked-entries"));
    }
}

#[test]
fn independent_operations_can_change_order_without_changing_the_equation() {
    let t = Trial::new("schedule-order");
    t.write("entry.lsrk", ENTRY);
    t.write("main.c", CHECK);
    let shuffle = schedule(SHUFFLE).replace("x^e,hi:y^f", "x^(c^e),hi:y^(d^f)");
    let ordered = shuffle.replace(
        r#""eor v4.16b, v1.16b, v2.16b" "add v3.4s, v0.4s, v1.4s""#,
        r#""add v3.4s, v0.4s, v1.4s" "eor v4.16b, v1.16b, v2.16b""#,
    );
    assert_ne!(ordered, shuffle);
    for (dir, src) in [("early", ordered), ("late", shuffle)] {
        t.write("ops.lsrk", &src);
        build(&t, dir, LANES);
        let image = format!("{dir}.exe");
        t.run(
            "clang",
            &[
                "-O2",
                "-DSHUFFLE",
                &format!("-I{dir}"),
                "main.c",
                &format!("{dir}/lib.a"),
                "-o",
                &image,
            ],
            true,
        );
        demand(&t, &format!("checked-{dir}"), LANES, &image, &[]);
        t.run(&format!("./{image}"), &[], true);
    }
    for (dir, one) in [
        (
            "only_add",
            SECOND.replace("v2.16b, v2.16b, v4.16b", "v2.16b, v4.16b, v2.16b"),
        ),
        ("only_xor", SECOND.replace("v1.4s, v0.4s", "v0.4s, v1.4s")),
    ] {
        assert_ne!(one, SECOND);
        t.write("ops.lsrk", &schedule(&one));
        build(&t, dir, LANES);
    }
    for (bad, reason) in [
        (
            SECOND.replace("v1.4s, v0.4s", "v1.4s, v2.4s"),
            "not definitionally equal",
        ),
        (
            SECOND.replace("hi v2.d[1]", "hi v0.d[1]"),
            "not definitionally equal",
        ),
        (SECOND.replace("v4.", "v8."), "expected full vector ADD"),
    ] {
        t.write("ops.lsrk", &schedule(&bad));
        let error = build(&t, "fail", LANES);
        assert!(
            error.contains(reason) && !error.contains("timeout"),
            "{error}"
        );
    }
}

#[test]
fn distinguish_required_import_from_required_leaf() {
    let t = Trial::new("linked-clear");
    t.write("store.lsrk", STORE);
    t.write(
        "entry.lsrk",
        r#"from "store.lsrk" import reset

@export_abi
pub fn clear(edit history:Slice[u32])->u32:
  facets no_gc, fuel
  certify no_alloc, no_trap
  return reset(edit history:)
"#,
    );
    t.write(
        "main.c",
        r#"#include "entry.h"
int main(void){ uint32_t words[32],r; return laser_clear((LaserMutSliceU32){words,32},&r); }
"#,
    );
    let base = ["--portable-blocks", "--codegen-group", "store,entry"];
    let leaf = ["--require-object-leaf", "entry.clear"];
    let call = ["--require-linked-call", "entry.clear=_bzero"];
    let mut local = base.to_vec();
    local.push("--group-no-builtins");
    build(&t, "runtime", &base);
    build(&t, "local", &local);
    for dir in ["local", "runtime"] {
        t.run(
            "clang",
            &[
                "-O2",
                &format!("-I{dir}"),
                "main.c",
                &format!("{dir}/lib.a"),
                "-o",
                &format!("{dir}.exe"),
            ],
            true,
        );
    }
    let ok = demand(&t, "seen", &base, "runtime.exe", &call);
    assert!(ok.contains(r#""indirect_symbol":"_bzero""#));
    assert!(ok.contains(r#""unchecked_public":["store.reset"]"#));
    assert!(ok.contains(r#""binding_verified":false"#));
    let kept = demand(
        &t,
        "kept",
        &base,
        "runtime.exe",
        &[
            "--inline-edge",
            "entry.clear=store.reset",
            "--require-linked-call",
            "entry.clear=_bzero",
        ],
    );
    assert!(kept.contains(r#""indirect_symbol":"_bzero""#));
    let inline = demand(&t, "stores", &local, "local.exe", &leaf);
    assert!(inline.contains(r#""group_extra_c_flags":["-fno-builtin"]"#));
    assert!(demand(&t, "fail", &base, "runtime.exe", &leaf).contains("relocation"));
    assert!(demand(&t, "fail", &local, "local.exe", &call).contains("import"));
    change(&t, "runtime.exe", "_laser_clear", true);
    assert!(demand(&t, "fail", &base, "changed", &call).contains("expected stub"));
    for args in [
        vec![],
        vec!["--require-linked-call", "entry.clear=_memset"],
        vec![
            "--require-linked-call",
            "entry.clear=_bzero,entry.clear=_bzero",
        ],
        vec!["--require-linked-call", "missing.run=_bzero"],
        [call, leaf].concat(),
    ] {
        demand(&t, "fail", &base, "runtime.exe", &args);
    }
    demand(&t, "fail", &local, "local/lib.a", &leaf);
    build(&t, "fail", &[base.to_vec(), call.to_vec()].concat());
    build(&t, "fail", &["--portable-blocks", "--group-no-builtins"]);
}

// @ref LLP 0049.016.004#revision — exact static multiplicity, including
// the case where two calls intentionally use the same assignment.
#[test]
fn bound_and_repeated_packets_in_one_linked_loop() {
    const BOUND: &str = include_str!("../../../../examples/crossing/audio/lanes/bound.in");
    let t = Trial::new("bound-pairs");
    t.write("entry.lsrk", ENTRY);
    t.write("main.c", CHECK);
    let again = BOUND
        .replace("  unsafe asm arm64 bind next_pair(v0=v3)\n", "")
        .replace("next_pair(", "fold(");
    for (dir, source, names, pattern) in [
        (
            "two",
            BOUND,
            "ops.fold,ops.next_pair",
            "entry.apply=ops.fold+ops.next_pair@14",
        ),
        (
            "same",
            &again[..],
            "ops.fold",
            "entry.apply=ops.fold+ops.fold@14",
        ),
    ] {
        t.write("ops.lsrk", source);
        let mut flags = [
            "--prove-asm",
            "--asm-only",
            names,
            "--codegen-group",
            "ops,entry",
            "--require-loop-words",
            pattern,
        ];
        build(&t, dir, &flags);
        let image = format!("{dir}.exe");
        t.run(
            "clang",
            &[
                "-O2",
                &format!("-I{dir}"),
                "main.c",
                &format!("{dir}/lib.a"),
                "-o",
                &image,
            ],
            true,
        );
        let report = demand(&t, &format!("checked-{dir}"), &flags, &image, &[]);
        assert!(report.contains(r#""packets":[{"provider":"ops.fold","byte_offset":"#));
        assert_eq!(
            report.contains(r#""instance_of":"fold","register_map":"v0=v3""#),
            dir == "two"
        );
        t.run(&format!("./{image}"), &[], true);
        if dir == "same" {
            flags[6] = "entry.apply=ops.fold";
            assert!(build(&t, "fail", &flags).contains("ambiguous"));
        } else {
            // Change only the second ADD's operand order in the manual
            // equivalent. Both versions prove, but the linked words differ.
            const QUAD: &str = include_str!("../../../../examples/crossing/audio/lanes/quad.in");
            t.write("ops.lsrk", &QUAD.replace("v3.4s, v1.4s", "v1.4s, v3.4s"));
            assert!(
                demand(&t, "fail", &flags, &image, &[]).contains("differs from object at byte")
            );
            t.write("ops.lsrk", &QUAD.replace("v3.", "v0."));
            assert!(build(&t, "fail", &flags).contains("identical words"));
            t.write("ops.lsrk", source);
            for (option, arg) in [("--unroll-loop", "ops.run=2"), ("--asm-for", "apply")] {
                let mut args = vec!["--prove-asm", "--require-loop-words", pattern, option, arg];
                args.extend(["--codegen-group", "ops,entry"]);
                assert!(build(&t, "fail", &args).contains("loop packet lists exclude"));
            }
            flags[6] = "entry.apply=ops.fold+ops.next_pair@1";
            assert!(build(&t, "fail", &flags).contains("exceeds 1"));
            flags[2] = "ops.fold";
            assert!(build(&t, "fail", &flags).contains("selected inline block for ops.next_pair"));
        }
    }
}

#[test]
fn ibex_count_swaps_inputs_scratch_and_outputs() {
    const WORDS: &str = include_str!("../../../../examples/ibex3/bytecode/words.lsrk");
    let t = Trial::new("bound-ibex");
    let count = WORDS.split_once("@export_abi").unwrap().0;
    let source = count.replacen(
        "  facets",
        concat!(
            "  unsafe asm arm64 bind right(x9=x13,x10=x14,v0=v4,v1=v5)\n",
            "  unsafe asm arm64 bind left(x9=x10,x10=x9,v0=v1,v1=v0)\n",
            "  facets"
        ),
        1,
    );
    t.write(
        "ops.lsrk",
        &format!(
            "{source}
pub fn total(data:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  let a=count(data:)
  let b=left(data:data.tail(4))
  return (a+%b)+%right(data:data.tail(8))
"
        ),
    );
    t.write(
        "entry.lsrk",
        "from \"ops.lsrk\" import total

pub fn sum(data:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  return total(data:)
",
    );
    let report = build(
        &t,
        "native",
        &[
            "--prove-asm",
            "--asm-only",
            "ops.count,ops.right,ops.left",
            "--codegen-group",
            "ops,entry",
        ],
    );
    assert_eq!(report.matches(r#""instance_of":"count""#).count(), 2);
    t.write(
        "count.c",
        r#"#include "entry.h"
#include <assert.h>
int main(void) {
    uint64_t words[12],total=0;
    for(unsigned i=0;i<12;i++){
        words[i]=UINT64_MAX-i*UINT64_C(0x15c90a356af7b37d);
        total+=__builtin_popcountll(words[i]);
    }
    for(unsigned n=0;n<=12;n++){
        uint64_t result=999;
        uint32_t code=laser_sum((LaserSliceU64){words,n},&result);
        if(n<12) assert(code && result==999);
        else assert(!code && result==total);
    }
}"#,
    );
    t.run(
        "clang",
        &["-O2", "-Inative", "count.c", "native/lib.a", "-o", "count"],
        true,
    );
    t.run("./count", &[], true);
}

// @ref LLP 0049.016.005#revision — direct the extraction without
// changing the portable or machine model or deleting the provider ABI.
#[test]
fn choose_a_public_caller_for_eight_packets() {
    let t = Trial::new("edge-words");
    t.write("entry.lsrk", ENTRY);
    t.write(
        "ops.lsrk",
        include_str!("../../../../examples/crossing/audio/lanes/sixteen.in"),
    );
    t.write("main.c", CHECK);
    let providers = "ops.fold+ops.next_pair+ops.third+ops.fourth";
    let pattern = format!("entry.apply={providers}+{providers}@56");
    let common = [
        "--prove-asm",
        "--asm-only",
        "ops.fold,ops.next_pair,ops.third,ops.fourth,ops.tail_pair",
        "--codegen-group",
        "ops,entry",
    ];
    build(&t, "baseline", &common);
    let mut args = common.to_vec();
    args.extend([
        "--inline-edge",
        "entry.apply=ops.run",
        "--require-loop-words",
        &pattern,
    ]);
    let report = build(&t, "edge", &args);
    assert!(report.contains(
        r#""inline_edges":[{"caller":"entry.apply","callee":"ops.run","status_assignments":1}]"#
    ));
    for name in [
        "entry.portable.lsrw",
        "ops.portable.lsrw",
        "ops.selection.lean",
        "ops.c",
        "ops.h",
        "entry.h",
    ] {
        assert_eq!(
            fs::read(t.0.join("baseline").join(name)).unwrap(),
            fs::read(t.0.join("edge").join(name)).unwrap(),
            "{name}"
        );
    }
    t.run(
        "clang",
        &["-O2", "-Iedge", "main.c", "edge/lib.a", "-o", "edge.exe"],
        true,
    );
    let evidence = demand(&t, "seen", &args, "edge.exe", &[]);
    assert!(evidence.contains(r#""policy":"call_free""#));
    t.run("./edge.exe", &[], true);
}

#[test]
fn inline_nested_ibex_count_without_changing_other_callers() {
    let t = Trial::new("edge-count");
    t.write(
        "words.lsrk",
        include_str!("../../../../examples/ibex3/bytecode/words.lsrk"),
    );
    let entry = r#"from "words.lsrk" import length

fn measure(data:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  return length(data:)

pub fn score(data:Slice[u64],bias:u64)->u64:
  facets no_gc, fuel
  certify no_alloc
  let first=measure(data:)
  let second=measure(data:data.tail(4))
  return (first+%second)+%bias

pub fn cold(data:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  return length(data:)
"#;
    t.write("entry.lsrk", entry);
    let flags = [
        "--prove-asm",
        "--asm-only",
        "words.count",
        "--codegen-group",
        "words,entry",
        "--inline-edge",
        "entry.score=entry.measure,entry.measure=words.length",
        "--require-object-leaf",
        "entry.score",
    ];
    let info = build(&t, "edge", &flags);
    assert!(info.contains(r#""callee":"entry.measure","status_assignments":2"#));
    let c = fs::read_to_string(t.0.join("edge/entry.c")).unwrap();
    assert_eq!(c.matches("[[clang::always_inline]]").count(), 3);
    assert!(
        !c.rsplit_once(" laser_cold(")
            .unwrap()
            .1
            .contains("always_inline")
    );
    t.write(
        "main.c",
        r#"#include "entry.h"
#include "words.h"
#include <assert.h>
int main(void) {
    uint64_t words[24],head=0,total=0;
    for(unsigned i=0;i<24;i++){
        words[i]=UINT64_MAX-i*UINT64_C(0x1495a356af7b37d);
        if(i<8) total+=__builtin_popcountll(words[i]);
        if(i==3) head=total;
    }
    for(unsigned n=0;n<=24;n++) {
        LaserSliceU64 x={words,n};
        uint64_t score=999, a=999, b=999;
        uint32_t code=laser_score(x,UINT64_MAX,&score);
        if(n<8) assert(code && score==999);
        else assert(!code && score==total-1);
        assert(laser_cold(x,&a)==laser_length(x,&b));
        assert(a==b && a==(n<4?999:head));
    }
}"#,
    );
    t.run(
        "clang",
        &["-O2", "-Iedge", "main.c", "edge/lib.a", "-o", "count.exe"],
        true,
    );
    demand(&t, "seen", &flags, "count.exe", &[]);
    t.run("./count.exe", &[], true);
    assert!(build(&t, "fail", &flags[..7]).contains("public caller entry.score"));
    let mut bad = flags;
    bad[6] = "entry.score=words.length";
    assert!(build(&t, "fail", &bad).contains("no emitted status call"));
    bad[6] = "entry.measure=words.length";
    assert!(build(&t, "fail", &bad).contains("must be a public export"));
    t.write(
        "entry.lsrk",
        &entry.replace("fn measure(", "pub fn measure("),
    );
    assert!(build(&t, "fail", &flags).contains("public caller entry.measure"));
}

#[test]
fn directed_diamond_keeps_contracts_and_separate_value_result() {
    let t = Trial::new("directed-diamond");
    t.write(
        "ops.lsrk",
        r#"pub fn guard(x:u32)->u32:
  facets no_gc
  requires x!=2
  return x
"#,
    );
    t.write(
        "entry.lsrk",
        r#"from "ops.lsrk" import guard

fn left(x:u32)->u32:
  facets no_gc
  return guard(x:)

fn right(x:u32)->u32:
  facets no_gc
  return guard(x:)

pub fn score(x:u32)->u32:
  facets no_gc
  let a=left(x:)
  let b=right(x:)
  return a+%b
"#,
    );
    let args = [
        "--portable-blocks",
        "--codegen-group",
        "ops,entry",
        "--inline-edge",
        "entry.score=entry.left,entry.score=entry.right,entry.left=ops.guard,entry.right=ops.guard",
        "--require-object-leaf",
        "entry.score",
        "--value-result",
        "entry.score",
    ];
    let report = build(&t, "ok", &args);
    assert_eq!(report.matches(r#""status_assignments":1"#).count(), 4);
    let source = fs::read_to_string(t.0.join("ok/entry.c")).unwrap();
    assert_eq!(source.matches("[[clang::always_inline]]").count(), 4);
    t.write(
        "main.c",
        r#"#include "entry.h"
#include <assert.h>
int main(void) {
    uint32_t x=42;
    assert(laser_score(2,&x)==LASER_TRAP_CONTRACT && x==42);
    assert(!laser_score(15,&x) && x==30);
}"#,
    );
    t.run(
        "clang",
        &["-Iok", "main.c", "ok/lib.a", "-o", "score"],
        true,
    );
    t.run("./score", &[], true);
    let mut value = args.to_vec();
    value.push("--value-calls");
    assert!(build(&t, "fail", &value).contains("excludes --value-calls"));

    let calls = |callee: &str| {
        (0..16)
            .map(|i| format!("  let t{i}={callee}(x:)\n"))
            .collect::<String>()
    };
    t.write("entry.lsrk",&format!("from \"ops.lsrk\" import guard\n\nfn left(x:u32)->u32:\n  facets no_gc\n{}  return t15\n\npub fn score(x:u32)->u32:\n  facets no_gc\n{}  return t15\n",calls("guard"),calls("left")));
    let mut overflow = args[..7].to_vec();
    overflow[4] = "entry.score=entry.left,entry.left=ops.guard";
    let error = build(&t, "fail", &overflow);
    assert!(
        error.contains("exceeds 256 requested call copies"),
        "{error}"
    );
    t.write("entry.lsrk", "pub fn score(x:u32)->u32:\n  return x\n");
    assert!(build(&t, "fail", &overflow).contains("checked K import graph"));
}

#[test]
fn directed_edit_keeps_failure_order_and_result_slot() {
    let t = Trial::new("directed-edit");
    t.write(
        "ops.lsrk",
        r#"pub fn put(edit data:Slice[u32],x:u32)->u32:
  facets no_gc, fuel
  requires x!=2
  data[0]=x
  return data[1]
"#,
    );
    t.write(
        "entry.lsrk",
        r#"from "ops.lsrk" import put

pub fn update(edit data:Slice[u32],x:u32)->u32:
  facets no_gc, fuel
  return put(edit data:,x:)
"#,
    );
    t.write(
        "main.c",
        r#"#include "entry.h"
#include <assert.h>
int main(void){
    uint32_t x[]={17,42},out=91;
    LaserMutSliceU32 a={x,1};
    assert(laser_update(a,2,&out)==LASER_TRAP_CONTRACT && x[0]==17 && out==91);
    assert(laser_update(a,3,&out)==LASER_TRAP_BOUNDS && x[0]==3 && out==91);
    a.len=2;
    assert(!laser_update(a,5,&out) && out==42 && x[0]==5);
}"#,
    );
    let mut args = vec![
        "--portable-blocks",
        "--force-all-checks",
        "--codegen-group",
        "ops,entry",
    ];
    for dir in ["control", "directed"] {
        if dir == "directed" {
            args.extend([
                "--inline-edge",
                "entry.update=ops.put",
                "--require-object-leaf",
                "entry.update",
            ]);
        }
        build(&t, dir, &args);
        t.run(
            "clang",
            &[
                &format!("-I{dir}"),
                "main.c",
                &format!("{dir}/lib.a"),
                "-o",
                "edit",
            ],
            true,
        );
        t.run("./edit", &[], true);
    }
}
