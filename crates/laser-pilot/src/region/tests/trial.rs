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
        assert!(
            trial
                .driver
                .contains("return demand>STATIC_LIMIT ? 32 : -1;")
        );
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
        assert!(p.contains("def indexing : Index := ⟨[⟨6,7,32,0⟩,]"));
        assert!(p.contains(".below 9 7,"));
        assert!(p.contains(".block "));
        assert!(t.driver.contains("frame.reg[6][0]!=frame.bounds[2][0]"));
        assert!(t.driver.contains("(uint32_t)frame.reg[7][0]!=arg[2]/32ULL"));
        assert!(t.driver.contains("__int128 c5=frame.reg[5][0];"));
    }
    let other = LOOP.replace("len(incoming,4)", "len(after,4)");
    let (proof, _) = good(&m, &other).exact_candidate().unwrap();
    assert!(!proof.contains(".block 10 ⟨6,7,32,0⟩,"));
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

// @ref LLP 0046.044.001#complete-a-traversal-before-reloading-a-field
#[test]
fn field_evidence_is_tied_to_the_immutable_source_and_lane() {
    const K: &str = include_str!("../../../../../examples/ibex3/bytecode/handlers.lsrk");
    const GRAPH: &str = include_str!("../../../../../examples/ibex3/bytecode/handlers.lsrm");
    let m = checked(K);
    let mut g = good(&m, GRAPH);
    assert!(
        g.trial_sample("[4,256,0,1] [7,0,0,0,32,0,0,0] 0 0 0 0 => 37 0 0 0")
            .unwrap()
            .oracle
    );
    let (p, t) = g.exact_candidate().unwrap();
    assert!(p.contains(".complete ⟨0,1,2,4,8,7,2⟩,"));
    assert!(p.contains(".block 10 ⟨4,7,8,2⟩,"));
    assert!(t.driver.contains("(__int128)c2*8!=arg[0]"));
    assert!(t.driver.contains("frame.reg[7][0]%4u"));
    for r in [0, 1] {
        assert!(
            t.driver
                .contains(&format!("frame.reg[{r}][0]!=frame.bounds[0][0]"))
        );
    }
    let duplicate = GRAPH.replace("bind x1", "bind x1=base(incoming)\n  bind x1");
    assert!(Region::parse(&m, &duplicate).is_err_and(|e| e.contains("duplicate register binding")));
    let offset = checked(&K.replace("(edges:", "(offset:u32,edges:"));
    let moved = GRAPH.replace("x1=base(edges)", "x1=at(edges,offset)");
    let (p, _) = good(&offset, &moved).exact_candidate().unwrap();
    assert!(
        !p.split_once("def graph : List Site")
            .unwrap()
            .1
            .contains(".complete ")
    );
    for (old, new) in [
        ("ldp w11, w12", "ldp w12, w11"),
        ("b.hs done", "b.hs ready"),
        ("tbnz w11, #1", "tbnz w11, #0"),
        ("ldr w11, [x0]", "ldp w12,w11,[x0]"),
    ] {
        let (proof, _) = good(&m, &GRAPH.replace(old, new))
            .exact_candidate()
            .unwrap();
        assert!(!proof.contains(".block 10 ⟨4,7,8,2⟩,"), "{new}");
    }
    let mutable = checked(&K.replace("(edges:", "(edit edges:"));
    let (proof, _) = good(&mutable, GRAPH).exact_candidate().unwrap();
    assert!(!proof.contains(".complete ⟨0,1,2,4,8,7,2⟩,"));
}

