//! @ref LLP 0046.044#a-bounded-hardware-trial
use super::*;

#[test]
fn offset_is_not_writeback() {
    let m = checked(FIRST);
    for op in ["ldr x3, [x0,#8]", "ldp x3,x4,[x0,#8]"] {
        let text = LOAD.replace("ldr x0, [x0]", &format!("{op}\n ldr x0, [x0]"));
        let mut g = good(&m, &text);
        let mem = g.report().instructions[1].memory.as_ref().unwrap();
        assert_eq!((mem.offset, mem.update, mem.extent), (8, None, "open"));
        assert!(mem.conditional.is_none());
        assert!(g.replay("[7,9,11] [] => 7", 100).unwrap());
        assert!(
            g.replay("[7] []", 100)
                .unwrap_err()
                .contains("byte range 8..")
        );
    }
    let code = LOAD.replace("ldr x0, [x0]", "add x3,x0,#16\n ldp x0,x4,[x3,#-16]");
    assert!(good(&m, &code).replay("[7,9] [] => 7", 100).unwrap());
    let code = LOAD.replace("ldr x0, [x0]", "ldp x0,x4,[x0,#-16]");
    assert!(
        good(&m, &code)
            .replay("[7,9] []", 100)
            .unwrap_err()
            .contains("-16..0")
    );
}

#[test]
fn scaled_offset_boundaries_and_addressing_errors() {
    let labels = Labels::new();
    for (s, word) in [
        ("ldr x1,[x0,#32760]", 0xf97ffc01),
        ("str w1,[x0,#16380]", 0xb93ffc01),
        ("ldrb w1,[x0,#4095]", 0x397ffc01),
        ("ldp x1,x2,[x0,#-512]", 0xa9600801),
        ("stp q1,q2,[x0,#1008]", 0xad1f8801),
    ] {
        assert_eq!(isa::parse(s, 0, &labels).unwrap().1, word);
    }
    for s in [
        "ldr x1,[x0,#32768]",
        "ldr x1,[x0,#1]",
        "str w1,[x0,#2]",
        "ldrb w1,[x0,#4096]",
        "ldr w1,[x0,#-4]",
        "ldp x1,x2,[x0,#-520]",
        "stp q1,q2,[x0,#1024]",
        "str w1,[x0,#4],#4",
    ] {
        assert!(isa::parse(s, 0, &labels).is_err(), "{s}");
    }
}

#[test]
fn admission_and_independent_relocation() {
    let m = checked(FIRST);
    let long = LOAD
        .replace("cbz w1, empty", "tbz w1,#0,empty")
        .replace("read:", &format!("read:\n{}", " mov x5,#0\n".repeat(1700)));
    let g = good(&m, &long);
    assert!(g.arm64_trial().err().unwrap().contains("exceeds 14 bits"));
    let fall = LOAD.strip_suffix(" ret").unwrap();
    let g = Region::parse(&m, fall).unwrap();
    assert!(g.arm64_trial().err().unwrap().contains("falloff"));
    assert!(Region::parse(&m, &LOAD.replace("bind w1", "bind x1")).is_err());
    let code = LOAD.replace("ldr x0, [x0]", "add x3,x0,#8\n ldr x0,[x3]");
    let mut g = good(&m, &code);
    let original = g.arm64_trial().unwrap();
    // The independent expected image derives origins from operands
    // and control flow. An altered report cannot move both checks.
    g.report.instructions[1].origin = Some(1);
    let moved = g.arm64_trial().unwrap();
    assert_eq!(original.words, moved.words);
    assert_ne!(original.assembly, moved.assembly);
    g.report.instructions[2].origin = None;
    assert!(g.arm64_trial().is_err());
}

#[test]
fn captured_expectations_are_per_call_and_include_pc_and_base() {
    let m = checked(FIRST);
    let text = LOAD.replace("ldr x0, [x0]", "add x3,x0,#8\n ldr x4,[x3]\n ldr x0,[x0]");
    let mut g = good(&m, &text);
    let c = g.trial_sample("[9,9] [] => 9").unwrap();
    assert_eq!(c.steps, 5);
    assert!(c.oracle);
    // Count, first extent, two elements and the second extent.
    let mut trace = c.bytes[40..]
        .chunks_exact(8)
        .map(|x| u64::from_le_bytes(x.try_into().unwrap()));
    assert_eq!(
        trace.by_ref().take(c.steps).collect::<Vec<_>>(),
        [0, 1, 2 + (8 << 16), 3, 4]
    );
    assert_eq!(trace.collect::<Vec<_>>(), [9, 9, 9]);
    assert!(g.trial_sample("[9,9] [] => 10").is_err());
    assert_eq!(g.trial_sample("[] []").unwrap().steps, 3);
    assert_eq!(c.bytes, g.trial_sample("[9,9] [] => 9").unwrap().bytes);
}

