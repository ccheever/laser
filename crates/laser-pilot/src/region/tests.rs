use super::*;
use laser_syntax::compact::lower_selection;

const INITIAL: &str = include_str!("../../../../examples/ibex3/bytecode/initial.lsrk");
const SCAN: &str = include_str!("../../../../examples/ibex3/bytecode/initial.lsrm");
const JOIN: &str = include_str!("../../../../examples/ibex3/bytecode/join.lsrk");
const LOOP: &str = include_str!("../../../../examples/ibex3/bytecode/join.lsrm");

fn checked(source: &str) -> IrModule {
    let beam = lower_selection(source).unwrap().0;
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    module
}
fn good<'a>(m: &'a IrModule, g: &str) -> Region<'a> {
    let graph = Region::parse(m, g).unwrap();
    assert!(
        graph.report.diagnostics.is_empty(),
        "{:?}",
        graph.report.diagnostics
    );
    graph
}
#[test]
fn explicit_edges_include_both_failed_length_tests_and_empty_scan() {
    let m = checked(INITIAL);
    let mut g = good(&m, SCAN);
    for case in [
        "[] [] [] => 0",
        "[5] [] [0] => 18446744073709551615",
        "[6] [0] [] => 18446744073709551615",
        "[3,4] [0,0] [0,0] => 7",
        "[1,1] [0,1] [0,0] => 18446744073709551615",
        "[1] [0] [9223372036854775808] => 18446744073709551615",
    ] {
        assert!(g.replay(case, 1000).unwrap())
    }
    for s in &g.report.instructions {
        assert!(
            s.edges.iter().all(|e| e.visits > 0 && e.missing.is_empty()),
            "{s:?}"
        );
        assert_eq!(s.visits, s.edges.iter().map(|e| e.visits).sum::<u64>())
    }
    for (case, why) in [
        ("[] [] [] => 1", "oracle"),
        ("[18446744073709551616] [] []", "unsigned"),
        ("[] [] [] => 0 1", "extra"),
    ] {
        assert!(g.replay(case, 1000).unwrap_err().contains(why))
    }
    let mut bad = good(&m, &SCAN.replace("orr x6, x6, x7", "eor x6, x6, x7"));
    assert!(
        bad.replay("[7,3] [0,0] [0,0]", 1000)
            .unwrap_err()
            .contains("Pilot")
    );
}
#[test]
fn edited_view_reads_current_bytes_and_returns_all_record_fields() {
    let m = checked(JOIN);
    let mut g = good(&m, LOOP);
    let case = concat!(
        "[0,0,0,0,0,0,0,0,0,0] [0,0,0,0,0,1,2,4,8,0] ",
        "[88,0,0,0,16,128,128,128,0,99] [0,0,0,0,0,0,0,0,0,0] ",
        "[0,4,0,0,0,0,4294967295,0,0,0] 1 9 0 0 0 0 0 0 0 0 ",
        "=> 17 3 6 12 17 3 6 12 [88,17,3,6,12,1,2,4,8,99] [0,17,3,6,12,0,0,0,0,0]"
    );
    assert!(g.replay(case, 1000).unwrap());
    g.replay(
        case.replace("0,4,0,0,0,0,4294967295", "0,8,0,0,0,0,4294967295")
            .split_once("=>")
            .unwrap()
            .0,
        1000,
    )
    .unwrap();
    g.replay(
        "[] [] [] [] [] 0 0 1 2 3 4 5 6 7 8 => 1 2 3 4 5 6 7 8 [] []",
        1000,
    )
    .unwrap();
    for site in &g.report.instructions {
        assert!(site.edges.iter().all(|e| e.visits > 0), "{site:?}")
    }
    for (from, to, why) in [
        ("1 9", "9 1", "reversed"),
        ("1 9", "0 9", "incomplete"),
        ("1 9", "1 13", "beyond"),
        ("8,99] [0,17", "8,98] [0,17", "oracle"),
    ] {
        assert!(
            g.replay(&case.replace(from, to), 1000)
                .unwrap_err()
                .contains(why)
        )
    }
    let mut wrong = good(&m, &LOOP.replace("stp q4, q5", "stp q5, q4"));
    assert!(wrong.replay(case, 1000).unwrap_err().contains("after["));
}

const FIRST: &str = "fn first(a,b:Slice[u64]) -> u64:\n  facets no_gc, fuel\n  if a.len==0: return 0\n  return a[0]\n";
const LOAD: &str = "machine arm64 first:
 bind x0 = base(a)
 bind w1 = len(a)
 bind w2 = len(b)
 returns x0
 start:
 cbz w1, empty
 read:
 ldr x0, [x0]
 ret
 empty:
 mov x0, #0
 ret";