// @ref LLP 0046.044.002#proposal — proof slots and physical registers differ.
#[test]
fn reused_counts_keep_their_own_sources_and_cursor_bounds() {
    const K: &str = include_str!("../../../../../examples/ibex3/bytecode/handlers.lsrk");
    const BODY: &str = include_str!("../../../../../examples/ibex3/bytecode/handlers_reuse.lsrm");
    let m = checked(K);
    let (p, t) = good(&m, BODY).exact_candidate().unwrap();
    assert!(p.contains("⟨2,3,2,2,some 5,0,13,.down⟩,"));
    assert!(p.contains("⟨0,3,2,2,some 13,0,46,.down⟩,"));
    assert!(p.contains("⟨0,1,4⟩,"));
    assert!(
        t.driver
            .contains("frame.reg[1][0]!=frame.bounds[0][0] || (__int128)c2*8!=arg[0]")
    );
    assert!(t.driver.contains("(__int128)c2*8!=arg[0]"));
    for slot in [0, 2] {
        assert!(
            t.driver
                .contains(&format!("uint32_t v{slot}=(uint32_t)frame.reg[3][0]"))
        );
    }
    // A different immutable view may have the same size and different fields.
    let other = checked(&K.replace("(edges:", "(other,edges:"));
    let code = BODY
        .replace("    add x0, x1, #0", "    mov x8, #0")
        .replace("  bind x1", "  bind x0=base(other)\n  bind x1");
    let (p, _) = good(&other, &code).exact_candidate().unwrap();
    assert!(
        !p.split_once("def graph : List Site")
            .unwrap()
            .1
            .contains(".complete ")
    );
}

#[test]
fn four_lifetimes_share_one_register_without_sharing_their_masks() {
    let m = checked(include_str!(
        "../../../../../examples/ibex3/bytecode/initial.lsrk"
    ));
    let body = include_str!("../../../../../examples/ibex3/bytecode/initial_phases.lsrm");
    let (p, t) = good(&m, body).exact_candidate().unwrap();
    assert_eq!(p.matches(",9,1,some ").count(), 4);
    for (slot, input, mask) in [(9, 3, 3), (0, 3, 3), (1, 6, u32::MAX), (2, 6, u32::MAX)] {
        assert!(t.driver.contains(&format!(
            "uint32_t v{slot}=(uint32_t)frame.reg[{input}][0]&{mask}u"
        )));
    }
}

// @ref LLP 0046.044.003#revision — a register has separate forward,
// reverse and nested lifetimes in a single authored solver.
#[test]
fn nested_bounds_are_per_call_and_independent_of_solver_answers() {
    let m = checked(include_str!(
        "../../../../../examples/ibex3/bytecode/carry.lsrk"
    ));
    let code = include_str!("../../../../../examples/ibex3/bytecode/solver_indexed.lsrm");
    let mut g = good(&m, code);
    assert!(g.window_rejection_note().is_none());
    let (proof, t) = g.exact_candidate().unwrap();
    assert!(
        t.words
            .ends_with(&g.code.iter().map(|i| i.word).collect::<Vec<_>>())
    );
    let model = proof.split_once("def clocks : List Clock").unwrap().1;
    for form in [
        ".widened 13⟩",
        ".up⟩",
        ".wide⟩",
        ".child 8⟩",
        ".window 9 87⟩",
    ] {
        assert!(model.contains(form), "{form}");
    }
    assert!(model.contains(".stepped 9,"));
    assert!(t.driver.contains("c9*=c8;"));
    assert!(t.driver.contains("c13*=c9;"));
    assert!(t.driver.contains("#define STATIC_LIMIT 10000000ULL"));
    assert!(g.exact_candidate_with_limit(0).is_err());
    assert!(g.exact_candidate_with_limit(u64::MAX).is_err());
    for case in [
        "[] [] [] [] [] [] 1 => 1 [] []",
        "[] [] [] [] [] [] 0 => 0 [] []",
        "[] [] [] [] [] [] 18446744073709551615 => 18446744073709551615 [] []",
    ] {
        assert!(g.trial_sample(case).unwrap().oracle);
    }
    let (other, trial) = g.exact_candidate_with_limit(1 << 42).unwrap();
    assert_eq!(proof, other);
    assert_eq!(t.words, trial.words);
    assert!(trial.driver.contains("#define LIMIT 10000000\n"));
    let original = include_str!("../../../../../examples/ibex3/bytecode/solver.lsrm");
    assert!(
        good(&m, original)
            .exact_candidate()
            .err()
            .unwrap()
            .contains("no finite streaming budget")
    );
}

