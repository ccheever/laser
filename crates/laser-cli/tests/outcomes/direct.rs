//! @ref LLP 0046#decision-rule — every control has a negative witness.
use super::{LASER, Trial};
use laser_syntax::compact::{self, Layout};

const BITS: &str = include_str!("../../../../examples/direct/bits.lsrk");
const LIVE: &str = include_str!("../../../../examples/ibex3/bytecode/live.lsrk");
const WINDOWS: &str = include_str!("../../../../examples/direct/windows.lsrk");
const PLACEMENT: &str = include_str!("../../../../examples/direct/placement.lsrk");
const DECODE: &str = include_str!("../../../../examples/ibex3/bytecode/decode.lsrk");

#[test]
fn formatting_preserves_requested_layout_words_and_operands() {
    for src in [
        BITS, DECODE, PLACEMENT, WINDOWS, LIVE, WORDS, TRANSFER, LANES, STORES,
    ] {
        let before = compact::lower_with_asm(src).unwrap();
        for layout in [Layout::Compact, Layout::Readable, Layout::Spaces] {
            let pretty = compact::format(src, layout).unwrap();
            assert_eq!(compact::lower_with_asm(&pretty).unwrap(), before);
        }
    }
}

#[test]
fn physical_layout_is_checked_after_resolution_and_in_bindings() {
    let t = Trial::new("record-layout");
    let src = "record Row size 16 align 8:\n  a:u8 at 0\n  b:u64 at 8\n@export_abi\npub fn row(x:u64) -> Row:\n  return Row(a:0,b:x)\n";
    let command = ["build", "layout.lsrk", "--release", "--emit-abi", "."];
    t.write("layout.lsrk", src);
    t.run(LASER, &command, true);
    let read = |ext: &str| std::fs::read_to_string(t.0.join(format!("layout.{ext}"))).unwrap();
    for ext in ["h", "c"] {
        let s = read(ext);
        for needle in [
            "sizeof(Row) == 16",
            "_Alignof(Row) == 8",
            "offsetof(Row, b) == 8",
        ] {
            assert!(s.contains(needle), "{ext} lacks {needle}");
        }
    }
    t.write(
        "consume.c",
        "#include \"layout.h\"\nint main(void) { Row rows[2] = {0}; return sizeof(rows) != 32; }\n",
    );
    t.run("clang", &["-std=c11", "consume.c", "-o", "consume"], true);
    t.run("./consume", &[], true);
    t.run(
        "rustc",
        &["--crate-type=lib", "--edition=2024", "layout.rs"],
        true,
    );
    let s = read("rs");
    for needle in [
        "align_of::<Row>() == 8",
        "offset_of!(Row, b) == 8",
        "size_of::<Row>() == 16",
    ] {
        assert!(s.contains(needle), "missing {needle}");
    }
    for (old, new) in [
        ("16", "15"),
        ("align 8", "align 4"),
        ("at 8", "at 0"),
        ("at 0", ""),
        ("u64 at 8", "usize at 8"),
        ("16", "4294967296"),
        ("at 0", "at 1"),
    ] {
        t.write("layout.lsrk", &src.replace(old, new));
        t.run(LASER, &["check", "layout.lsrk"], false);
    }
}