// @ref LLP 0046.044#check-an-exact-body-at-entry
#[test]
fn streaming_proposals_are_independent_of_replay_and_preserve_words() {
    let m = checked(INITIAL);
    for text in [
        SCAN,
        include_str!("../../../../../examples/ibex3/bytecode/initial_vector.lsrm"),
        include_str!("../../../../../examples/ibex3/bytecode/initial_pairs.lsrm"),
    ] {
        let mut g = good(&m, text);
        let (proof, trial) = g.exact_candidate().unwrap();
        assert_eq!(trial.guards, 0);
        assert_eq!(trial.branches, 0);
        let words = g.code.iter().map(|i| i.word).collect::<Vec<_>>();
        assert!(trial.words.ends_with(&words));
        assert!(proof.contains(&format!("def image : Words := {words:?}")));
        assert!(
            !trial
                .assembly
                .split_once("Lpc0:")
                .unwrap()
                .1
                .contains("x19")
        );
        assert!(trial.driver.contains("if(early)return -1;"));
        assert!(trial.driver.contains("return 5;"));
        g.trial_sample("[1] [0] [0] => 1").unwrap();
        g.trial_sample("[1] [] [0] => 18446744073709551615")
            .unwrap();
        assert_eq!(proof, g.exact_candidate().unwrap().0);
    }
}

#[test]
fn proposals_refuse_unbounded_cycles_and_unjustified_debits() {
    let m = checked(INITIAL);
    for (old, new, err) in [
        ("subs x3, x3, #1", "cmp w3,w3", "no finite streaming"),
        (
            "subs x3, x3, #1",
            "subs x3,x3,#1\n    cmp w3,w3",
            "unproved positive",
        ),
        ("subs x3, x3, #1", "subs x3,x3,#2", "missing odd exit"),
        ("lsr w3, w3, #0", "lsr w3,w3,#1", "missing W normalization"),
    ] {
        let mut g = good(&m, &SCAN.replace(old, new));
        assert!(g.trial_sample("[] [] [] => 0").unwrap().oracle);
        assert!(g.exact_candidate().err().unwrap().contains(err), "{new}");
    }
}

// @ref LLP 0046.044.001#exact-indexed-access — distinct length
// bindings, ordered predecessors, and 64-bit limits in the adapter.
#[test]
fn indexed_certificate_records_the_origin_and_extent() {
    let m = checked(JOIN);
    for code in [
        LOOP,
        include_str!("../../../../../examples/ibex3/bytecode/join_split.lsrm"),
    ] {
        let g = good(&m, code);
        let (p, t) = g.exact_candidate().unwrap();
        assert!(p.contains("def indexing : Index := ⟨[⟨6,7,32⟩,]"));
        assert!(p.contains(".below 9 7,"));
        assert!(p.contains(".block "));
        assert!(t.driver.contains("frame.reg[6][0]!=frame.bounds[2][0]"));
        assert!(t.driver.contains("(uint32_t)frame.reg[7][0]!=arg[2]/32ULL"));
        assert!(t.driver.contains("__int128 c5=frame.reg[5][0];"));
    }
    let other = LOOP.replace("len(incoming,4)", "len(after,4)");
    let (proof, _) = good(&m, &other).exact_candidate().unwrap();
    assert!(!proof.contains(".block 10 ⟨6,7,32⟩,"));
}

#[test]
fn exact_step_bounds_keep_the_high_half_and_can_switch_clocks() {
    let m = checked(include_str!(
        "../../../../../examples/direct/holdouts/cycle.lsrk"
    ));
    for (code, use_links) in [
        (
            include_str!("../../../../../examples/direct/holdouts/cycle.lsrm"),
            false,
        ),
        (
            include_str!("../../../../../examples/direct/holdouts/cycle_bound.lsrm"),
            true,
        ),
    ] {
        let (proof, trial) = good(&m, code).exact_candidate().unwrap();
        assert!(proof.contains("⟨.atLeast,2,2,1⟩"));
        assert!(proof.contains("⟨.maximum,4,3,16⟩"));
        assert!(trial.driver.contains("__int128 c3=frame.reg[3][0];"));
        let time = trial
            .driver
            .lines()
            .find(|l| l.contains("return 32;"))
            .unwrap();
        assert_eq!(time.contains("+c3*0"), use_links);
        assert_eq!(time.contains("+c8*"), use_links);
    }
}