// @ref LLP 0046.044.004#review-revision — compare even an invisible
// intermediate edit. A complete no-op would pass the outer expectation.
#[test]
fn require_each_caller_step_and_the_original_oracle() {
    let source = concat!(
        include_str!("../../../../../examples/direct/holdouts/swaps.lsrk"),
        include_str!("../../../../../examples/direct/holdouts/twice.lsrk")
    );
    let m = checked(source);
    let graph = include_str!("../../../../../examples/direct/holdouts/swaps.lsrm");
    let mut g = good(&m, graph);
    let case = "[35,2,8] [9,0,1] [9,0,1] 3 => 33 [35,2,8]";
    let sample = g.caller_sample("twice", case).unwrap();
    assert_eq!((sample.calls, sample.steps), (2, 52));
    assert_eq!(
        g.caller_sample("twice", "[] [] [] 42 => 42 []")
            .unwrap()
            .calls,
        0
    );
    for bad in [
        case.replace("33", "32"),
        case.replace("=> 33", "=> 33 []"),
        case.split_once("=>").unwrap().0.to_owned(),
    ] {
        assert!(g.caller_sample("twice", &bad).is_err());
    }
    assert!(g.caller_sample("swaps", case).is_err());
    let noop = graph.replace("    str x11, [x8]\n    str x10, [x9]\n", "");
    assert_ne!(noop, graph);
    let mut noop = good(&m, &noop);
    let err = noop.caller_sample("twice", case).err().unwrap();
    assert_eq!(err, "call 1: a[0]: graph 2, Pilot Int(8)");
}

// @ref LLP 0046.044.009#revision — the row contract applies even
// when a sentinel or an early exit makes the selected load unnecessary.
#[test]
fn row_gather_requires_complete_groups_and_one_address_scale() {
    let source = include_str!("../../../../../examples/direct/row_gather.lsrk")
        .replace("  validated links(data:)\n", "");
    let m = checked(&source);
    let code = include_str!("../../../../../examples/direct/row_gather.lsrm")
        .replace("  reuse fields\n", "");
    let mut g = good(&m, &code);
    assert!(
        g.report
            .premises
            .iter()
            .any(|s| s.contains("len(values) * 2 == len(data)"))
    );
    assert!(
        g.replay("[1,2,5,4294967295] [11,4294967296] => 4294967296", 1000)
            .unwrap()
    );
    for line in [
        "[1,4294967295] []",
        "[1,4294967295] [1,2]",
        "[0] []",
        "[] [0]",
    ] {
        let why = g.replay(line, 1000).unwrap_err();
        assert!(why.contains("row extent"), "{why}");
    }
    for (before, after, reason) in [
        ("x7, x4, lsl #2", "x7, x4, lsl #1", "4 bytes per index"),
        ("x7, x4, lsl #2", "x7, x4, lsl #3", "4 bytes per index"),
        ("x7, x4, lsl #2", "x0, x4, lsl #2", "unused row"),
        ("w1 / 2", "w2 / 2", "whole slice length"),
        ("w1 / 2", "w1 / 3", "expected rows"),
        ("w1 / 2", "x1 / 2", "expected rows"),
        ("rows values", "rows values, values", "conflicting"),
        ("rows values", "rows data", "conflicting"),
        (
            "rows values",
            "bind x8=base(values)\n  rows values",
            "one base",
        ),
        ("mov x6, #0", "mov x7, #0", "remain stable"),
        ("mov x6, #0", "mov x1, #0", "remain stable"),
    ] {
        let changed = code.replace(before, after);
        let why = Region::parse(&m, &changed).err().expect(after);
        assert!(why.contains(reason), "{after}: {why}");
    }
}

