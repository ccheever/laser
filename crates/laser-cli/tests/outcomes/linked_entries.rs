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