#[test]
fn proof_inputs_track_portable_edits_and_never_claim_a_proof() {
    let t = Trial::new("machine-proof");
    let query = ["query", "machine", "bits.lsrk", "shape", "--proof-input"];
    t.write("bits.lsrk", BITS);
    let plain = t.run(
        LASER,
        &["query", "machine", "bits.lsrk", "shape", "--json"],
        true,
    );
    assert!(!plain.contains("proof_input"));
    for mask in [15, 14] {
        t.write(
            "bits.lsrk",
            &BITS.replace("(desc>>4)&15", &format!("(desc>>4)&{mask}")),
        );
        let log = t.run(LASER, &query, true);
        assert!(log.contains(r#""equivalence":"unverified","linked":false"#));
        assert!(log.contains("0xd3441c00"));
        assert!(log.contains(&format!(
            r#""proof_input":{{"version":1,"params":["u64"],"returns":"u64","nodes":[["arg",0],["right",0,4],["lit",{mask}],["binary","band",1,2]],"result":3}}"#
        )), "{log}");
    }
    for (name, count, next) in [("reverse", 8, "[6, 5]"), ("population", 64, "[9, 10, 8]")] {
        let msg = t.run(
            LASER,
            &["query", "machine", "bits.lsrk", name, "--proof-input"],
            true,
        );
        assert_eq!(msg.matches(r#"["loop","#).count(), 1);
        assert!(
            msg.contains(&format!(r#"["loop",{count},"#)) && msg.contains(next),
            "{msg}"
        );
        assert!(msg.contains(r#""equivalence":"unverified""#));
    }
    t.write("bits.lsrk", WINDOWS);
    let log = t.run(
        LASER,
        &[
            "query",
            "machine",
            "bits.lsrk",
            "high64",
            "--proof-input",
            "--json",
        ],
        true,
    );
    for field in [
        r#""params":["Slice[u8]"],"returns":"u64""#,
        r#"["read",48],["read",56]"#,
        r#"["lit",9259542123273814144]"#,
        r#"["select","eq",16,17,18,19]"#,
        r#""result":20"#,
    ] {
        assert!(log.contains(field), "{log}");
    }
    let body = "fn shape(x:u64) -> u64:\n  unsafe asm arm64 block \"add x0, x0, x0\"\n  facets no_gc\n  var s=x\n  s=s+%s\n  return s\n";
    t.write("bits.lsrk", body);
    let log = t.run(LASER, &query, true);
    assert!(
        log.contains(r#"[["arg",0],["binary","add",0,0]],"result":1"#),
        "{log}"
    );
    let narrow = body.replace("var s=x", "let unused:u32=0\n  var s=x");
    t.write("bits.lsrk", &narrow);
    assert!(t.run(LASER, &query, false).contains("u64"));
    let huge = body.replace("  s=s+%s\n", &"  s=s+%s\n".repeat(256));
    t.write("bits.lsrk", &huge);
    assert!(t.run(LASER, &query, false).contains("256 nodes"));
}

#[test]
fn machine_reports_source_evidence_and_refuses_unsupported_effects() {
    let t = Trial::new("machine-query");
    let command = ["query", "machine", "bits.lsrk", "population", "--json"];
    t.write("bits.lsrk", BITS);
    let report = t.run(LASER, &command, true);
    for field in [
        r#""evidence":"source""#,
        r#""linked":false"#,
        r#""read_bytes":16"#,
        r#""write_bytes":0"#,
        r#""expected_word":"0x3dc00007""#,
        r#""v7""#,
    ] {
        assert!(report.contains(field), "{report}");
    }
    t.run(LASER, &["query", "machine", "bits.lsrk", "missing"], false);
    t.run(
        LASER,
        &["query", "machine", "bits.lsrk", "population", "--asm"],
        false,
    );
    for (old, new) in [
        ("0xdac00c00", "0xdac00c01"),
        (" 0xd65f03c0", ""),
        ("rev x0, x0", "rev x0, x9"),
        ("add x15", "adcs x15"),
        ("mul x14", "mul x18"),
        ("x0, x5", "x0, sp"),
        ("rev x0, x0", "rev x0, x0; ret"),
        ("rev x0, x0", "ret"),
        ("ldr q7, [x0]", "ldr q7, [x0, #16]"),
        ("ldr q7, [x0]", "str q7, [x0]"),
        ("ldr q7, [x0]", "rev x0, x0"),
        ("cnt v6.16b", "cnt v6.8b"),
        ("v5.b[0]", "v5.b[1]"),
        ("v2.b[15]", "v2.b[16]"),
        ("cnt v6.16b, v7.16b", "cnt v6.16b, v6.16b"),
        ("read_u64_le(8)", "read_u64_le(7)"),
        ("read_u64_le(0)", "read_u64_le(8)"),
        ("b+%c", "b+c"),
        ("word>>8", "word>>i"),
        (
            "facets no_gc, fuel",
            "facets no_gc, fuel\n  certify no_trap",
        ),
    ] {
        assert!(BITS.contains(old));
        t.write("bits.lsrk", &BITS.replace(old, new));
        let log = t.run(LASER, &command, false);
        assert!(!log.contains("expected_word"), "{new}: {log}");
    }
}

#[test]
fn named_record_hint_keeps_external_symbol_and_rejects_ignored_requests() {
    let t = Trial::new("named-inline");
    t.write("decode.lsrk", DECODE);
    let command = [
        "build",
        "decode.lsrk",
        "--lean",
        "--release",
        "--emit-abi",
        ".",
        "--json",
        "--inline-record",
    ];
    let run = |args: &[&str], ok| t.run(LASER, &[command.as_slice(), args].concat(), ok);
    let s = run(&["decode_inst"], true);
    assert!(
        s.contains(r#""trusted_inline_record_hints":["decode_inst"]"#),
        "{s}"
    );
    let generated = std::fs::read_to_string(t.0.join("decode.c")).unwrap();
    assert_eq!(
        generated
            .matches("__attribute__((always_inline)) uint32_t laser_decode_inst(")
            .count(),
        2
    );
    for args in [
        &["decode_inst", "--inline-records"][..],
        &["absent"],
        &["signed"],
        &[],
        &["decode_inst", "--inline-record", "decode_inst"],
    ] {
        run(args, false);
    }
}

#[test]
fn blocks_exclude_return_and_account_for_all_early_writes() {
    let t = Trial::new("block-abi");
    let src = BITS
        .replace("arm64 fixed", "arm64 block")
        .replace(" \"ret\"", "")
        .replace(" 0xd65f03c0", "");
    t.write("bits.lsrk", &src);
    let query = ["query", "machine", "bits.lsrk", "ordered", "--json"];
    let log = t.run(LASER, &query, true);
    assert!(log.contains(r#""scope":"block""#) && log.contains(r#""expected_code_bytes":20"#));
    let (beam, variants) = compact::lower_with_asm(&src).unwrap();
    let m = laser_ir::elaborate_source("bits", &beam);
    let code = laser_emit_c::emit_assembly(&m, &variants, "arm64", true, Default::default())
        .unwrap()
        .c_source;
    assert!(
        code.contains(r#""+&r"(kr0), "+&r"(kr1) : "r"(kr2), "r"(kr3), "r"(kr4), "r"(kr5) : "x6""#)
    );
    assert!(code.contains(r#""+&r"(kr0) : : "memory", "v5", "v6", "v7""#));
    assert!(code.contains(r#""+&r"(kr0) : "r"(kr1) : "cc", "x7""#));
    assert!(code.contains(r#""+&r"(kr0) : "r"(kr1) : "cc", "x2""#));
    assert!(!code.contains("naked, noinline"));
    // A flag producer can have no scratch clobbers and no flag consumers.
    let sum = "pub fn sum(a,b:u64) -> u64:\n  unsafe asm arm64 block \"adds x0, x0, x1\"\n  facets no_gc\n  return a+%b\n";
    let (beam, variants) = compact::lower_with_asm(sum).unwrap();
    let m = laser_ir::elaborate_source("sum", &beam);
    let code = laser_emit_c::emit_assembly(&m, &variants, "arm64", true, Default::default())
        .unwrap()
        .c_source;
    assert!(code.contains(r#""+&r"(kr0) : "r"(kr1) : "cc");"#), "{code}");
    for bad in [
        src.replace("rev x0, x0", "ret"),
        src.replace("0xdac00c00", "0xdac00c00 0xd65f03c0"),
        src.replace("rev x0, x0", ""),
        src.replace("sub x0, x0, x1", "sub x0, x0, x9"),
    ] {
        t.write("bits.lsrk", &bad);
        t.run(LASER, &query, false);
    }
}

#[test]
fn private_inline_operands_drive_the_query_and_both_native_modes() {
    let t = Trial::new("block-map");
    t.write("mapped.lsrk", PLACEMENT);
    let query = ["query", "machine", "mapped.lsrk", "difference", "--json"];
    let log = t.run(LASER, &query, true);
    assert!(
        log.contains(r#""inputs":["x12:u64", "x15:u64", "x7:u64", "x10:u64", "x9:u64", "x4:u64"]"#)
    );
    assert!(log.contains(r#""output":"x6:u64","inline_requested":true"#));
    let view = t.run(
        LASER,
        &["query", "machine", "mapped.lsrk", "last_byte", "--json"],
        true,
    );
    assert!(view.contains(r#""inputs":["x11:base"],"output":"x11:u64""#));
    assert!(view.contains(r#""expected_word":"0x3dc00163""#));
    let (beam, variants) = compact::lower_with_asm(PLACEMENT).unwrap();
    let (m, _) = laser_ir::elaborate_k("mapped", &beam, &[], None);
    for check in [false, true] {
        let code = laser_emit_c::emit_assembly(&m, &variants, "arm64", check, Default::default())
            .unwrap()
            .c_source;
        for helper in ["difference", "last_byte", "lower"] {
            let header = format!("static LASER_ALWAYS_INLINE uint32_t laser_{helper}(");
            assert_eq!(code.matches(&header).count(), 2);
        }
        for part in [
            r#"kr12 __asm__("x12") = (uint64_t)(uintptr_t)l_0;"#,
            r#"kr6 __asm__("x6");"#,
            r#""+&r"(kr12), "=&r"(kr6) : "r"(kr15), "r"(kr7), "r"(kr10), "r"(kr9), "r"(kr4) : "x8""#,
            r#""+&r"(kr2) : "r"(kr13) : "cc", "x14""#,
            r#""+&r"(kr11) : : "memory", "v3""#,
            "uint64_t result = kr6;",
            "uint64_t result = kr11;",
        ] {
            assert!(code.contains(part), "{part}");
        }
    }
    for args in ["", "a,b,c,d,e,f,g:u64"] {
        let src = PLACEMENT.replacen("a,b,c,d,e,f: u64", args, 1);
        t.write("mapped.lsrk", &src);
        for cmd in [&query[..], &["build", "mapped.lsrk", "--asm"]] {
            let message = t.run(LASER, cmd, false);
            assert!(
                !message.contains("panicked") && !message.is_empty(),
                "{message}"
            );
        }
    }
    for (old, new, why) in [
        ("inputs x12 x15", "inputs x12 x12", "duplicate input"),
        ("inputs x12 x15", "inputs x15", "input registers"),
        ("inputs x12 x15", "inputs x16 x15", "number in 0..16"),
        ("output x6", "output x16", "number in 0..16"),
        ("output x6", "output x0", "initialize x0"),
        ("x6, x12, x15", "x6, x0, x15", "initialized integer"),
        ("x6, x12, x15", "x6, x6, x15", "initialized integer"),
        ("[x11]", "[x0]", "declared view"),
        ("umov w11", "umov w0", "initialize x11"),
        (
            "ldr q3, [x11]",
            r#"orr x2, x11, x11" "ldr q3, [x11]"#,
            "initialized integer",
        ),
        ("fn difference", "pub fn difference", "private K function"),
        ("block inline inputs", "fixed inputs", "maps require"),
    ] {
        let src = PLACEMENT.replacen(old, new, 1);
        assert_ne!(src, PLACEMENT);
        t.write("mapped.lsrk", &src);
        let message = t.run(LASER, &query, false);
        assert!(message.contains(why), "{new} {message}");
    }
}

#[test]
fn named_register_outputs_are_total_and_compared_before_publication() {
    const RESULTS: &str = include_str!("../../../../examples/direct/results.lsrk");
    let t = Trial::new("named-registers");
    let query = ["query", "machine", "multi.lsrk", "parts", "--proof-input"];
    t.write("multi.lsrk", RESULTS);
    let log = t.run(LASER, &query, true);
    for item in [
        r#""record":"Parts","outputs":[{"field":"width","register":"x10","type":"u64"}"#,
        r#""field":"opcode","register":"x9""#,
        r#""u64_fields":["width", "shape", "opcode"]"#,
        r#""results":[2, 5, 8]"#,
        r#""equivalence":"unverified""#,
    ] {
        assert!(log.contains(item), "{log}");
    }
    assert!(!log.contains(r#""output":"#));
    let (beam, variants) = compact::lower_with_asm(RESULTS).unwrap();
    let (m, _) = laser_ir::elaborate_k("multi", &beam, &[], None);
    for check in [false, true] {
        let code = laser_emit_c::emit_assembly(&m, &variants, "arm64", check, Default::default())
            .unwrap()
            .c_source;
        for part in [
            r#""+&r"(kr9), "=&r"(kr10), "=&r"(kr11)"#,
            r#""+&r"(kr10), "+&r"(kr8), "=&r"(kr5) : "r"(kr1), "r"(kr3), "r"(kr6), "r"(kr12)"#,
            r#""+&r"(kr12), "=&r"(kr13) : : "memory", "v3""#,
            "result.width = saved10;",
            "result.shape = saved11;",
            "result.opcode = saved9;",
        ] {
            assert!(code.contains(part), "{part}");
        }
        let capture = code.split_once("uint64_t saved11 = kr11;").unwrap().1;
        let (before, _) = capture.split_once("*out_ret = result;").unwrap();
        assert!(before.contains("result.width = saved10;"));
        for field in ["width", "shape", "opcode"] {
            assert_eq!(
                check,
                before.contains(&format!("result.{field} != expected.{field}"))
            );
        }
    }
    for (old, new, why) in [
        ("opcode x9 width", "shape x9 width", "repeated result"),
        ("opcode x9 width", "opcode x10 width", "duplicate output"),
        ("opcode x9 width", "other x9 width", "Parts.opcode"),
        (
            "shape x11 \"ubfx",
            "shape x11 bad \"ubfx",
            "missing output register",
        ),
        (
            "outputs opcode",
            "outputs extra x15 opcode",
            "initialize x15",
        ),
        (
            "outputs p x15",
            "outputs extra x0 other x1 one x2 p x15",
            "2–8",
        ),
        ("fn parts(", "pub fn parts(", "private K function"),
        ("opcode x9 width", "opcode x15 width", "initialize x15"),
        ("opcode x9 width", "opcode x16 width", "number in 0..16"),
        ("opcode x9 width", "width", "Parts.opcode"),
        ("outputs opcode x9 width x10", "outputs", "2–8"),
        (
            "outputs opcode x9 width x10 shape x11",
            "output x9",
            "named outputs",
        ),
        ("umov w12", "umov w2", "initialize x12"),
        (" -> Parts:", " -> u64:", "named outputs"),
        (" -> Parts:", " -> u8:", "assembly results"),
        (
            "return Parts(width:desc&15,shape:(desc>>4)&15,opcode:(desc>>8)&255)",
            "let p=Parts(width:desc&15,shape:(desc>>4)&15,opcode:(desc>>8)&255)\n  return p",
            "literal",
        ),
    ] {
        let src = RESULTS.replacen(old, new, 1);
        assert_ne!(src, RESULTS);
        t.write("multi.lsrk", &src);
        let msg = t.run(LASER, &query, false);
        assert!(msg.contains(why) && !msg.contains("panicked"), "{msg}");
    }
    let sample = r#"record Pair:
  left: u64
  right: u32

fn parts(x:u64) -> Pair:
  unsafe asm arm64 block inputs x0 outputs left x0 right x1 "add x1, x0, x0"
  facets no_gc
  return Pair(left:x,right:0)
"#;
    t.write("multi.lsrk", sample);
    assert!(t.run(LASER, &query, false).contains("Pair.right"));
    let extra = sample
        .replace("right: u32", "right: u64")
        .replace("left x0", "other x2 left x0")
        .replace("\"add x1", "\"add x2, x0, x0\" \"add x1");
    t.write("multi.lsrk", &extra);
    assert!(t.run(LASER, &query, false).contains("extra output"));
}

#[test]
fn machine_windows_cover_the_same_prefix_as_the_portable_body() {
    let t = Trial::new("window");
    let query = ["query", "machine", "window.lsrk", "high64", "--json"];
    t.write("window.lsrk", WINDOWS);
    let log = t.run(LASER, &query, true);
    for field in [
        r#""read_bytes":64"#,
        "0x3dc00d23",
        "0x4ea21c63",
        "0x6e30a885",
    ] {
        assert!(log.contains(field), "{log}");
    }
    let (beam, variants) = compact::lower_with_asm(WINDOWS).unwrap();
    let (m, _) = laser_ir::elaborate_k("window", &beam, &[], None);
    for check in [false, true] {
        let c = laser_emit_c::emit_assembly(&m, &variants, "arm64", check, Default::default())
            .unwrap()
            .c_source;
        let guard = c.find(".len < 64u) return LASER_TRAP_BOUNDS;").unwrap();
        let block = c.find("ldr q3, [x9, #48]").unwrap();
        assert!(guard < block);
        assert!(c[block..].contains(r#""memory", "v0", "v1", "v2", "v3", "v4", "v5""#));
    }
    for (old, new, why) in [
        ("#48]", "#32]", "duplicate 16-byte"),
        ("#48]", "#64]", "byte offset"),
        ("#48]", "#24]", "byte offset"),
        ("#48]", "#0]", "byte offset"),
        ("#48]", "#48]!", "byte offset"),
        ("x9, #48", "x0, #48", "declared view"),
        (r#""ldr q1, [x9, #16]" "#, "", "16 initialized"),
        (
            r#""ldr q1, [x9, #16]" "#,
            r#""orr v1.16b, v3.16b, v3.16b" "#,
            "without gaps",
        ),
        (
            "ldr q0, [x9]",
            r#"umov w9, v3.b[0]" "ldr q0, [x9]"#,
            "live view",
        ),
        (
            "ldr q0, [x9]",
            r#"umov w8, v3.b[0]" "rev x9, x8" "ldr q0, [x9]"#,
            "live view",
        ),
        ("v3.16b, v2.16b", "v3.16b, v7.16b", "16 initialized"),
        ("orr v3.16b", "orr v3.8b", "shape"),
        ("umaxv b5", "umaxv b8", "0..8"),
        ("umaxv b5", "umaxv h5", "shape"),
        ("v5.b[0]", "v5.b[1]", "undefined byte"),
        (
            "umov w10, v5",
            r#"orr v5.16b, v4.16b, v5.16b" "umov w10, v5"#,
            "16 initialized",
        ),
        ("read_u64_le(56)", "read_u64_le(8)", "unconditional"),
        ("let h=data.read_u64_le(56)", "let h=g", "unconditional"),
        (
            "let h=data.read_u64_le(56)",
            "let h=data.read_u64_le(56)\n  let extra=data.read_u64_le(64)",
            "total unsigned",
        ),
    ] {
        let src = WINDOWS.replacen(old, new, 1);
        assert_ne!(src, WINDOWS);
        t.write("window.lsrk", &src);
        let log = t.run(LASER, &query, false);
        assert!(log.contains(why), "{new} {log}");
    }
}

#[test]
fn fixed_immediates_and_selects_are_typed_before_selection() {
    let t = Trial::new("typed-select");
    let query = ["query", "machine", "bits.lsrk", "minimum", "--json"];
    t.write("bits.lsrk", BITS);
    let log = t.run(LASER, &query, true);
    assert!(log.contains(r#""reads_nzcv":true,"writes_nzcv":true"#));
    for word in ["0xeb010007", "0x9a813000"] {
        assert!(log.contains(word));
    }
    for (old, new, reason) in [
        ("#4, #4", "#63, #2", "expected a number"),
        ("#4, #4", "#1, #0", "positive field width"),
        ("#4, #4", "#0, #65", "expected a number"),
        ("#4, #4", "#0, #08", "expected a number"),
        ("#17", "#-1", "expected a number"),
        ("#17", "#64", "expected a number"),
        ("#17", "17", "decimal immediate"),
        ("#17", "#2; ret", "expected a number"),
        ("#17", "#18446744073709551616", "expected a number"),
        (
            "x3, x7, #7",
            "x3, x8, #7",
            "x8 is not an initialized integer",
        ),
        (
            "ldr q2, [x0]",
            "lsl x2, x0, #0",
            "x0 is not an initialized integer",
        ),
        ("subs x7", "sub x7", "needs an earlier"),
        ("x1, lo", "x1, al", "expected eq"),
        ("x1, lo", "x1, mi", "expected eq"),
        ("x1, lo", "x9, lo", "x9 is not an initialized integer"),
        (
            "x0, x1, lo",
            "x9, x1, lo",
            "x9 is not an initialized integer",
        ),
        ("x2, hs", "x2, ls", "last flag writer"),
        ("x2, hs", "x2, hi", "last flag writer"),
        (
            "subs x7, x0, x1\" \"csel x0, x0, x1, lo",
            "subs x7, x0, x1\" \"adds x7, x0, x1\" \"lsr x7, x7, #1\" \"csel x0, x0, x1, hi",
            "last flag writer",
        ),
        (
            "subs x7, x0, x1\" \"csel x0, x0, x1, lo",
            "subs x7, x0, x1\" \"adds x7, x0, x1\" \"lsr x7, x7, #1\" \"csel x0, x0, x1, ls",
            "last flag writer",
        ),
        (
            "if sum<a:",
            "if sum<a+b:",
            "fixed body needs total unsigned operations",
        ),
        (
            "if sum<a:",
            "if a+b<sum:",
            "fixed body needs total unsigned operations",
        ),
        (
            "if sum<a:",
            "if b<a: return a\n  if sum<a:",
            "fixed body needs total unsigned operations",
        ),
        (
            "if sum<a:",
            "if sum<a:\n    let extra=b",
            "fixed body needs total unsigned operations",
        ),
        (
            "return a\n  else:",
            "return a+b\n  else:",
            "fixed body needs total unsigned operations",
        ),
        (
            "return sum",
            "return a+b",
            "fixed body needs total unsigned operations",
        ),
    ] {
        assert!(BITS.contains(old));
        t.write("bits.lsrk", &BITS.replacen(old, new, 1));
        let log = t.run(LASER, &query, false);
        assert!(
            log.contains(reason) && !log.contains("expected_word"),
            "{old} -> {new}: {log}"
        );
    }
}

#[test]
fn machine_exit_must_be_exclusive_even_in_constructed_ir() {
    // drops.rs stops at the first unconditional return. Insert one after
    // elaboration to test the validator independently of that simplification.
    let (beam, variants) = compact::lower_with_asm(BITS).unwrap();
    let (mut m, _) = laser_ir::elaborate_k("bits", &beam, &[], None);
    assert!(!m.has_errors());
    let f = m.functions.iter_mut().find(|f| f.name == "shape").unwrap();
    f.body.insert(0, f.body.last().unwrap().clone());
    assert!(laser_emit_c::emit_assembly(&m, &variants, "arm64", true, Default::default()).is_err());
}

const SCRATCH: &str = include_str!("../../../../examples/direct/scratch.lsrk");

#[test]
fn aligned_scratch_rejects_invalid_requests_and_escapes() {
    let t = Trial::new("scratch-rejections");
    let check = ["check", "scratch.lsrk"];
    t.write("scratch.lsrk", SCRATCH);
    t.run(
        LASER,
        &[
            "query",
            "layout",
            "scratch.lsrk",
            "Work",
            "--target",
            "wasm32",
        ],
        false,
    );
    let error = t.run(
        LASER,
        &["check", "scratch.lsrk", "--target", "wasm32"],
        false,
    );
    assert!(error.contains("64-bit native"), "{error}");
    for (old, new) in [
        ("align 64", "align 48"),
        ("align 64", "align 2"),
        ("at 64", "at 60"),
        ("at 0", "at 64"),
        ("size 128", "size 112"),
        ("fn fresh", "pub fn fresh"),
        ("fn touch", "pub fn touch"),
        ("record Work", "pub record Work"),
        ("u8,48", "u8,4096"),
        (
            "var s=fresh()",
            "var rows:FixedArray[Work,3]=fixed_new()\n  var s=fresh()",
        ),
    ] {
        t.write("scratch.lsrk", &SCRATCH.replace(old, new));
        t.run(LASER, &check, false);
    }
    t.write(
        "scratch.lsrk",
        &format!("{SCRATCH}\nrecord Boxed:\n  work:Work\n"),
    );
    t.run(LASER, &check, false);
    t.write(
        "scratch.lsrk",
        &format!("{SCRATCH}\nsum Opt:\n  Empty\n  Some(value:Work)\n"),
    );
    t.run(LASER, &check, false);
    for (n, size, ok) in [(4096, 4096, true), (4097, 4160, false)] {
        t.write("scratch.lsrk",&format!("record Block size {size} align 64:\n  a:FixedArray[u8,{n}] at 0\npub fn sample() -> u32:\n  return 1\n"));
        let text = t.run(LASER, &check, ok);
        if !ok {
            assert!(text.contains("4096"), "{text}");
        }
    }
    let beam = compact::lower(SCRATCH).unwrap();
    assert!(laser_ir::elaborate_source("open", &beam).has_errors());
    let (mut m, _) = laser_ir::elaborate_k("scratch", &beam, &[], None);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m.validate_record_slots().unwrap();
    let original = m.records[0].layout_request.take();
    assert!(m.validate_record_slots().is_err());
    m.closed_calls = false;
    assert!(m.validate_record_slots().is_err());
    m.records[0].layout_request = original;
    m.closed_calls = true;
    let id = m.records[0].id;
    use laser_ir::Ty;
    for ty in [
        Ty::Ptr32(id),
        Ty::RootSlot(id),
        Ty::ArenaHandle(id),
        Ty::Pool(id),
        Ty::Arena(id),
    ] {
        let mut altered = m.clone();
        altered.functions[0].ret_ty = ty;
        assert!(altered.validate_record_slots().is_err());
    }
    m.externs.push(("outside".to_string(), Default::default()));
    assert!(m.validate_record_slots().is_err());
    m.externs.clear();
    m.records[0].align = 32;
    assert!(m.validate_record_slots().is_err());
    m.records[0].align = 64;
    m.records[0].fields[1].offset = 47;
    assert!(m.validate_record_slots().is_err());
    m.records[0].fields[1].offset = 48;
    m.closed_calls = false;
    assert!(m.validate_record_slots().is_err());
}

#[test]
#[cfg(all(
    target_pointer_width = "64",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
fn materialized_buffers_have_the_requested_alignment() {
    #[repr(C, align(64))]
    struct RustWork {
        hot: [u8; 48],
        gap: [u8; 16],
        next: [u32; 12],
    }
    assert_eq!(std::mem::size_of::<RustWork>(), 128);
    assert_eq!(std::mem::offset_of!(RustWork, next), 64);
    let t = Trial::new("aligned-stack");
    for alignment in [16, 32, 64] {
        let mut src = SCRATCH.replace("align 64", &format!("align {alignment}"));
        if alignment == 16 {
            src = src.replace("size 128", "size 112");
        }
        t.write("scratch.lsrk", &src);
        t.run(
            LASER,
            &[
                "build",
                "scratch.lsrk",
                "--release",
                "--emit-abi",
                ".",
                "--force-all-checks",
                "--lean",
            ],
            true,
        );
        let c = std::fs::read_to_string(t.0.join("scratch.c")).unwrap();
        for suffix in ["h", "rs"] {
            let text = std::fs::read_to_string(t.0.join(format!("scratch.{suffix}"))).unwrap();
            assert!(!text.contains("Work"));
        }
        // Capture a materialized K local at the actual edit boundary, through
        // a separately compiled witness. Do not infer placement from alignof.
        let marker = "static uint32_t laser_touch(Work * l_0, uint32_t l_1, uint32_t *out_ret) {";
        assert!(c.contains(marker));
        t.write("instrument.c",&c.replace(marker,&format!("extern void observe(const void*, const void*);\n{marker}\nobserve(l_0, &l_0->next);")));
        t.write(
            "witness.c",
            r#"#include "scratch.h"
static int observed;
void observe(const void *base, const void *second) {
    observed = (uintptr_t)base % ALIGNMENT == 0 &&
        (uintptr_t)second - (uintptr_t)base == 64;
}
int main(void) {
    uint32_t result = 0;
    return laser_sample(0x1234, &result) || result != 0x1200 || !observed;
}"#,
        );
        for level in ["-O0", "-O2"] {
            t.run(
                "clang",
                &[
                    level,
                    "-std=c11",
                    &format!("-DALIGNMENT={alignment}"),
                    "instrument.c",
                    "witness.c",
                    "-o",
                    "witness",
                ],
                true,
            );
            t.run("./witness", &[], true);
        }
    }
}

#[test]
fn machine_loop_captures_local_identities_and_updates_in_order() {
    let t = Trial::new("loop-captures");
    let src = r#"fn f(x:u64) -> u64:
  unsafe asm arm64 block "add x0, x0, x0"
  facets no_gc, fuel
  var a=x
  var b=x
  var c:u64=12
  for i in 0..<1:
    let prev=a
    a=b+%a
    b=prev
    c=b
    a=a-%b
  return a+%c
"#;
    let query = ["query", "machine", "entry.lsrk", "f", "--proof-input"];
    t.write("entry.lsrk", src);
    let msg = t.run(LASER, &query, true);
    for piece in [
        r#"["loop",1,[0, 0, 1],[["binary","add",1,0],["binary","sub",3,0]],[4, 0, 0]]"#,
        r#"["slot",2,1],["slot",2,2],["binary","add",2,4]"#,
    ] {
        assert!(msg.contains(piece), "{msg}");
    }
    for (edit, why) in [
        ("    let extra:u32=1\n".into(), "u64"),
        ("    let j=i\n".into(), "counter"),
        ("    a=a+%b\n".repeat(243), "256 nodes"),
    ] {
        t.write(
            "entry.lsrk",
            &src.replace("    let prev", &(edit + "    let prev")),
        );
        let log = t.run(LASER, &query, false);
        assert!(log.contains(why), "{log}");
    }
    t.write(
        "entry.lsrk",
        &src.replace(
            "    let prev",
            &("    a=a+%b\n".repeat(242) + "    let prev"),
        ),
    );
    t.run(LASER, &query, true);
}

#[test]
fn machine_halfword_has_two_defined_bytes_and_invalidates_stale_state() {
    let src = LIVE.replace("  certify no_alloc\n", "");
    let t = Trial::new("halfword");
    let q = ["query", "machine", "live.lsrk", "count", "--proof-input"];
    for (src, word) in [
        (src.clone(), "0x0e023c0a"),
        (src.replace("v0.h[0]", "v0.b[0]"), "0x0e013c0a"),
        (src.replace("v0.h[0]", "v0.b[1]"), "0x0e033c0a"),
        (src.replace("v0.h[0]", "v1.h[0]"), "0x0e023c2a"),
    ] {
        t.write("live.lsrk", &src);
        let log = t.run(LASER, &q, true);
        assert!(
            log.contains(word) && log.contains("0x6e303800") && log.contains("0x4e218400"),
            "{log}"
        );
    }
    for (old, new) in [
        ("v0.h[0]", "v0.b[2]"),
        ("v0.h[0]", "v0.h[1]"),
        ("uaddlv h0", "addv b0"),
        ("uaddlv h0", "saddlv h0"),
        ("v0.h[0]", "v2.h[0]"),
        ("add v0.16b", "add v0.8b"),
        ("add v0.16b", "add v8.16b"),
        ("uaddlv h0", "uaddlv h8"),
        ("umov w10", r#"cnt v1.16b, v0.16b" "umov w10"#),
        ("ldr q1", r#"umov w9, v0.h[0]" "ldr q1"#),
    ] {
        t.write("live.lsrk", &src.replace(old, new));
        t.run(LASER, &q, false);
    }
}

const WORDS: &str = include_str!("../../../../examples/ibex3/bytecode/words.lsrk");

#[test]
fn paired_loads_keep_units_ranges_and_both_results() {
    let t = Trial::new("word-pair");
    let src = WORDS.replace("  certify no_alloc\n", "");
    t.write("view.lsrk", &src);
    let query = ["query", "machine", "view.lsrk", "count", "--proof-input"];
    let text = t.run(LASER, &query, true);
    for field in [
        r#""read_bytes":32,"element_bytes":8,"prefix_elements":4"#,
        r#""expected_word":"0xad400520""#,
        r#""params":["Slice[u64]"]"#,
        r#"["read",3]"#,
    ] {
        assert!(text.contains(field), "{text}");
    }
    let (beam, variants) = compact::lower_with_asm(&src).unwrap();
    let (m, _) = laser_ir::elaborate_k("view", &beam, &[], None);
    for check in [false, true] {
        let c = laser_emit_c::emit_assembly(&m, &variants, "arm64", check, Default::default())
            .unwrap()
            .c_source;
        assert_eq!(c.matches(".len < 4u) return LASER_TRAP_BOUNDS;").count(), 2);
        assert!(
            c.contains(r#""+&r"(kr9) : : "memory", "x10", "x11", "x12""#),
            "{c}"
        );
    }
    for (old, new, why) in [
        ("ldp q0, q1", "ldp q0, q0", "distinct"),
        ("ldp q0, q1", "ldp q0, x1", "q register"),
        ("ldp q0, q1", "ldp q0, q8", "0..8"),
        ("ldp x9, x12", "ldp x9, x9", "distinct"),
        ("ldp x9, x12", "ldp x9, x16", "0..16"),
        ("ldp x10, x11", "ldp x10, x9", "live view"),
        ("ldp x10, x11", "ldp x9, x11", "live view"),
        ("q1, [x9]", "q1, [x9, #48]", "exceeds"),
        ("q1, [x9]", "q1, [x9]!", "declared view"),
        ("q1, [x9]", "q1, [x9], #32", "declared view"),
        ("q1, [x9]", "q1, [x9, #-16]", "byte offset"),
        ("q1, [x9]", r#"q1, [x9]" "ldr q2, [x9, #16]"#, "duplicate"),
        ("x11, [x9, #16]", "x11, [x9, #8]", "byte offset"),
        ("x11, [x9, #16]", "x11, [x9, #32]", "without gaps"),
        ("x11, [x9, #16]", "x11, [x9]", "duplicate"),
        ("x11, [x9, #16]", "x11, [x8, #16]", "declared view"),
        ("a=data[0]", "a=data[1]", "unconditional"),
        ("d=data[3]", "d=data[4]", "unconditional"),
        (
            "d=data[3]",
            "d=data[3]\n  let more=data[4]",
            "total unsigned",
        ),
    ] {
        let bad = src.replacen(old, new, 1);
        assert_ne!(src, bad);
        t.write("view.lsrk", &bad);
        let err = t.run(LASER, &query, false);
        assert!(err.contains(why), "{new} {err}");
    }
}

#[test]
fn machine_queries_inspect_requested_certificates_without_granting_them() {
    let t = Trial::new("inspect-requests");
    let query = ["query", "machine", "words.lsrk", "count", "--proof-input"];
    t.write("words.lsrk", WORDS);
    let json = t.run(LASER, &query, true);
    assert!(json.contains(r#""unchecked_no_alloc":["count", "length", "total", "joined", "empty", "empties", "by_value"]"#), "{json}");
    assert!(json.contains(&laser_sunfish::blake3_hex(WORDS.as_bytes())));
    assert!(json.contains(r#""equivalence":"unverified""#));
    let human = t.run(LASER, &query[..4], true);
    assert!(human.contains("\nUnchecked no_alloc requests"));
    assert!(human.contains("4 elements of 8 bytes"));
    assert_eq!(std::fs::read_dir(&t.0).unwrap().count(), 1);
    // A source query can describe an incorrect calculation.
    let wrong = WORDS.replace("orr x9, x9, x10", "eor x9, x9, x10");
    t.write("words.lsrk", &wrong);
    assert!(
        t.run(LASER, &query, true)
            .contains(r#""equivalence":"unverified""#)
    );
    for (bad, why) in [
        (
            WORDS.replacen("certify no_alloc", "certify no_trap", 1),
            "only no_alloc certificates",
        ),
        (
            WORDS.replace("let c=data[2]", "let c=data[3]"),
            "unconditional u64 subscripts",
        ),
        (
            format!("{WORDS}\nfn __k_reference_joined(x:u64)->u64:\n  return x\n"),
            "__k prefix is reserved",
        ),
        (
            format!("{WORDS}\nfn __k_fixed_count(x:u64)->u64:\n  return x\n"),
            "__k prefix is reserved",
        ),
    ] {
        assert_ne!(bad, WORDS);
        t.write("words.lsrk", &bad);
        let err = t.run(LASER, &query, false);
        assert!(err.contains(why) && !err.contains("expected_word"), "{err}");
    }
    let conflict = format!(
        "{WORDS}\npub fn overwrite(edit words:Slice[u64])->u64:\n  let old=words.tail(0)\n  words[0]=1\n  return count(data:old)\n"
    );
    t.write("words.lsrk", &conflict);
    assert!(t.run(LASER, &query, false).contains("LSR1003"));
    for mode in ["--asm", "--check-asm"] {
        t.write("words.lsrk", WORDS);
        let log = t.run(
            LASER,
            &[
                "build",
                "words.lsrk",
                mode,
                "--release",
                "--emit-abi",
                "out",
                "--static-lib",
                "out/lib.a",
            ],
            false,
        );
        assert!(
            log.contains("certification cannot cover native alternatives"),
            "{log}"
        );
        assert!(!t.0.join("out/lib.a").exists());
    }
}

const TRANSFER: &str = include_str!("../../../../examples/ibex3/bytecode/transfer.lsrk");

// @ref LLP 0046.031#revision — match the complete straight-line prefix
// in the selected bridge, even before a differential comparison.
#[test]
fn guard_each_view_before_entering_either_body() {
    let src = TRANSFER.replace("  certify no_alloc\n", "");
    let (beam, variants) = compact::lower_with_asm(&src).unwrap();
    let (m, _) = laser_ir::elaborate_k("transfer", &beam, &[], None);
    for check in [false, true] {
        let c = laser_emit_c::emit_assembly(&m, &variants, "arm64", check, Default::default())
            .unwrap()
            .c_source;
        let body = c
            .rsplit_once("uint32_t laser_transfer(")
            .unwrap()
            .1
            .split_once("{\n")
            .unwrap()
            .1;
        let mut prefix = String::new();
        for n in 0..4 {
            prefix.push_str(&format!("    _Static_assert(sizeof(*l_{n}.ptr) == 8, \"machine input width\");\n    if (l_{n}.len < 4u) return LASER_TRAP_BOUNDS;\n"));
            assert!(body.contains(&format!(
                "kr{} __asm__(\"x{}\") = (uint64_t)(uintptr_t)l_{n}.ptr;",
                8 + n,
                8 + n
            )));
        }
        assert!(body.starts_with(&prefix), "{body}");
        for n in 0..4 {
            let guard = format!("if (l_{n}.len < 4u) return LASER_TRAP_BOUNDS;");
            assert!(!body.replace(&guard, "").starts_with(&prefix));
            assert!(
                !body
                    .replace(
                        &guard,
                        &guard.replace(&format!("l_{n}"), &format!("l_{}", (n + 1) % 4))
                    )
                    .starts_with(&prefix)
            );
        }
    }
    let t = Trial::new("view-bases");
    let query = [
        "query",
        "machine",
        "entry.lsrk",
        "transfer",
        "--proof-input",
    ];
    t.write("entry.lsrk", TRANSFER);
    let text = t.run(LASER, &query, true);
    assert!(text.contains(r#"["read",2,3]"#));
    for (old, new, why) in [
        ("ldp q2", r#"umov w9, v0.b[0]" "ldp q2"#, "live view"),
        ("ldp q2", r#"umov x9, v0.d[0]" "ldp q2"#, "live view"),
        ("ldp q2", r#"ldp x9, x3, [x10]" "ldp q2"#, "live view"),
        (
            "umov x0, v0.d[0]",
            r#"addv b0, v0.16b" "umov x0, v0.d[0]"#,
            "undefined doubleword",
        ),
        ("v7.d[1]", "v7.d[2]", "0..2"),
        ("umov x7", "umov w7", "x register"),
        ("bic v1.16b", "bic v1.8b", "shape"),
        (
            "let [d0,d1,d2,d3]=defs[0..+4]",
            "let [d0,d1,d2]=defs[0..+3]\n  let d3=normal[3]",
            "unconditional",
        ),
        (
            "let [n0,n1,n2,n3]=normal[0..+4]",
            "let [n0,n1]=normal[0..+2]\n  let n2=defs[2]\n  let n3=normal[3]",
            "unconditional",
        ),
    ] {
        let bad = TRANSFER.replacen(old, new, 1);
        assert_ne!(bad, TRANSFER);
        t.write("entry.lsrk", &bad);
        let msg = t.run(LASER, &query, false);
        assert!(msg.contains(why), "{bad} {msg}");
    }
}

const LANES: &str = include_str!("../../../../examples/direct/lanes.lsrk");
const STORES: &str = include_str!("../../../../examples/ibex3/bytecode/stores.lsrk");

// @ref LLP 0046.035#revision — reject address and footprint errors
// even before any particular build mode or proof path is chosen.
#[test]
fn result_locations_preserve_class_and_exclusive_coverage() {
    let t = Trial::new("result-locations");
    let query = ["query", "machine", "entry.lsrk", "fill", "--proof-input"];
    t.write("entry.lsrk", LANES);
    let report = t.run(LASER, &query, true);
    for expected in [
        r#""result_base":"x12""#,
        r#""result_stores":2"#,
        r#""write_bytes":24"#,
        r#""exclusive_result":"caller_obligation""#,
        r#""register":"v7.d[1]""#,
        r#""equivalence":"unverified""#,
    ] {
        assert!(report.contains(expected), "{report}");
    }
    for (from, to) in [
        ("middle x7", "middle x16"),
        ("first v7.d[1]", "first v7.d[0]"),
        ("last v7.d[0]", "last v7.d[2]"),
        ("last v7.d[0]", "last v8.d[0]"),
        ("last v7.d[0]", "last v6.d[0]"),
        ("last v7.d[0]", "last v7.b[0]"),
        ("add x7, x7, x7", "addv b7, v7.16b"),
        ("stores x12", "stores x15"),
        ("stores x12", "stores x31"),
        ("str x7, [x12, #16]", "str x7, [x15, #16]"),
        ("str x7, [x12, #16]", "str x12, [x12, #16]"),
        ("str x7, [x12, #16]", "str x31, [x12, #16]"),
        ("str x7, [x12, #16]", "str x7, [x12, #-8]"),
        ("str x7, [x12, #16]", "str x7, [x12, #8]"),
        ("str x7, [x12, #16]", "str x7, [x12, #24]"),
        ("str x7, [x12, #16]", "str x7, [x12, #64]"),
        ("str x7, [x12, #16]", "str x7, [x12], #16"),
        ("str q7, [x12]", "str d7, [x12]"),
        ("str q7, [x12]", "str q7, [x12, #8]"),
        ("str q7, [x12]", "str q7, [x12]!"),
        ("str q7, [x12]", "str q7, [x12, #48]"),
        ("str q7, [x12]", "str q4, [x12]"),
        ("stp x15, x15,", "stp x15, q7,"),
        ("stp x15, x15,", "stp x8, x15,"),
        ("stp x15, x15,", "stp x15, x15, [x8],"),
        ("stores x8", "stores x8 \"add x15, x8, x15\""),
        ("stores x8", "stores x8 \"add x8, x15, x15\""),
        ("str x7,", "umov w12, v7.b[0]\" \"str x7,"),
        ("str x7,", "addv b7, v7.16b\" \"str x7,"),
        ("str q7,", "add x7, x7, x7\" \"str q7,"),
        ("str q7,", "ldr q4, [x15, #16]\" \"str q7,"),
        ("ldr q7, [x15]", "ldr q7, [x12]"),
        (" size 24 align 8", " size 32 align 16"),
        ("str x15, [x8]", "str x15, [x8, #16]"),
    ] {
        let src = LANES.replacen(from, to, 1);
        assert_ne!(src, LANES);
        t.write("entry.lsrk", &src);
        let msg = t.run(LASER, &query, false);
        assert!(!msg.contains("panicked"), "{msg}");
    }
    let restored = LANES.replacen("ldr q7, [x0]","ldr q7, [x0]\" \"addv b7, v7.16b\" \"ldr q7, [x0, #16]",1)
      .replacen("  return Triple(first:hi,middle:tag+%tag,last:lo)","  let lo2=data[2]\n  let hi2=data[3]\n  return Triple(first:hi2,middle:tag+%tag,last:lo2)",1);
    t.write("entry.lsrk", &restored);
    t.run(LASER, &query, true);
    let one = "record One:\n  a:u64\npub fn fill(input:Slice[u64])->One:\n  unsafe asm arm64 block inputs x0 outputs a v0.d[0] \"ldr q0, [x0]\"\n  facets no_gc\n  let x=input[0]\n  let y=input[1]\n  return One(a:x)\n";
    t.write("entry.lsrk", one);
    assert!(t.run(LASER, &query, false).contains("2–8"));
    let implicit = LANES
        .replace(" size 24 align 8", "")
        .replace(" at 0", "")
        .replace(" at 8", "")
        .replace(" at 16", "");
    t.write("entry.lsrk", &implicit);
    assert!(t.run(LASER, &query, false).contains("explicit contiguous"));
}

// @ref LLP 0046.036#revision — the zero idiom still reads both sources.
#[test]
fn vector_eor_requires_whole_inputs_before_tied_writes() {
    let t = Trial::new("vector-eor");
    let src = include_str!("../../../../examples/ibex3/bytecode/walk.lsrk");
    let query = ["query", "machine", "entry.lsrk", "changed", "--proof-input"];
    t.write("entry.lsrk", src);
    let report = t.run(LASER, &query, true);
    for word in ["0x6e201c84", "0x6e211ca5"] {
        assert!(report.contains(word), "{report}");
    }
    let op = "eor v4.16b, v4.16b, v0.16b";
    for (bad, error) in [
        ("eor v6.16b, v6.16b, v6.16b", "16 initialized"),
        ("eor v4.16b, v4.16b, v7.16b", "16 initialized"),
        ("eor v4.8b, v4.16b, v0.16b", "shape .16b"),
        ("eor v8.16b, v4.16b, v0.16b", "0..8"),
        (
            r#"umaxv b4, v4.16b" "eor v4.16b, v4.16b, v0.16b"#,
            "16 initialized",
        ),
    ] {
        t.write("entry.lsrk", &src.replace(op, bad));
        let report = t.run(LASER, &query, false);
        assert!(report.contains(error), "{report}");
    }
}

#[test]
fn vector_eor_leaves_scalar_xor_and_live_loans_intact() {
    let t = Trial::new("xor-and-loans");
    let query = ["query", "machine", "entry.lsrk", "scalar", "--proof-input"];
    let good = "pub fn scalar(a,b:u64)->u64:\n  unsafe asm arm64 block inputs x0 x1 output x0 \"eor x0, x0, x1\"\n  facets no_gc\n  return a^b\n";
    t.write("entry.lsrk", good);
    assert!(t.run(LASER, &query, true).contains("0xca010000"));
    let walk = include_str!("../../../../examples/ibex3/bytecode/walk.lsrk");
    let bad = walk.replace(
        "let row=changed(next:incoming.tail(a),",
        "let before=incoming.tail(a)\n        incoming[i]=0\n        let row=changed(next:before,",
    );
    t.write("entry.lsrk", &format!("{good}\n{bad}"));
    assert!(t.run(LASER, &query, false).contains("LSR1003"));
}

// @ref LLP 0046.038#revision — lane order follows parameters, not register numbers.
#[test]
fn paired_lane_inputs_require_complete_distinct_values() {
    let t = Trial::new("paired-arguments");
    let src = include_str!("../../../../examples/direct/arguments.lsrk");
    let query = ["query", "machine", "args.lsrk", "scatter", "--proof-input"];
    t.write("args.lsrk", src);
    let proof = t.run(LASER, &query, true);
    assert!(proof.contains(r#""inputs":["v7.d[1]:u64", "x7:base", "v7.d[0]:u64", "x6:u64"]"#));
    assert!(proof.contains(r#""parameter":1,"register":"x7""#));
    for (old, new, error) in [
        ("inputs v7.d[1]", "inputs v7.d[0]", "duplicate input"),
        ("inputs v7.d[1]", "inputs x1", "both D lanes"),
        ("inputs v7.d[1]", "inputs v8.d[1]", "0..8"),
        ("inputs v7.d[1]", "inputs v7.d[2]", "0..2"),
        ("inputs v7.d[1]", "inputs v7.b[1]", "input registers"),
        ("x7 v7.d[0]", "v2.d[1] v7.d[0]", "view inputs"),
        ("inputs v7.d[1]", "inputs v6.d[1]", "both D lanes"),
        (
            r#""umov x7,"#,
            r#""umaxv b7, v7.16b" "umov x7,"#,
            "undefined doubleword lane",
        ),
        ("[x7]", "[x6]", "live view"),
    ] {
        t.write("args.lsrk", &src.replacen(old, new, 1));
        let log = t.run(LASER, &query, false);
        assert!(log.contains(error), "{new} {log}");
    }
    let carry = include_str!("../../../../examples/ibex3/bytecode/carry.lsrk");
    t.write(
        "args.lsrk",
        &carry.replace("incoming.tail_mut(i)", "after.tail_mut(i)"),
    );
    assert!(
        t.run(LASER, &["check", "args.lsrk"], false)
            .contains("LSR1003")
    );
}

// @ref LLP 0049.017.007#revision — each read of a u32 must count
// once even at the largest allowed window next to another full view.
#[test]
fn typed_prefixes_keep_element_width_and_source_order() {
    let t = Trial::new("typed-prefix");
    let query = ["query", "machine", "patch.lsrk", "acc", "--proof-input"];
    let wide = include_str!("../../../../examples/crossing/products/wide/patch.lsrk");
    t.write("patch.lsrk", wide);
    let report = t.run(LASER, &query, true);
    assert!(report.contains(r#""version":3,"params":["Slice[u32]", "Slice[u32]"]"#));
    assert_eq!(report.matches(r#""prefix_elements":16"#).count(), 2);
    assert_eq!(report.matches(r#"["read","#).count(), 32);
    assert!(report.contains(r#"["read",0,15],["read",1,15]"#));
    for (old, new) in [
        ("b[15]", "b[16]"),
        ("a[15]", "a[14]"),
        ("b[0]", "b[1]"),
        ("a[0]", "b[0]"),
        ("as_u64(a[0])", "as_u64(a[0]+%1)"),
        ("as_u64(a[15])", "0"),
        ("as_u64(b[15])", "0"),
        ("a,b:Slice[u32]", "edit a:Slice[u32],b:Slice[u32]"),
    ] {
        assert_eq!(wide.matches(old).count(), 1);
        t.write("patch.lsrk", &wide.replace(old, new));
        t.run(LASER, &query, false);
    }
}

#[test]
fn a_counted_body_captures_a_named_loaded_element() {
    let t = Trial::new("capture-u32");
    let probes = include_str!("../../../../examples/crossing/products/probes.lsrk");
    t.write("probes.lsrk", probes);
    let query = ["query", "machine", "probes.lsrk", "twice", "--proof-input"];
    let log = t.run(LASER, &query, true);
    assert!(log.contains(r#"["loop",2,[0, 4],[["binary","add",1,0]],[0, 2]]"#));
    for (old, new) in [
        ("as_u64(v)", "as_u64(i)"),
        ("let v=first", "let v=first+%1"),
    ] {
        assert_eq!(probes.matches(old).count(), 1);
        t.write("probes.lsrk", &probes.replace(old, new));
        t.run(LASER, &query, false);
    }
}
