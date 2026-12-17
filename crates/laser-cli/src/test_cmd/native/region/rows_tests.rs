//! @ref LLP 0046.044.009#revision — byte extents and instruction
//! scale are independent obligations.
use super::*;
const SOURCE: &str = include_str!("../../../../../../examples/direct/row_gather.lsrk");
const CODE: &str = include_str!("../../../../../../examples/direct/row_gather.lsrm");

#[test]
fn row_columns_check_bytes_before_every_entry() {
    let beam = laser_syntax::compact::lower(SOURCE).unwrap();
    let m = laser_ir::elaborate_k("pairs", &beam, &[], None).0;
    // Use the independently scanning entry in the isolated C probe.
    // The reused validator requires the whole generated caller.
    let g = Region::parse(&m, &CODE.replace("reuse fields", "check fields")).unwrap();
    for trial in [
        g.guarded_caller("digest").unwrap(),
        g.exact_caller("digest", LIMIT).unwrap().1,
        g.direct_caller("digest", LIMIT).unwrap().1,
    ] {
        let (prefix, _) = trial
            .driver
            .split_once("#ifdef CALLER\nextern uint64_t laser_probe")
            .unwrap();
        let stub = prefix.replace(
            "exit(1);",
            "if (!strcmp(why,\"row extent\")) longjmp(refusal,1); abort();",
        );
        let setup = r#"
int main(void) {
    uint32_t data[]={0,2, 1,UINT32_MAX};
    uint64_t values[]={1,42};
    frame.bounds[0][0]=(uintptr_t)data;
    frame.bounds[1][0]=(uintptr_t)values;
    for(volatile int i=0;i<8;i++) {
        arg[0]=sizeof data;
        arg[1]=sizeof values;
        if(i==1) arg[0]--;
        if(i==2) arg[0]-=4;
        if(i==3) arg[1]++;
        if(i==4) arg[1]-=8;
        if(i==5) arg[0]+=4ULL<<32;
        frame.bounds[0][1]=frame.bounds[0][0]+arg[0]-(i==6);
        frame.bounds[1][1]=frame.bounds[1][0]+arg[1]-(i==7);
        if(setjmp(refusal)) {if(!i) return 1; continue;}
        bind_frame();
        if(i) return 2;
    }
    return 0;
}
"#;
        check_entry(
            &format!("#include <setjmp.h>\nstatic jmp_buf refusal;\n{stub}"),
            setup,
        );
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn row_columns_reject_an_in_bounds_neighbor_with_the_same_claims() {
    use std::fmt::Write;
    let beam = laser_syntax::compact::lower(SOURCE).unwrap();
    let m = laser_ir::elaborate_k("pairs", &beam, &[], None).0;
    let g = Region::parse(&m, CODE).unwrap();
    let (mut proof, _) = g.direct_caller("digest", LIMIT).unwrap();
    let mut words: Vec<_> = g.report().instructions.iter().map(|s| s.word).collect();
    assert_eq!(words[9], 0x8b0408e3);
    words[9] -= 1 << 10;
    proof.push_str("\nnamespace Laser.RegionCredits\nset_option maxRecDepth 12000\nset_option maxHeartbeats 6000000\n");
    writeln!(
        proof,
        "example : !(exactRows {words:?} indexing requested) := by decide +kernel"
    )
    .unwrap();
    words[9] += 1 << 10;
    // Keep the good ADD. Substitute an unscaled load from x7 for
    // the load through x3, then a copy and an ADD with x7 as index.
    for changed in [0xf94000e4, 0x910000e4, 0x8b070864] {
        words[10] = changed;
        writeln!(
            proof,
            "example : !(exactRows {words:?} indexing requested) := by decide +kernel"
        )
        .unwrap();
    }
    for changed in [0xd2800007, 0xd2800001] {
        words[10] = changed;
        writeln!(
            proof,
            "example : !(fixedRows {words:?} graph requested) := by decide +kernel"
        )
        .unwrap();
    }
    proof.push_str("example : !(exactRows image indexing [] ) := by decide +kernel\n");
    proof.push_str("example : !(exactRows image indexing [(⟨7,1,4,1⟩,4)]) := by decide +kernel\nend Laser.RegionCredits\n");
    replay_certificate(&Scratch::new().unwrap(), &proof).unwrap();
}

// @ref LLP 0046.044.009#record-prefix — the validator establishes
// the row size even if this consumer ignores the last two words.
fn prefix_example() -> (String, String) {
    let src = include_str!("../../../../../../examples/direct/linked_pairs.lsrk");
    let code = include_str!("../../../../../../examples/direct/linked_pairs.lsrm");
    let mut larger = src.to_owned();
    for (from, to, n) in [
        ("&1", "&3", 2),
        (">=2", ">=4", 2),
        ("i+2", "i+4", 1),
        ("i-2", "i-4", 1),
    ] {
        assert_eq!(larger.matches(from).count(), n);
        larger = larger.replace(from, to);
    }
    let first = "    tbnz w1, #0, invalid";
    let dec = "sub x2, x2, #2";
    assert_eq!(code.matches(first).count(), 1);
    assert_eq!(code.matches(dec).count(), 1);
    let prefix = code
        .replace(first, &format!("{first}\n    tbnz w1, #1, invalid"))
        .replace(dec, "sub x2, x2, #4");
    (larger, prefix)
}

#[test]
fn row_columns_keep_validator_width_when_reading_only_the_prefix() {
    let src = include_str!("../../../../../../examples/direct/linked_pairs.lsrk");
    let code = include_str!("../../../../../../examples/direct/linked_pairs.lsrm");
    let admit = |k: &str, listing: &str| {
        let beam = laser_syntax::compact::lower(k).unwrap();
        let m = laser_ir::elaborate_k("links", &beam, &[], None).0;
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        Region::parse(&m, listing)
            .unwrap()
            .direct_caller("digest", LIMIT)
            .map(|_| ())
    };
    let (larger, prefix) = prefix_example();
    admit(&larger, &prefix).unwrap();
    // A pair validator still cannot authorize a load past that pair.
    assert_eq!(code.matches("ldp w5, w4, [x3]").count(), 1);
    let beyond = code.replace("ldp w5, w4, [x3]", "ldp w5, w4, [x3, #8]");
    assert!(
        admit(src, &beyond)
            .unwrap_err()
            .contains("no grouped table")
    );
}

#[test]
#[ignore = "requires pinned Lean"]
fn row_columns_reject_crossing_the_last_word_and_short_steps() {
    let (src, code) = prefix_example();
    let beam = laser_syntax::compact::lower(&src).unwrap();
    let m = laser_ir::elaborate_k("prefix", &beam, &[], None).0;
    let load = "ldp w5, w4, [x3]";
    assert_eq!(code.matches(load).count(), 1);
    for (trial, accept) in [
        (
            code.replace(load, &format!("{load}\n    ldp w8, w9, [x3, #8]")),
            true,
        ),
        // Starts in the record, ends one word beyond it.
        (
            code.replace(load, &format!("{load}\n    ldp w8, w9, [x3, #12]")),
            false,
        ),
        (code.replace("sub x2, x2, #4", "sub x2, x2, #2"), false),
    ] {
        assert_ne!(trial, code);
        let g = Region::parse(&m, &trial).unwrap();
        let (mut proof, _) = g.direct_caller("digest", LIMIT).unwrap();
        if !accept {
            proof.truncate(proof.find("theorem accepted : validImage").unwrap());
            proof.push_str("theorem checked : !(validImage image views clocks tests indexing graph claims) := by decide +kernel\n#print axioms checked\nend Laser.RegionCredits\n");
        }
        replay_certificate(&Scratch::new().unwrap(), &proof).unwrap();
    }
}