// @ref LLP 0046.044.009#record-prefix — one requested width cannot
// silently override another declaration for the same parameter.
#[test]
fn conflicting_record_widths_cannot_share_a_table() {
    let m = checked(include_str!(
        "../../../../../examples/direct/linked_pairs.lsrk"
    ));
    let mut g = good(
        &m,
        include_str!("../../../../../examples/direct/linked_pairs.lsrm"),
    );
    assert_eq!(g.columns.len(), 1);
    let mut second = g.columns[0];
    assert_eq!(second.bits, 1);
    second.bits = 2;
    g.columns.push(second);
    for _ in 0..2 {
        let error = g
            .direct_caller("digest", super::super::trial::LIMIT)
            .err()
            .unwrap();
        assert!(error.contains("no grouped table"), "{error}");
        g.columns.reverse();
    }
}

// @ref LLP 0046.046.000#revision — partial writes and stores on
// an earlier iteration matter even if no test case visits them.
#[test]
fn label_obligations_use_physical_registers_and_all_paths() {
    let m = checked("fn put(edit a:Slice[u64])->u64:\n  facets no_gc, fuel\n  return 0\n");
    let code = "machine arm64 put:
    bind x0 = base(a)
    bind w1 = len(a)
    returns x2
    start:
        mov x2, #0
        cbz w1, done
        movi v0.16b, #0
    again:
        ins v0.d[1], x2
        stp q0, q0, [x0], #32
        cbnz w1, again
    done:
        ret";
    let with = |claim: &str| code.replace("    returns", &format!("    {claim}\n    returns"));
    let g = good(&m, &with("before_store start\n    dead x2, q0 at start"));
    assert_eq!(g.code.len(), 7);
    for (claim, why) in [
        ("dead x1 at start", "read on line"),
        ("dead x2 at done", "live at done"),
        ("dead q0 at again", "live at again"),
        ("dead x99 at again", "at again: unsupported register"),
        ("dead w1 at start", "whole register"),
        ("dead q0 at start\n    dead x2, q0 at start", "duplicate"),
        ("before_store start\n    before_store start", "duplicate"),
        ("before_store again", "store on line"),
        ("before_store done", "can precede done"),
        ("before_store missing", "unknown label"),
    ] {
        let e = Region::parse(&m, &with(claim)).err().expect(claim);
        assert!(e.contains(why), "{e}");
    }
    let unreachable = with("before_store again").replace("cbz w1, done", "b done");
    assert!(
        Region::parse(&m, &unreachable)
            .err()
            .unwrap()
            .contains("unreachable")
    );
}

// @ref LLP 0046.046.001#revision — spelling, encoding, then behavior.
#[test]
fn column_addresses_select_a_scale_but_never_prove_the_index() {
    let m = checked(
        &include_str!("../../../../../examples/direct/row_gather.lsrk")
            .replace("  validated links(data:)\n", ""),
    );
    let raw = include_str!("../../../../../examples/direct/row_gather.lsrm")
        .replace("  reuse fields\n", "");
    let code = raw
        .replace("add x3, x7, x4, lsl #2", "rowaddr x3, values, x4 in data")
        .replace("add x3, x0, x2, lsl #2", "rowaddr x3, data, x2 in data");
    let original = good(&m, &raw);
    let mut g = good(&m, &code);
    let sample = "[1,2,5,4294967295] [11,4294967296] => 4294967296";
    assert!(g.replay(sample, 1000).unwrap());
    assert_eq!(original.code.len(), g.code.len());
    for (a, b) in original
        .report
        .instructions
        .iter()
        .zip(&g.report.instructions)
    {
        assert_eq!((a.line, a.word), (b.line, b.word));
        assert_eq!(a.text, b.expanded.as_ref().unwrap_or(&b.text).as_str());
    }
    for (from, to) in [
        ("x2 in data", "x2 in values"),
        ("x4 in data", "x4 in values"),
        ("x3, values", "x7, values"),
        ("x3, values", "x4, values"),
        ("x4 in data", "x7 in data"),
        ("x4 in data", "w4 in data"),
        ("rows values = w1 / 2", ""),
        ("mov x6, #0", "mov x0, #0"),
    ] {
        assert!(Region::parse(&m, &code.replace(from, to)).is_err(), "{to}");
    }
    // A raw ADD on the anchor can select the wrong scale.
    assert!(Region::parse(&m, &raw.replace("x0, x2, lsl #2", "x0, x2, lsl #1")).is_ok());
    // The current offset and the link can both be valid. Only one
    // satisfies the portable algorithm.
    let mut wrong = good(&m, &code.replace("x4 in data", "x2 in data"));
    assert!(
        wrong
            .replay(sample, 1000)
            .unwrap_err()
            .contains("oracle 4294967296")
    );
}

