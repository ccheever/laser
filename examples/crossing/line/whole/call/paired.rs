//! @ref LLP 0049.019.007#carry-words-in-preserved-registers
//! Explicitly requested measurement. No timing assertion in CI.
use super::super::super::LASER;
use super::{
    ABI, CARRY, CONTROL, FIT, FLAGS, HIT, PLACE, Trial, common, placement, producer, replay, setup,
};

const RESULT: &str = r#"
#[repr(C)]
pub struct ResultSlot { packed: u64, rank: u32, mark: u32 }
"#;
const FUSED: &str = r#"
// Same buffer and aliasing contract as fit and hit. One aligned
// writable result disjoint from both arrays. The marker stays live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fused_place(src: Read, dst: Edit, used: u32, limit: u32,
    out: *mut ResultSlot, query: u32) -> u32 {
    let read = Read { ptr: dst.ptr, len: dst.len };
    unsafe {
        let packed = fit(src, dst, used, limit as u64);
        (*out).packed = packed;
        (*out).rank = hit(read, (packed >> 32) as u32, query);
    }
    0
}
"#;
const GALE: &str = r#"
// Same buffers as fused_place. Let rustc optimize across both calls.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gale_place(src: Read, dst: Edit, used: u32, limit: u32,
    out: *mut ResultSlot, query: u32) -> u32 {
    let read = Read { ptr: dst.ptr, len: dst.len };
    unsafe {
        let status = gale_fit(src, dst, used, limit, &raw mut (*out).packed);
        if status != 0 { return status; }
        gale_hit(read, ((*out).packed >> 32) as u32, query, &raw mut (*out).rank)
    }
}
"#;

fn build(t: &Trial) {
    t.write("paired.c", include_str!("paired.c"));
    for (name, src, end) in [
        ("neon", include_str!("../rust/rust.rs"), FUSED),
        ("gale", include_str!("../../rain/rust.rs"), GALE),
    ] {
        t.write(&format!("{name}.rs"), &format!("{src}\n{RESULT}\n{end}"));
        t.run(
            "rustc",
            &[
                "-C",
                "opt-level=3",
                "-C",
                "target-cpu=native",
                "-C",
                "panic=abort",
                "-C",
                "codegen-units=1",
                "--edition=2024",
                "--crate-type=lib",
                "--emit=obj",
                &format!("{name}.rs"),
                "-o",
                &format!("{name}.o"),
            ],
            true,
        );
    }
    let spill = ABI.split_once("// Preserve the caller").unwrap().0;
    for (name, leaf, body) in [
        ("old", CONTROL.to_string(), spill),
        ("spill", producer(), spill),
        ("carry", producer(), include_str!("place-carry.S")),
    ] {
        t.write(
            &format!("{name}.S"),
            &leaf.replace("_gold_", &format!("_{name}_")),
        );
        t.write(
            &format!("{name}-call.S"),
            &body.replace("_gold_", &format!("_{name}_")),
        );
    }
    t.write("hit.lsrm", HIT);
}

#[test]
#[ignore = "paired full caller experiment on Darwin Arm64"]
fn integrated_callers() {
    let t = setup().expect("requires the linked caller proof toolchain");
    build(&t);
    common(&t);
    println!("layout,workload,pair,calls,order,old,spill,carry,split,fused,gale");
    for before in [true, false] {
        let mut files = [
            "old-call.S",
            "spill-call.S",
            "carry-call.S",
            "old.S",
            "spill.S",
            "carry.S",
        ];
        if !before {
            files.reverse();
        }
        let mut args = vec![
            "-O3",
            "-mcpu=native",
            "-o",
            "control",
            "paired.c",
            "neon.o",
            "gale.o",
        ];
        args.extend(files);
        t.run("clang", &args, true);
        let symbols = t.run("nm", &["-n", "control"], true);
        for line in symbols.lines().filter(|l| {
            ["_place", "_fit", "_hit", "_split"]
                .iter()
                .any(|s| l.ends_with(s))
        }) {
            println!("address {before} {line}");
        }
        let spill = super::spill();
        for (name, fit, code, bytes) in [
            ("old_", super::super::FIT, PLACE, 32),
            ("spill_", FIT, spill.as_str(), 32),
            ("carry_", FIT, CARRY, 16),
        ] {
            t.write("fit.lsrm", fit);
            t.write("place.lsrm", code);
            let mut query = vec![
                "query",
                "entry",
                "line.lsrk",
                "hit.lsrm",
                "--symbol-prefix",
                name,
                "--require-linked-entries",
                "control",
                "--proof-input",
                "--with-source",
            ];
            query.extend_from_slice(FLAGS);
            let image = t.run(LASER, &query, true);
            assert!(replay(&t, &image, false, bytes, false).is_none());
            placement(&t, before);
        }
        let lines = t.run("./control", &[], true);
        assert_eq!(lines.lines().count(), 5 * 48);
        for line in lines.lines() {
            println!("{},{line}", if before { "early" } else { "late" });
        }
    }
}
