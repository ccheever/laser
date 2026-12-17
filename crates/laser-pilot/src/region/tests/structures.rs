//! @ref LLP 0048.006#revision — require every physical dependency,
//! including values read after an intervening loop back edge.
use super::*;

const SOURCE: &str = include_str!("../../../../../examples/direct/tuples/opaque.lsrk");
const PIXELS: &str = include_str!("../../../../../examples/direct/tuples/opaque.lsrm");

#[test]
fn require_structure_shape_and_effects() {
    let m = checked(SOURCE);
    for (old, new, message) in [
        ("ld3", "ld4", "vector count"),
        ("v1.16b, v2", "v3.16b, v2", "consecutive"),
        ("v1.16b, v2", "v1.8h, v2", "consecutive"),
        ("#48", "#32", "increment"),
        ("#64", "x7", "increment"),
        ("[x0], #48", "[w0], #48", "X address"),
        (
            "v0.16b, v1.16b, v2.16b",
            "v0.1d, v1.1d, v2.1d",
            "at least two",
        ),
    ] {
        let err = Region::parse(&m, &PIXELS.replacen(old, new, 1))
            .err()
            .unwrap();
        assert!(err.contains(message), "{err}");
    }
    for (old, new) in [
        ("v0.16b, v1.16b, v2.16b", "v30.16b, v31.16b, v0.16b"),
        ("v0.16b, v1.16b, v2.16b", "v6.16b, v7.16b, v8.16b"),
        ("movi v3", "cbz x3, pixels\n    movi v3"),
        ("[x1], #64", "[x0], #64"),
        ("  returns", "  preserve v3 from pixels to tail\n  returns"),
    ] {
        let mut text = PIXELS.replacen(old, new, 1);
        if old == "  returns" {
            text = text
                .replace(
                    "ld3 {v0.16b, v1.16b, v2.16b}",
                    "ld3 {v1.16b, v2.16b, v3.16b}",
                )
                .replace("movi v3", "movi v0.16b, #0\n    movi v3");
        }
        assert!(
            !Region::parse(&m, &text).is_ok_and(|g| g.report.diagnostics.is_empty()),
            "{new}"
        );
    }
}

// @ref LLP 0048.007#decision — a comparison can replace the pending
// condition even if neither operand overlaps a countdown.
#[test]
fn credit_is_tied_to_the_debit_and_the_single_entry_gap() {
    let m = checked(SOURCE);
    let schedule = PIXELS.replace("    st4", "    mov x9, #1\n    st4");
    for text in [
        PIXELS.to_owned(),
        schedule.clone(),
        schedule.replace("b.ne pixels", "b.eq tail\n    b pixels"),
    ] {
        good(&m, &text)
            .exact_caller("opaque", crate::region::trial::LIMIT)
            .unwrap();
    }
    for text in [
        schedule.replace("mov x9, #1", "cmp w3, w3"),
        schedule.replace("subs x2", "sub x2"),
        schedule
            .replace("mov x9, #1", "gap:\n    mov x9, #1")
            .replace("ld3 {", "cbz x3, gap\n    ld3 {"),
    ] {
        let err = Region::parse(&m, &text)
            .and_then(|g| g.exact_caller("opaque", crate::region::trial::LIMIT))
            .err()
            .unwrap();
        assert!(
            err.contains("unproved positive counter") || err.contains("not fully defined"),
            "{err}"
        );
    }
}