// @ref LLP 0048.000#revision — the same register can be defined
// and live on every path and still hold the wrong value.
#[test]
fn preserve_tracks_the_latest_snapshot_and_physical_aliases() {
    let m = checked("fn put(edit a:Slice[u64])->u64:\n  facets no_gc, fuel\n  return 0\n");
    let code = "machine arm64 put:
    bind x0 = base(a)
    bind w1 = len(a)
    preserve x2 from save to done
    returns x2
    start:
        mov x2, #1
        movi v0.16b, #0
    save:
        cbz w1, done
        ins v0.d[0], x2
        mov x2, #0
    again:
        ins v0.d[1], x2
        cbnz w1, again
        umov x3, v0.d[0]
        orr x2, x3, x3
    done:
        ret";
    good(&m, code);
    for (from, to, why) in [
        ("umov x3, v0.d[0]", "umov x3, v0.d[1]", "not preserved"),
        ("ins v0.d[1], x2", "movi v0.16b, #0", "not preserved"),
        ("ins v0.d[1], x2", "ins v0.d[0], x2", "not preserved"),
        ("orr x2, x3, x3", "lsr w2, w3, #0", "not preserved"),
        (
            "orr x2, x3, x3",
            "orr x2, x3, x3\n        cbnz w1, save\n        mov x2, #0",
            "not preserved",
        ),
        ("save:", "cbnz w1, done\n    save:", "not preserved"),
        ("from save", "from start", "not fully defined"),
        ("preserve x2", "preserve x1", "not fully defined"),
        ("preserve x2", "preserve w2", "whole X"),
        ("to done", "to save", "empty"),
        ("to done", "to never", "unknown label"),
        (
            "to done",
            "to done\n    preserve x2 from save to done",
            "duplicate",
        ),
    ] {
        let error = Region::parse(&m, &code.replace(from, to)).err().expect(to);
        assert!(error.contains(why), "{to}: {error}");
    }
    let backedge = code.replace(
        "cbnz w1, again",
        "cbz w1, restore\n        ins v0.d[0], x2\n        b again\n    restore:",
    );
    let writeback = code.replace("preserve x2", "preserve x0").replace(
        "cbnz w1, again",
        "stp q0, q0, [x0], #32\n        cbnz w1, again",
    );
    for broken in [backedge, writeback] {
        assert!(
            Region::parse(&m, &broken)
                .err()
                .unwrap()
                .contains("not preserved")
        );
    }
    // No path through a later save may use a lane set only before it.
    let stale = code
        .replace("save:", "ins v0.d[0], x2\n    save:")
        .replace("ins v0.d[0], x2\n        mov x2", "mov x2")
        .replace(
            "done:\n        ret",
            "done:\n        add x2, x2, #1\n        cbnz w1, save\n        ret",
        );
    assert!(
        Region::parse(&m, &stale)
            .err()
            .unwrap()
            .contains("not preserved")
    );
}

