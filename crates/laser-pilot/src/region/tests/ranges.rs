//! @ref LLP 0046.044.001#tests-and-decisions — missing facts must
//! survive no amount of successful execution.
use super::*;

const SWAPS: &str = include_str!("../../../../../examples/direct/holdouts/swaps.lsrk");
const PAIRS: &str = include_str!("../../../../../examples/direct/holdouts/swaps.lsrm");
const CHAIN: &str = include_str!("../../../../../examples/direct/holdouts/chain.lsrk");
const LINKS: &str = include_str!("../../../../../examples/direct/holdouts/chain.lsrm");
const CYCLE: &str = include_str!("../../../../../examples/direct/holdouts/cycle.lsrk");
const HOPS: &str = include_str!("../../../../../examples/direct/holdouts/cycle.lsrm");

#[test]
fn element_ranges_cover_unmodified_listings() {
    for (k, src, sites, walks) in [
        (SOLVE, WHOLE, 17, 2),
        (SWAPS, PAIRS, 6, 1),
        (CHAIN, LINKS, 2, 1),
        (CYCLE, HOPS, 3, 0),
    ] {
        let m = checked(k);
        let g = good(&m, src);
        assert_eq!(g.report.validations.len(), walks);
        let mut count = 0;
        for i in &g.report.instructions {
            if let Some(m) = &i.memory {
                count += 1;
                let f = m.conditional.as_ref().expect(&i.text);
                assert!(!f.producer_offsets.is_empty());
            }
        }
        assert_eq!(sites, count);
    }
}

fn open(m: &IrModule, src: &str, a: &str, b: &str, op: &str) {
    let text = src.replacen(a, b, 1);
    assert_ne!(text, src);
    let graph = good(m, &text);
    assert!(
        span(&graph, op).is_none(),
        "unexpected claim for {op} after {a} -> {b}"
    );
}

#[test]
fn proof_requires_a_complete_walk_over_the_correct_loan() {
    let m = checked(SWAPS);
    for (a, b) in [
        ("add x4, x2, #0", "add x4, x2, #4"),
        ("lsr w5, w3, #0", "lsr w5, w1, #0"),
        ("ldr w6, [x4], #4", "ldr w6, [x4], #8"),
        ("cmp w6, w1", "cmp w6, w3"),
        ("b.hs invalid", "b.lo invalid"),
        ("b.hs invalid", "b.hs skip"),
        ("b.hs invalid", "b.hs invalid\n mov x6, #0"),
        ("b.ne check", "b.eq check"),
        ("subs x5, x5, #1", "subs x5, x5, #2"),
        ("cmp w6, w1", "cbz w6, skip\n cmp w6, w1"),
    ] {
        let src = PAIRS.replace("subs x5, x5, #1", "skip:\n subs x5, x5, #1");
        open(&m, &src, a, b, "ldr x10");
    }
    open(
        &m,
        PAIRS,
        "tbnz w3, #0, invalid",
        "tbnz w3, #1, invalid",
        "ldp w6",
    );
    open(&m, PAIRS, "lsl #3", "lsl #4", "str x11");
    assert!(Region::parse(&m, &PAIRS.replace("ldp w6, w7", "ldp w6, w6")).is_err());
    let edit = checked(&SWAPS.replace("pairs:Slice", "edit pairs:Slice"));
    let graph = good(&edit, PAIRS);
    assert!(graph.report.validations.is_empty());
    assert!(span(&graph, "ldr x10").is_none());
    // Even an unused interval binding narrows the possible edit scope.
    let extended = checked(&SWAPS.replace("pairs:Slice[u32]", "pairs:Slice[u32],lo,hi:u32"));
    let g = good(
        &extended,
        &PAIRS.replace("returns w0", "bind x12=groups(lo,hi,1)\n returns w0"),
    );
    assert!(span(&g, "str x11").is_none());
}

#[test]
fn raw_w_never_supplies_an_x_high_half_or_a_positive_count() {
    let m = checked(SWAPS);
    for (a, b) in [
        ("cbz w3", "cbz x3"),
        ("lsr w5, w3, #0", "add x5, x3, #0"),
        ("lsr w3, w3, #0", ""),
    ] {
        let mut bad = Region::parse(&m, &PAIRS.replace(a, b)).unwrap();
        assert!(bad.replay("[] []", 500).unwrap_err().contains("x3[63:32]"));
        assert!(bad.report.validations.is_empty());
    }
    let m = checked(INITIAL);
    let text = SCAN
        .replace("lsr w3, w3, #0", "")
        .replace("cbz w3", "cbz x3");
    let g = Region::parse(&m, &text).unwrap();
    assert!(span(&g, "ldr x7").is_none());
}

#[test]
fn early_exit_and_untrusted_predecessor_do_not_supply_bounds() {
    let m = checked(CHAIN);
    open(&m, LINKS, "cmn w7, #1", "cmn w7, #2", "ldr w2");
    open(&m, LINKS, "b.eq done", "b.ne done", "ldr w2");
    open(&m, LINKS, "b.hs invalid", "b.hs validate", "ldr w2");
    open(&m, LINKS, "cbz w6, ready", "cbnz w6, ready", "ldr w2");
    let m = checked(CYCLE);
    open(
        &m,
        HOPS,
        "b.hs invalid\n    add x7",
        "mov x2, #1\n b.hs invalid\n    add x7",
        "ldr w2",
    );
    open(
        &m,
        HOPS,
        "b.hs invalid\n    add x7",
        "b.hs same\n same:\n add x7",
        "ldr w2",
    );
    open(
        &m,
        HOPS,
        "step:\n    cmp w2, w1",
        "step:\n cbz w6, bypass\n cmp w2, w1\n bypass:",
        "ldr w2",
    );
}