#[test]
fn first_element_fact_is_specific_to_the_checked_view_and_edge() {
    let m = checked(FIRST);
    let extent = |s: &str| {
        let mut g = good(&m, s);
        g.replay("[8] [8] => 8", 100).unwrap();
        g.report
            .instructions
            .iter()
            .find_map(|s| s.memory.as_ref())
            .unwrap()
            .extent
    };
    assert_eq!(extent(LOAD), "nonempty_first_element");
    assert_eq!(extent(&LOAD.replace("base(a)", "base(b)")), "open");
    assert_eq!(extent(&LOAD.replace("cbz w1", "cbz w2")), "open");
    assert_eq!(
        extent(&LOAD.replace("cbz w1", "cbnz w2, read\n cbz w1")),
        "open"
    );
    let mut g = good(&m, &LOAD.replace("cbz w1", "cbz w2"));
    let err = g.replay("[] [8]", 100).unwrap_err();
    assert!(err.contains("a version 0 byte range 0..8"), "{err}");
    let mut g = good(
        &m,
        &LOAD.replace("ldr x0, [x0]", "ldr x2, [x0], #9\n mov x0, #0"),
    );
    assert!(g.replay("[1] []", 100).unwrap_err().contains("next 9"));
    let mut g = good(
        &m,
        &LOAD
            .replace("[x0]", "[x0, #-8]!")
            .replace("ldr x0", "mov x3, #0\n ldr x3")
            .replace(" ret\n empty", " mov x0, #0\n ret\n empty"),
    );
    assert!(g.replay("[1] []", 100).unwrap_err().contains("-8..0"));
}

#[test]
fn malformed_words_and_interfaces_are_rejected_before_query() {
    let m = checked(INITIAL);
    for (a, b) in [
        ("initial:", "absent:"),
        ("w3 =", "x3 ="),
        ("x2 =", "x1 ="),
        ("returns x6", "returns w6"),
        ("b.ne scan", "b.ne other"),
        ("done:", "scan:"),
        ("done:", "bad-name:"),
        (" ret\n", " ret x0\n"),
        ("ldr x7", "ldr x0"),
        ("x8, [x1]", "q8, [x1]"),
        ("x6, #0", "x6, #65536"),
        ("x3, #1", "x3, #4096"),
        ("#8", "#256"),
        ("ldr x7, [x0], #8", "ldp w7, w7, [x0]"),
        ("ldr x7, [x0], #8", "ldp x7, x10, [x0, #-7]!"),
        ("x0 =", "x16 ="),
        ("scan:", "scan:\n other:"),
        ("mov x6, #0", "nop"),
        ("ldr x7", "ldr w07"),
    ] {
        assert!(
            Region::parse(&m, &SCAN.replacen(a, b, 1)).is_err(),
            "{a} -> {b}"
        )
    }
}
#[test]
fn broken_graphs_remain_inspectable_and_block_replay() {
    let m = checked(FIRST);
    for (src, why) in [
        (LOAD.replace("ldr x0, [x0]", "str x2, [x0]"), "read-only"),
        (
            LOAD.replace("ldr x0, [x0]", "lsr w0, w2, #0\n ldr x0, [x0]"),
            "missing loan",
        ),
        (LOAD.replace("cbz w1,", "b.ne"), "undefined input Z"),
        (
            LOAD.replace("mov x0, #0", "mov x3, #0"),
            "address used as data",
        ),
        (LOAD.replace("cbz w1,", "b"), "unreachable"),
        (LOAD.trim_end_matches(" ret").to_owned(), "falloff"),
        (
            LOAD.replace("ret\n empty", "b empty\n empty")
                .replace("mov x0, #0", "orr x0, x0, x0"),
            "incompatible",
        ),
    ] {
        let mut g = Region::parse(&m, &src).unwrap();
        assert!(
            g.replay("[1] [2]", 100).unwrap_err().contains(why),
            "{why}: {:?}",
            g.report.diagnostics
        )
    }
    let src = LOAD
        .replace("returns x0", "returns x3")
        .replace("ldr x0", "ldr x3");
    let g = Region::parse(&m, &src).unwrap();
    assert_eq!(g.report.instructions[0].edges[0].missing, ["x3"]);
    assert!(g.report.instructions[0].edges[1].missing.is_empty());
    let mut g = good(
        &m,
        &LOAD.replace("cbz w1, empty", "cbz w1, start\n cbz w1, empty"),
    );
    assert!(g.replay("[] []", 12).unwrap_err().contains("budget"));
}