// @ref LLP 0047.010.000#decision-before-testing — distinguish placement
// from an actual return to the same load without a new parent step.
#[test]
fn explain_placement_and_unpaid_reentry() {
    let m = checked(include_str!(
        "../../../../../examples/ibex3/bytecode/carry.lsrk"
    ));
    let source = include_str!("../../../../../examples/ibex3/bytecode/solver_indexed.lsrm");
    let split = source.replace(
        "    ldp w13, w14, [x10, #8]",
        "    cbz x9, reload\n    mov x13, #0\n  reload:\n    ldp w13, w14, [x10, #8]",
    );
    let note = good(&m, &split).window_rejection_note().unwrap();
    assert!(
        note.contains("90 -> 92") && note.contains("checkWord"),
        "{note}"
    );
    assert!(note.contains("no load missing"), "{note}");
    let bypass = source.replace(
        "    ldp w13, w14, [x10, #8]",
        "    mov x13, #0\n    mov x14, #0\n    cbz x9, skip_load\n    ldp w13, w14, [x10, #8]\n  skip_load:",
    );
    let note = good(&m, &bypass).window_rejection_note().unwrap();
    assert!(
        note.contains("checkWord") && !note.contains("windowOK"),
        "{note}"
    );
    let cycle = split.replace(
        "cbz x9, reload\n    mov x13, #0\n  reload:\n    ldp w13, w14, [x10, #8]",
        "mov x13, #0\n  reload:\n    ldp w13, w14, [x10, #8]\n    cbz x9, reload",
    );
    let note = good(&m, &cycle).window_rejection_note().unwrap();
    assert!(
        note.contains("92 -> 91") && note.contains("without a fresh visit"),
        "{note}"
    );
    assert!(note.contains("91, 92, 91]"), "{note}");
}

// @ref LLP 0049.014.002#countdown-dependencies
#[test]
fn masked_counts_follow_definitions_across_independent_work() {
    let m = checked(include_str!(
        "../../../../../examples/crossing/integral/jade/area.lsrk"
    ));
    let text = include_str!("../../../../../examples/crossing/integral/jade/tree.lsrm");
    let old = "lsr w3, w3, #0\n    mov x5, #3\n    and x3, x3, x5\n    lsr w4, w4, #0";
    let new = "mov x5, #3\n    lsr w3, w3, #0\n    lsr w4, w4, #0\n    and x3, x3, x5";
    let moved = text.replace(old, new);
    for (src, form, mask) in [
        (text.to_owned(), ".masked 3 4", 3),
        (moved.clone(), ".masked 2 5", 3),
        (moved.replace("x3, x3, x5", "x3, x5, x3"), ".masked 2 5", 3),
        (
            moved.replace("and x3", "mov x5, #7\n    and x3"),
            ".masked 5 6",
            7,
        ),
    ] {
        let g = good(&m, &src);
        let (proof, trial) = g.exact_candidate().unwrap();
        let words = g.code.iter().map(|i| i.word).collect::<Vec<_>>();
        assert!(trial.words.ends_with(&words));
        assert!(proof.contains(&format!(",{form}⟩")));
        assert!(trial.driver.contains(&format!("frame.reg[3][0]&{mask}u")));
    }
    // A write to either definition invalidates the old proposal.
    for reg in [3, 5] {
        let changed = moved.replace("and x3", &format!("add x{reg}, x{reg}, #1\n    and x3"));
        let g = good(&m, &changed);
        assert!(
            g.exact_candidate()
                .err()
                .unwrap()
                .contains("after W normalization")
        );
    }
    // Both paths initialize x5, but the value reaching the AND is path dependent.
    let fork = moved.replace(
        "mov x5, #3",
        "mov x5, #2\n    cbz w4, skip\n    mov x5, #3\n  skip:",
    );
    let g = good(&m, &fork);
    assert!(
        g.exact_candidate()
            .err()
            .unwrap()
            .contains("after W normalization")
    );
}
