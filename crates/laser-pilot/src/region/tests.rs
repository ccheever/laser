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