#[test]
fn aligned_row_bounds_and_ordered_pairs_are_independent() {
    let m = checked(SOLVE);
    for (a, b, site) in [
        ("tbnz w7, #1", "tbnz w7, #0", "ldp w12, w13, [x11], #8"),
        (
            "add x9, x9, #4",
            "add x9, x9, #8",
            "ldp w12, w13, [x11], #8",
        ),
        ("tbnz w12, #1", "tbnz w12, #0", "ldp q0, q1, [x10]"),
        ("cmp w13, w7", "cmp w13, w8", "ldp q6, q7, [x10]"),
        ("b.eq no_left", "b.ne no_left", "ldp q0, q1, [x10]"),
        ("cmp w14, w10", "cmp w14, w14", "ldp w11, w12, [x10]"),
        ("cmp w15, w14", "cmp w15, w15", "ldp w11, w12, [x10]"),
        ("tbnz w15, #0", "tbnz w14, #0", "ldp w11, w12, [x10]"),
        (
            "add x13, x13, #2",
            "add x13, x13, #4",
            "ldp w11, w12, [x10]",
        ),
        (
            "add x10, x1, x13, lsl #2",
            "add x10, x1, x13, lsl #3",
            "ldp q16, q17, [x10]",
        ),
        ("sub x9, x9, #4", "sub x9, x9, #8", "stp q4, q5, [x11]"),
    ] {
        let graph = good(&m, &WHOLE.replacen(a, b, 1));
        let i = graph
            .report
            .instructions
            .iter()
            .find(|s| s.text == site)
            .unwrap();
        assert!(
            i.memory.as_ref().unwrap().conditional.is_none(),
            "unexpected {site} after {a} -> {b}"
        );
    }
}

#[test]
fn replay_checks_validation_before_consumption_and_every_field() {
    let m = checked(SWAPS);
    let case = "[4,7] [0,1] => 1 [7,4]";
    let mut g = good(&m, PAIRS);
    assert!(g.replay(case, 1000).unwrap());
    assert_eq!(g.report.validations[0].replays, 1);
    // An unvisited validation cannot be inherited from a previous call.
    g.report.validations[0].latch = usize::MAX;
    assert!(g.replay(case, 1000).unwrap_err().contains("failed"));
    let mut g = good(&m, PAIRS);
    g.report.validations[0].fields[0].always.zero = 1;
    assert!(g.replay(case, 1000).unwrap_err().contains("record 1"));
    let m = checked(SOLVE);
    let mut g = good(&m, WHOLE);
    g.report.validations[0].ordered.push((3, 2));
    assert!(g.replay(SELF, 10000).unwrap_err().contains("out of order"));
}

#[test]
fn bounds_do_not_assume_that_all_indices_are_valid_or_all_words_extend() {
    let m = checked(CHAIN);
    let mut g = good(&m, LINKS);
    for case in [
        "[] 4294967295 0 => 0",
        "[0] 0 4294967295 => 4294967296",
        "[1,4294967294] 4294967295 0 => 18446744073709551615",
        "[1,4294967295] 0 2 => 2",
        "[1,4294967295] 0 1 => 2",
    ] {
        assert!(g.replay(case, 10000).unwrap());
    }
    assert_eq!(g.report.validations[0].replays, 3);
    let input = "[9,8] [0,1,1,0] => 1 [9,8]";
    let m = checked(SWAPS);
    // Overlapping indices are legal within one edit. A new entry
    // with an invalid last pair earns no credit for the earlier checks.
    let mut g = good(&m, PAIRS);
    assert!(g.replay(input, 1000).unwrap());
    assert!(g.replay("[9,8] [0,1,1,2] => 0 [9,8]", 1000).unwrap());
    assert_eq!(g.report.validations[0].replays, 1);
}

#[test]
fn four_word_stride_does_not_validate_a_skipped_field() {
    let m = checked(
        "fn choose(index:Slice[u32], values:Slice[u64])->u64:
  facets no_gc, fuel
  if (index.len&3)!=0 or index.len==0: return 0
  var i:u32=0
  while i<index.len:
    invariant i<=index.len
    if index[i]>=values.len: return 0
    i=i+4
  return values[index[0]]
",
    );
    let body = "machine arm64 choose:
 bind x15=base(index)
 bind w8=len(index)
 bind x14=base(values)
 bind w7=len(values)
 returns x0
 start:
   mov x0, #0
   tbnz w8, #1, done
   tbnz w8, #0, done
   cbz w8, done
   lsr w10, w8, #0
   add x13, x15, #0
 inspect:
   ldr w1, [x13], #16
   cmp w1, w7
   b.hs done
   subs x10, x10, #4
   b.ne inspect
   ldr w2, [x15]
   add x12, x14, x2, lsl #3
   ldr x0, [x12]
 done:
   ret";
    let mut g = good(&m, body);
    assert!(span(&g, "ldr x0").is_some());
    assert!(
        g.replay("[1,999,99,0,0,99,3,0] [9,19] => 19", 1000)
            .unwrap()
    );
    open(
        &m,
        body,
        "ldr w2, [x15]",
        "add x15, x15, #4\n ldr w2, [x15]",
        "ldr x0",
    );
}