#[test]
fn incoming_w_is_partial_but_a_w_write_defines_x() {
    let m = checked(INITIAL);
    let old = SCAN.replace("lsr w3, w3, #0", "");
    let mut g = Region::parse(&m, &old).unwrap();
    assert!(
        g.replay("[1] [0] [0]", 100)
            .unwrap_err()
            .contains("x3[63:32]")
    );
    let g = good(&m, SCAN);
    let sites = &g.report.instructions;
    assert_eq!(sites[5].reads, ["w3"]);
    assert_eq!(sites[5].zero_extends, ["x3"]);
    assert_eq!(sites[14].flag_origin.as_deref(), Some("+52"));
    assert_eq!(sites[15].reads, ["x6", "x30"]);
    let mut stale = good(&m, &SCAN.replace("subs x3", "sub x3"));
    assert_eq!(
        stale.report.instructions[14].flag_origin.as_deref(),
        Some("+8")
    );
    assert!(
        stale
            .replay("[1,2] [0,0] [0,0]", 100)
            .unwrap_err()
            .contains("Pilot")
    );
    let m = checked(FIRST);
    let g = Region::parse(&m, &LOAD.replace("cbz w1", "cbz x1")).unwrap();
    assert!(g.report.instructions[0].edges[1].nonempty.is_empty());
    assert_eq!(
        g.report.instructions[1].memory.as_ref().unwrap().extent,
        "open"
    );
}

#[test]
fn a_rejected_adapter_never_counts_as_graph_coverage() {
    use crate::{ExecOutcome, PilotState, Val};
    let m = checked(JOIN);
    let mut g = good(&m, LOOP);
    let row = Val::Slice(vec![Val::Int(1); 4]);
    let state = Val::Slice((1..=8).map(Val::Int).collect());
    for (lo, hi) in [(1, 2), (4, 0), (0, 8)] {
        let mut args = vec![row.clone(); 5];
        args.extend([Val::Int(lo), Val::Int(hi), state.clone()]);
        let old = args.clone();
        let out = PilotState::new(&m, 1000).eval_fn("try_rows", &mut args);
        assert_eq!(out, ExecOutcome::Return(Val::Int(0)));
        assert_eq!(args, old);
        let input = format!("{}{lo} {hi} 1 2 3 4 5 6 7 8", "[1,1,1,1] ".repeat(5));
        assert!(
            g.replay(&input, 100)
                .unwrap_err()
                .contains("outside region entry domain")
        );
    }
    assert!(g.report.instructions.iter().all(|s| s.visits == 0));
    g.replay("[0,0,0,0] [0,0,0,0] [4,3,2,1] [0,0,0,0] [0,1,0,0] 0 4 0 0 0 0 0 0 0 0 => 4 3 2 1 4 3 2 1 [4,3,2,1] [4,3,2,1]",1000).unwrap();
}

#[test]
fn address_scaling_rejects_wrap_even_when_truncation_would_land_in_bounds() {
    let m = checked("fn read(a:Slice[u64],i:u64) -> u64:\n  facets no_gc, fuel\n  return a[0]\n");
    let mut g = good(
        &m,
        "machine arm64 read:
      bind x7=base(a)
      bind x8=i
      returns x1
      entry:
        add x7, x7, x8, lsl #3
        ldr x1, [x7]
        ret",
    );
    assert!(
        g.replay("[2] 2305843009213693952", 100)
            .unwrap_err()
            .contains("wrap")
    );
    assert!(g.replay("[2] 0 => 2", 100).unwrap());
}

#[test]
fn unrelated_byte_scan_with_multiple_early_exits() {
    let m = checked(
        "fn prefix(b:Slice[u8])->u32:\n  facets no_gc, fuel\n  for i in 0..<b.len:\n    if b[i]==0: return i\n  return b.len\n",
    );
    let mut g = good(
        &m,
        "machine arm64 prefix:
      bind x9 = base(b)
      bind w4 = len(b)
      returns w5
      init:
        mov x5, #0
      scan:
        cmp w5, w4
        b.hs done
        ldrb w2, [x9], #1
        cbz w2, done
        mov x3, #1
        add x5, x5, x3
        b scan
      done:
        ret",
    );
    for (n, s) in ["[]", "[0]", "[255]", "[1,3,255,0,2]", "[0,3,1]"]
        .iter()
        .enumerate()
    {
        let want = [0, 0, 1, 3, 0][n];
        g.compare(&format!("{s} => {want}"), 1000, 1000).unwrap();
    }
    assert!(
        g.compare("[3,3]", 1, 1000)
            .unwrap_err()
            .contains("instruction budget")
    );
    assert!(
        g.compare("[3,3]", 1000, 1)
            .unwrap_err()
            .contains("FuelExhausted")
    );
}

