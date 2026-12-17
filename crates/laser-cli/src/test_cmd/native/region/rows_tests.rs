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
