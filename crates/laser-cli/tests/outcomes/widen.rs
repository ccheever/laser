//! @ref LLP 0049.013.000#revision — adjacent bins, register aliases,
//! reduction shapes and the independent decoder.
use super::{LASER, Trial, build};

const SOURCE: &str = include_str!("../../../../examples/crossing/bitmap/wide/samples.lsrk");

#[test]
fn ordered_bins_agree_with_scalar_oracle() {
    let t = Trial::new("ordered-bins");
    t.write("entry.lsrk", SOURCE);
    let out = build(&t, "hot", &["--prove-asm", "--symbol-prefix", "hot_"]);
    for op in [
        "bin8",
        "bin16",
        "bin32",
        "inplace8",
        "inplace16",
        "inplace32",
        "totals",
        "cascade",
        "blend",
        "addTwo",
        "halfTotals",
    ] {
        assert!(out.contains(&format!("\"function\":\"{op}\"")), "{op}");
    }
    t.run(
        LASER,
        &[
            "build",
            "entry.lsrk",
            "--release",
            "--portable-blocks",
            "--symbol-prefix",
            "plain_",
            "--emit-abi",
            "plain",
            "--static-lib",
            "plain/lib.a",
        ],
        true,
    );
    t.write(
        "check.c",
        include_str!("../../../../examples/crossing/bitmap/wide/positions.c"),
    );
    t.run(
        "clang",
        &[
            "-std=c11",
            "-O2",
            "check.c",
            "hot/lib.a",
            "plain/lib.a",
            "-o",
            "test",
        ],
        true,
    );
    t.run("./test", &[], true);
}

#[test]
fn accumulation_needs_two_complete_vectors_and_correct_words() {
    let t = Trial::new("adjacent-refusal");
    for (old, new, message) in [
        (
            "uadalp v0.8h, v1.16b",
            "uadalp v2.8h, v1.16b",
            "16 initialized",
        ),
        (
            "uadalp v0.8h, v1.16b",
            "uadalp v0.8h, v2.16b",
            "16 initialized",
        ),
        ("uadalp v0.8h, v1.16b", "uadalp v0.4s, v1.16b", "shape"),
        (
            "uaddlv d0, v0.4s",
            "uaddlv s0, v0.8h",
            "undefined doubleword",
        ),
        (
            "uaddlv d0, v0.4s",
            "uaddlv d0, v0.4s\" \"uadalp v0.2d, v0.4s",
            "16 initialized",
        ),
        (
            "uaddlv d0, v0.4s",
            "uaddlv s0, v0.8h\" \"uaddlp v0.2d, v0.4s",
            "16 initialized",
        ),
        (
            "uaddlv d0, v0.4s\" \"umov x1, v0.d[0]",
            "uaddlv d0, v0.4s\" \"umov x1, v0.d[1]",
            "undefined doubleword",
        ),
        (
            "uadalp v0.8h, v1.16b",
            "uaddlp v0.8h, v1.16b",
            "Lean did not prove",
        ),
        ("u8x8_pair_sum(d)", "u8x8_pair_sum(c)", "Lean did not prove"),
    ] {
        let bad = SOURCE.replacen(old, new, 1);
        assert_ne!(bad, SOURCE);
        t.write("entry.lsrk", &bad);
        let log = build(&t, "fail", &["--prove-asm"]);
        assert!(log.contains(message), "{new} {log}");
    }
    for (setup, read, message) in [
        ("add v0.8h, v0.8h, v0.8h", "s[0]", "expected a scalar S"),
        ("uaddlv h0, v0.16b", "s[0]", "expected a scalar S"),
        ("uaddlv d0, v0.4s", "s[0]", "expected a scalar S"),
        ("uaddlv s0, v0.8h", "h[0]", "undefined halfword"),
        ("uaddlv s0, v0.8h", "b[0]", "undefined byte"),
        ("uaddlv d0, v0.4s", "h[0]", "undefined halfword"),
        ("uaddlv d0, v0.4s", "b[0]", "undefined byte"),
    ] {
        let bad = SOURCE.replace(
            "uaddlv s0, v0.8h\" \"umov w1, v0.s[0]",
            &format!("{setup}\" \"umov w1, v0.{read}"),
        );
        assert_ne!(bad, SOURCE);
        t.write("entry.lsrk", &bad);
        let log = build(&t, "fail", &["--prove-asm"]);
        assert!(log.contains(message), "{setup} {read} {log}");
    }
    for bit in [29, 30, 22, 14, 5, 0] {
        let wrong = 0x6e206820_u32 ^ (1 << bit);
        let end = "umov x1, v0.d[1]\"";
        t.write(
            "entry.lsrk",
            &SOURCE.replacen(end, &format!("{end} words 0x{wrong:08x} 0x4e183c01"), 1),
        );
        let log = build(&t, "fail", &["--prove-asm"]);
        assert!(log.contains("requires word 0x6e206820"), "{log}");
    }
}