// @ref LLP 0046.045.000#revision — observable conditions, never proof inputs.
fn span<'a>(g: &'a Region, needle: &str) -> Option<&'a Span> {
    g.report
        .instructions
        .iter()
        .find(|s| s.text.starts_with(needle))
        .unwrap()
        .memory
        .as_ref()
        .unwrap()
        .conditional
        .as_ref()
}

#[test]
fn induction_checks_the_entry_and_every_back_edge() {
    let m = checked(INITIAL);
    let g = good(&m, SCAN);
    for load in ["ldr x7", "ldr x8", "ldr x9"] {
        let b = span(&g, load).unwrap();
        assert_eq!(b.rule, "counted");
        assert!(b.producer_offsets.contains(&56))
    }
    for (before, after, site) in [
        ("cmp w3, w4", "cmp w3, w5", "ldr x8"),
        ("b.ne invalid", "b.eq invalid", "ldr x8"),
        ("mov x6, #0", "mov x6, #0\n cbnz w4, scan", "ldr x7"),
        ("cbz w3, done", "cbnz w3, done", "ldr x7"),
        ("[x0], #8", "[x0], #16", "ldr x7"),
        ("[x1], #8", "[x1], #-8", "ldr x8"),
        ("subs x3, x3, #1", "subs x3, x3, #2", "ldr x7"),
        ("subs x3", "sub x3", "ldr x7"),
        ("b.ne scan", "b.eq scan", "ldr x7"),
        ("b.ne scan", "b.ne scan\n cbnz x7, scan", "ldr x7"),
        ("len(incoming)", "len(after)", "ldr x8"),
    ] {
        let text = SCAN.replacen(before, after, 1);
        let g = Region::parse(&m, &text).unwrap();
        assert!(span(&g, site).is_none(), "{before} -> {after}")
    }
    let mut identical = good(&m, &SCAN.replace("len(incoming)", "len(after)"));
    identical.compare("[1] [0] [0] => 1", 100, 100).unwrap();
    assert!(span(&identical, "ldr x8").is_none());
    let large = SCAN.replace(
        "start:",
        &format!("start:\n{}", " mov x6, #0\n".repeat(240)),
    );
    let g = good(&m, &large);
    assert!(g.report.spans.contains("256"));
    assert!(span(&g, "ldr x7").is_none());
}

#[test]
fn grouped_writes_cannot_escape_the_lower_end_even_inside_the_loan() {
    let m = checked(JOIN);
    let g = good(&m, LOOP);
    assert_eq!(span(&g, "stp q4").unwrap().rule, "counted");
    assert!(
        span(&g, "stp q4")
            .unwrap()
            .requires
            .contains("after[lo..hi]")
    );
    // At lo=2 and hi=6, -48 is in the allocation but crosses lo.
    let mut escaped = good(&m, &LOOP.replace("[x2, #-32]!", "[x2, #-48]!"));
    assert!(span(&escaped, "stp q0").is_none());
    let case = format!("{} 2 6 0 0 0 0 0 0 0 0", "[0,0,0,0,0,0] ".repeat(5));
    escaped.compare(&case, 1000, 1000).unwrap();
    let ambiguous = LOOP.replace("returns q0", "bind x11=groups(hi,hi,1)\n  returns q0");
    let g = good(&m, &ambiguous);
    assert!(span(&g, "stp q0").is_none());
    assert!(span(&g, "stp q4").is_none());
    let mut g = good(&m, LOOP);
    let fact = g.report.instructions[18]
        .memory
        .as_mut()
        .unwrap()
        .conditional
        .as_mut()
        .unwrap();
    let SpanCheck::Counted { stride, .. } = &mut fact.check else {
        panic!()
    };
    *stride += 1;
    assert!(g.compare(&case, 1000, 1000).unwrap_err().contains("failed"));
}

#[test]
fn indexed_span_needs_the_actual_guard_and_unchanged_base() {
    let m = checked(JOIN);
    let g = good(&m, LOOP);
    let b = span(&g, "ldp q16").unwrap();
    assert_eq!(b.rule, "guarded_index");
    assert_eq!(b.producer_offsets, [16, 20, 24, 28]);
    for (before, after) in [
        ("b.hs common", "b.lo common"),
        ("cmp w9, w7", "cmp w7, w9"),
        ("b.hs common", "cmn w10, #1\n b.hs common"),
        ("b.hs common", "b.hs common\n mov x9, #65535"),
        ("b.hs common", "b.hs access\n access:"),
        ("lsl #5", "lsl #6"),
        ("len(incoming,4)", "len(uses,4)"),
        ("len(incoming,4)", "len(incoming,2)"),
        ("base(incoming)", "base(after)"),
        ("add x10, x6", "add x10, x2"),
        ("ldp q16, q17, [x10]", "ldp q16, q17, [x10], #32"),
        ("lsr w9, w9, #2", "mov x9, #2"),
    ] {
        let g = good(&m, &LOOP.replacen(before, after, 1));
        assert!(span(&g, "ldp q16").is_none(), "{before} -> {after}");
    }
    for d in ["#8", "#-8"] {
        assert!(Region::parse(&m, &LOOP.replace("[x10]", &format!("[x10, {d}]"))).is_err());
    }
}

#[test]
fn one_byte_reverse_fold_with_branch_and_distinct_exit_paths() {
    let m = checked(
        "fn total(data:Slice[u8],lo,hi:u32)->u64:
  facets no_gc, fuel
  if lo>hi or hi>data.len: return 0
  var sum:u64=0
  for i in lo..<hi:
    sum=sum+as_u64(data[i])
  return sum\n",
    );
    let src = "machine arm64 total:
        bind x11 = at(data,hi)
        bind x8 = groups(lo,hi,1)
        returns x4
        start:
          mov x4, #0
          cbnz x8, more
          ret
        more:
          ldrb w7, [x11, #-1]!
          cbz w7, skip
          add x4, x4, x7
        skip:
          sub x8, x8, #1
          cbnz x8, more
          ret";
    let mut g = good(&m, src);
    assert_eq!(span(&g, "ldrb").unwrap().rule, "counted");
    let data = [4u8, 17, 255, 3, 0, 5, 88];
    for lo in 0..=data.len() {
        for hi in lo..=data.len() {
            let want = data[lo..hi].iter().map(|&x| u64::from(x)).sum::<u64>();
            let input = format!("[4,17,255,3,0,5,88] {lo} {hi} => {want}");
            g.compare(&input, 1000, 1000).unwrap();
        }
    }
    // Varying the pre-index stride invalidates induction even for
    // calls whose first access still lands inside the allocation.
    let g = good(&m, &src.replace("#-1", "#-2"));
    assert!(span(&g, "ldrb").is_none());
}

// Check actual cursor positions without using the abstract transfer or
// interpreter. Finite success here can never confer a proof.
#[test]
fn conditional_spans_survive_small_cursor_enumeration() {
    fn bad_access(
        group: i64,
        delta: i64,
        pre: bool,
        skip_zero: bool,
        repeat_nonzero: bool,
    ) -> bool {
        for n in 0..=33 {
            let mut count = (n / group) as u64;
            if (count == 0) == skip_zero {
                continue;
            }
            let mut p = 0;
            for _ in 0..36 {
                let start = if pre { p + delta } else { p };
                p += delta;
                if start < 0 || start + 8 > n * 8 || !(0..=n * 8).contains(&p) {
                    return true;
                }
                count = count.wrapping_sub(1);
                if (count != 0) != repeat_nonzero {
                    break;
                }
            }
        }
        false
    }
    let m = checked(INITIAL);
    let (mut bad, mut reported) = (0, 0);
    for group in [1, 2, 4, 8] {
        for delta in [-16, -8, -4, 0, 4, 8, 12, 16, 24, 32] {
            for variant in 0..16 {
                let pre = variant & 1 != 0;
                let before = variant & 2 != 0;
                let skip_zero = variant & 4 != 0;
                let repeat_nonzero = variant & 8 != 0;
                let addr = if pre {
                    format!("[x0, #{delta}]!")
                } else {
                    format!("[x0], #{delta}")
                };
                let sub = "sub x3, x3, #1";
                let test = if skip_zero { "cbz" } else { "cbnz" };
                let branch = if repeat_nonzero { "cbnz" } else { "cbz" };
                let src = format!(
                    "machine arm64 initial:
                    bind x0 = base(uses)
                    bind w3 = len(uses,{group})
                    returns x6
                    start:
                      mov x6, #0
                      lsr w3, w3, #0
                      {test} x3, done
                    row:
                      {}
                      ldr x7, {addr}
                      {}
                      {branch} x3, row
                    done:
                      ret",
                    if before { sub } else { "" },
                    if before { "" } else { sub }
                );
                let g = good(&m, &src);
                let claim = span(&g, "ldr x7").is_some();
                let fails = bad_access(group, delta, pre, skip_zero, repeat_nonzero);
                assert!(!(claim && fails), "{src}");
                bad += usize::from(fails);
                reported += usize::from(claim);
            }
        }
    }
    assert_eq!(bad, 504);
    assert!(reported >= 78);
}

#[test]
fn lane_updates_bit_tests_and_machine_shift_counts() {
    let m = checked(
        "fn choose(x:u64,n:u32)->u64:
  facets no_gc, fuel
  if (x>>63)==0: return x<<(n&63)
  if (x&2147483648)!=0: return x+%4095
  return x^0xffffffffffffffff
",
    );
    let body = "machine arm64 choose:
  bind x0=x
  bind w1=n
  returns x0
  entry:
    lsr w1, w1, #0
    movi v31.16b, #255
    ins v31.d[1], x0
    umov x2, v31.d[1]
    umov x3, v31.d[0]
    tbz x2, #63, shift
    tbnz w2, #31, bump
    eor x0, x2, x3
    ret
  bump:
    add x0, x2, #4095
    ret
  shift:
    lsl x0, x2, x1
    ret";
    let mut g = good(&m, body);
    // llvm-mc -triple=aarch64 -filetype=obj, resolved labels.
    assert_eq!(
        g.code.iter().map(|s| s.word).collect::<Vec<_>>(),
        [
            0x53007c21, 0x4f07e7ff, 0x4e181c1f, 0x4e183fe2, 0x4e083fe3, 0xb6f800c2, 0x37f80062,
            0xca030040, 0xd65f03c0, 0x913ffc40, 0xd65f03c0, 0x9ac12040, 0xd65f03c0
        ]
    );
    for case in [
        "1 64 => 1",
        "1 4294967295 => 9223372036854775808",
        "9223372036854775808 0 => 9223372036854775807",
        "18446744073709551615 63 => 4094",
    ] {
        assert!(g.replay(case, 1000).unwrap());
    }
    for (a, b) in [
        ("w2, #31", "w2, #32"),
        ("x2, #63", "x2, #64"),
        ("v31.d[1]", "v31.d[2]"),
        ("umov x2", "umov w2"),
        ("ins v31.d[1], x0", "ins v31.d[1], w0"),
        ("#4095", "#4096"),
        ("#255", "#256"),
        ("lsl x0", "lsl w0"),
    ] {
        assert!(Region::parse(&m, &body.replace(a, b)).is_err(), "{a}");
    }
    for (a, b, why) in [
        ("movi v31.16b, #255", "", "undefined input"),
        ("lsr w1, w1, #0", "", "x1[63:32]"),
    ] {
        let mut bad = Region::parse(&m, &body.replace(a, b)).unwrap();
        assert!(bad.replay("1 64", 100).unwrap_err().contains(why))
    }
    let short = body.replace("lsr w1, w1, #0", "tbz x1, #33, shift\n lsr w1, w1, #0");
    assert!(
        Region::parse(&m, &short)
            .unwrap()
            .report
            .diagnostics
            .join(" ")
            .contains("x1[63:32]")
    );
}

#[test]
fn span_producers_past_the_second_word_do_not_alias_low_indices() {
    let m = checked(INITIAL);
    let extra = 256 - good(&m, SCAN).code.len();
    let text = SCAN.replace(
        "start:",
        &format!("start:\n{}", " mov x6, #0\n".repeat(extra)),
    );
    let mut g = good(&m, &text);
    let origins = &span(&g, "ldr x7").unwrap().producer_offsets;
    assert!(origins.contains(&(4 * extra + 56)));
    assert!(origins.iter().all(|x| *x >= 4 * extra));
    assert!(g.replay("[7,3] [0,0] [0,0] => 7", 1000).unwrap());
}

#[test]
fn bit_branch_signed_displacements_and_immediate_cursor_provenance() {
    for (pc, to, ok) in [
        (8192, 0, true),
        (8193, 0, false),
        (0, 8191, true),
        (0, 8192, false),
    ] {
        let labels = Labels::from([("top".into(), to)]);
        for op in ["tbz", "tbnz"] {
            assert_eq!(
                isa::parse(&format!("{op} x15, #63, top"), pc, &labels).is_ok(),
                ok
            );
        }
    }
    let m = checked(FIRST);
    let mut past = good(&m, &LOAD.replace("ldr x0", "add x0, x0, #9\n ldr x0"));
    assert!(
        past.replay("[1] []", 100)
            .unwrap_err()
            .contains("exceeds 8 bytes")
    );
    let mixed = LOAD.replace(
        "ldr x0",
        "tbz w1, #1, access\n mov x0, #0\n access:\n add x0, x0, #0\n ldr x0",
    );
    let bad = Region::parse(&m, &mixed).unwrap();
    assert!(
        bad.report
            .diagnostics
            .join(" ")
            .contains("incompatible incoming")
    );
}

const SOLVE: &str = include_str!("../../../../examples/ibex3/bytecode/carry.lsrk");
const WHOLE: &str = include_str!("../../../../examples/ibex3/bytecode/solver.lsrm");
const SELF: &str = "[4294967295,4294967295,0,2] [0,64] [0,0,0,0] [3,3,3,3] [0,0,0,0] [0,0,0,0] 3";

#[test]
fn validation_and_exhaustion_keep_the_correct_edit_state() {
    let m = checked(SOLVE);
    let mut g = good(&m, WHOLE);
    for case in [
        "[] [] [] [] [] [] 0 => 0 [] []",
        "[] [] [] [] [] [] 1 => 1 [] []",
        "[] [] [] [] [] [] 18446744073709551615 => 18446744073709551615 [] []",
        "[0] [] [0] [1] [0] [0] 1 => 18446744073709551615 [0] [0]",
    ] {
        assert!(g.replay(case, 10000).unwrap());
    }
    let z = "[0,0,0,0]";
    let d = "[0,0,0,9223372036854775808]";
    let row = "[0,0,0,2]";
    let e = "[0,255]";
    for (rows, edges, defs, uses, x, y) in [
        (row, e, z, d, d, z),
        (row, e, z, d, z, d),
        (row, e, z, d, "[]", z),
        (row, e, z, d, z, "[]"),
        (row, e, "[]", d, z, z),
        (row, e, z, "[]", z, z),
        (row, "[0]", z, d, z, z),
        ("[1,0,0,2]", e, z, d, z, z),
        ("[0,2,0,2]", e, z, d, z, z),
        ("[4,0,0,2]", e, z, d, z, z),
        ("[0,0,1,2]", e, z, d, z, z),
        ("[0,0,0,1]", e, z, d, z, z),
        ("[0,0,0,0]", e, z, d, z, z),
        ("[0,0,0,4]", e, z, d, z, z),
        (row, "[3,0]", z, d, z, z),
        (row, "[4,0]", z, d, z, z),
    ] {
        for limit in [0, 4, u64::MAX] {
            let case = format!(
                "{rows} {edges} {defs} {uses} {x} {y} {limit} => {} {x} {y}",
                u64::MAX
            );
            assert!(g.replay(&case, 10000).unwrap());
        }
    }
    for (limit, answer, x, y) in [
        (0, 0, z, z),
        (1, 0, "[3,3,3,3]", z),
        (2, 0, "[3,3,3,3]", "[3,2,3,3]"),
        (3, 3, "[3,3,3,3]", "[3,2,3,3]"),
    ] {
        let case = format!(
            "{} {limit} => {answer} {x} {y}",
            SELF.rsplit_once(' ').unwrap().0
        );
        assert!(g.replay(&case, 10000).unwrap());
    }
}

#[test]
fn solver_mutations_and_budget_failures_are_observable() {
    let m = checked(SOLVE);
    for (a, b) in [
        ("bic x15, x15, x10", "orr x15, x15, x10"),
        ("lsr w11, w12, #6", "lsr w11, w12, #5"),
        ("add x8, x8, #1", "add x8, x8, #2"),
        ("cbz x11, converged", "cbnz x11, converged"),
        ("stp q4, q5", "stp q0, q1"),
    ] {
        let mut g = good(&m, &WHOLE.replace(a, b));
        assert!(g.replay(SELF, 10000).unwrap_err().contains("Pilot"), "{a}");
    }
    let mut g = good(&m, WHOLE);
    assert!(
        g.compare(SELF, 1, 10000)
            .unwrap_err()
            .contains("instruction budget")
    );
    assert!(
        g.compare(SELF, 10000, 1)
            .unwrap_err()
            .contains("FuelExhausted")
    );
    // Budget cuts can separate the stores. Never count a partial trace
    // as a completed comparison or hand out the partial state.
    let next = g
        .report
        .instructions
        .iter()
        .find(|s| s.text.starts_with("stp q0"))
        .unwrap()
        .line;
    let mut run = good(&m, WHOLE);
    let cut = (1..300)
        .find(|&n| {
            run.compare(SELF, n, 10000)
                .is_err_and(|e| e == format!("instruction budget exhausted at line {next}"))
        })
        .unwrap();
    assert!(cut > 1);
    assert!(!run.compare(SELF, 10000, 10000).unwrap());
}

mod interval;
mod loans;
mod ranges;
mod trial;

// @ref LLP 0046.040.002.000#review-revision — both endpoints
// use the same ordering check on the same two immutable runs.
#[test]
fn validated_run_endpoints_need_a_checked_caller() {
    let m = checked(
        r#"fn ordered(a,b:Slice[u64])->bool:
  facets no_gc, fuel
  if a.len==0 or b.len==0: return false
  for i in 0..<a.len:
    if i!=0:
      if a[i-1]>a[i]: return false
  for i in 0..<b.len:
    if i!=0:
      if b[i-1]>b[i]: return false
  return a[a.len-1]<=b[0]

fn first(a,b:Slice[u64])->u64:
  validated ordered(a:,b:)
  facets no_gc, fuel
  return a[0]

fn width(a,b:Slice[u64])->u64:
  validated ordered(a:,b:)
  facets no_gc, fuel
  return b[b.len-1]-first(a:,b:)

fn range(a,b:Slice[u64])->u64:
  facets no_gc, fuel
  if not ordered(a:,b:): return 99
  return width(a:,b:)
"#,
    );
    let mut g = good(&m, LOAD);
    let valid = "[4,6] [6,7,12] => 8";
    let direct = "[4,6] [6,7,12] => 4";
    let mut state = crate::PilotState::new(&m, 1000);
    assert!(matches!(state.eval_fn("first", &mut []),
        crate::ExecOutcome::Trap(crate::PilotTrap::Unsupported(msg)) if msg.contains("checked K caller")));
    assert!(g.replay(direct, 1000).is_err());
    assert!(g.trial_sample(direct).is_err());
    assert!(g.arm64_trial().is_err());
    assert!(g.caller_sample("width", valid).is_err());
    assert_eq!(g.caller_sample("range", valid).unwrap().calls, 1);
    for bad in ["[] [5]", "[1] []", "[2,1] [3]", "[3] [2]", "[1] [4,3]"] {
        assert_eq!(
            g.caller_sample("range", &format!("{bad} => 99"))
                .unwrap()
                .calls,
            0
        );
        assert!(
            g.compare_inner(bad, 1000, 1000, None)
                .unwrap_err()
                .contains("captured inputs failed ordered")
        );
    }
}

// @ref LLP 0046.044.006#review-revision — a field belongs to the
// checked argument and lane, even when the two lanes have equal types.
#[test]
fn field_selection_uses_the_resolved_validation_and_complete_walk() {
    let source = include_str!("../../../../examples/direct/linked_pairs.lsrk");
    let listing = include_str!("../../../../examples/direct/linked_pairs.lsrm");
    let m = checked(source);
    let g = good(&m, listing);
    assert_eq!(
        g.columns,
        [columns::Column {
            arg: 0,
            bits: 1,
            lane: 1
        }]
    );
    assert!(
        g.report
            .premises
            .iter()
            .any(|p| p.contains("stride 2 lane 1"))
    );
    assert!(
        Region::parse(
            &m,
            &listing.replace("check fields", "check fields\n  check fields")
        )
        .is_err()
    );
    assert!(g.exact_candidate().is_err());
    let smaller = listing.replace("lsl #2", "lsl #1");
    let g = Region::parse(&m, &smaller).unwrap();
    assert!(
        g.direct_caller("digest", super::trial::LIMIT)
            .err()
            .unwrap()
            .contains("exact u32 scale")
    );
    for bad in [
        source.replace("  validated links(data:)\n", ""),
        source.replace(
            "if (data.len&1)!=0: return false",
            "if data.len==1: return false",
        ),
        source.replace("var i:u32=0", "var i:u32=1"),
        source.replace("i=i+2", "i=i+4"),
        source.replace("i=i+2", "if link==0: break\n    i=i+2"),
        source.replace("link>=data.len", "link>data.len"),
        source.replace("link!=NONE", "link!=2"),
        source.replace("(link&1)", "(link&0)"),
        source.replace("if link!=NONE and", "if link==NONE and"),
    ] {
        let other = checked(&bad);
        assert!(Region::parse(&other, listing).is_err(), "{bad}");
    }
    let first = checked(&source.replacen("let link=data[i+1]", "let link=data[i]", 1));
    let shifted = good(&first, listing);
    assert_eq!(shifted.columns[0].lane, 0);
    let (proof, _) = shifted
        .direct_caller("digest", super::trial::LIMIT)
        .unwrap();
    assert!(!proof.contains(".optional 4 ⟨"));
}

mod lanes;

mod placements;
mod procedure;
mod program;
mod structures;
mod values;
mod locals;
mod joint;
