//! @ref LLP 0047.010.001#the-prior-iteration — replay additional
//! assertions on the unchanged, independently authored Ibex3 listing.
//! No mutated instruction is linked or run.
use super::*;

const SOLVER: &str = include_str!("../../../../../../examples/ibex3/bytecode/adjacent.lsrm");
const CLAIMS: &str = "  read 8 from graph[x8*4+8] via graph_row at limits since row
  read 8 from edges[x13*4] via edge_row at edge since row
  read 32 from incoming[x11@edge.0*8] via target at handler_input since row
  read 32 from after[x8*8] via commit at old since row
  read 8 from graph[x8*4] via graph_row at links since row
  read 32 from incoming[x11@links.0*8] via left_addr at left_load since row
  read 32 from incoming[x12@links.1*8] via right_addr at right_load since row
  read 32 from incoming[x14*8] via scan_in at initial_in since scan
  read 32 from after[x14*8] via scan_out at initial_out since scan
  read 32 from uses[x14*8] via scan_use at initial_use since scan
  read 32 from defs[x8*8] via row_def at def_bits since row
  read 32 from uses[x8*8] via row_use at use_bits since row
  preserve x8 from commit to input_address
  write 32 to after[x8*8] via commit at save_after since row
  write 32 to incoming[x8*8] via input_address at save_incoming since row
  stores save_after,save_incoming from row to latch except invalid
";

pub(super) fn asserted(body: &str) -> String {
    let mut body = body.replace("  returns x10", &format!("{CLAIMS}  returns x10"));
    for (label, op) in [
        ("scan_in", "add x9, x4, x14, lsl #3"),
        ("scan_out", "add x11, x5, x14, lsl #3"),
        ("scan_use", "add x12, x3, x14, lsl #3"),
        ("initial_in", "ldp q4, q5, [x9]"),
        ("initial_out", "ldp q6, q7, [x11]"),
        ("initial_use", "ldp q16, q17, [x12]"),
        ("row_def", "add x11, x2, x8, lsl #3"),
        ("row_use", "add x12, x3, x8, lsl #3"),
        ("def_bits", "ldp q4, q5, [x11]"),
        ("use_bits", "ldp q6, q7, [x12]"),
        ("graph_row", "add x9, x0, x8, lsl #2"),
        ("limits", "ldp w13, w14, [x9, #8]"),
        ("edge_row", "add x9, x1, x13, lsl #2"),
        ("edge", "ldp w11, w12, [x9]\n    add x13, x13, #2"),
        ("target", "add x9, x4, x11, lsl #3"),
        ("handler_input", "ldp q20, q21, [x9]"),
        ("input_address", "add x12, x4, x8, lsl #3"),
        ("old", "ldp q18, q19, [x11]"),
        ("save_after", "stp q16, q17, [x11]"),
        ("save_incoming", "stp q0, q1, [x12]"),
        ("latch", "cbnz x8, row"),
        ("links", "ldp w11, w12, [x9]"),
        ("left_load", "ldp q0, q1, [x9]"),
        ("right_addr", "add x9, x4, x12, lsl #3"),
    ] {
        let key = format!("    {op}\n");
        assert!(body.contains(&key));
        body = body.replacen(&key, &format!("  {label}:\n{key}"), 1);
    }
    body.replace(
        "    b.eq second\n    add x9",
        "    b.eq second\n  left_addr:\n    add x9",
    )
    .replace(
        "    add x9, x4, x12, lsl #3\n    ldp",
        "    add x9, x4, x12, lsl #3\n  right_load:\n    ldp",
    )
}

fn solver_source() -> String {
    let wide = view_source().replace(" or next>edges.len", "").replace(
        "while end-k>=2:\n    invariant k<=end",
        "while edges.len-k>=2:\n    invariant k<=edges.len",
    );
    family_source(&wide, true)
}

fn solver_module() -> laser_ir::IrModule {
    let beam = laser_syntax::compact::lower_selection(&solver_source())
        .unwrap()
        .0;
    let module = laser_ir::elaborate_k("events", &beam, &[], None).0;
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    module
}

#[test]
fn keep_words_and_distinguish_skipped_edits_from_read_order() {
    let module = solver_module();
    let text = asserted(SOLVER);
    let good = Region::parse(&module, &text).unwrap();
    let base = Region::parse(&module, SOLVER).unwrap();
    let (proof, a) = good.direct_caller("checked", LIMIT).unwrap();
    let (plain, b) = base.direct_caller("checked", LIMIT).unwrap();
    assert_eq!(a.words, b.words);
    assert_eq!(a.driver, b.driver);
    assert!(proof.contains("EventHistories image views graph requestedEvents"));
    assert!(!plain.contains("EventHistories"));
    let events = good.event_contract().unwrap();
    assert_eq!(
        events.reads,
        [23, 24, 25, 47, 50, 51, 52, 64, 88, 95, 127, 132]
    );
    assert_eq!(events.writes, [67, 68]);
    assert_eq!(events.order, [67, 68]);
    assert!(events.unclaimed.is_empty());
    assert!(base.event_contract().is_none());
    let partial = text.replace(
        "  read 32 from defs[x8*8] via row_def at def_bits since row\n",
        "",
    );
    let part = Region::parse(&module, &partial).unwrap();
    assert_eq!(part.event_contract().unwrap().unclaimed, [50]);
    let actual = &good.report().instructions;
    assert_eq!((actual.len(), actual[121].word), (141, 0x17ffffc5));
    // A concrete boundary of the property. Keep labels, destinations
    // and order unchanged, but reverse the two halves being stored.
    // The assertions alone cannot distinguish the payloads. Never run it.
    let flipped = text.replace("stp q16, q17, [x11]", "stp q17, q16, [x11]");
    let wrong = Region::parse(&module, &flipped).unwrap();
    assert_ne!(wrong.report().instructions[67].word, actual[67].word);
    assert_eq!(
        wrong.event_contract().unwrap().conclusion,
        events.conclusion
    );
    // Only the store order distinguishes the jump around both stores.
    let bypass = text.replace("    b commit\n", "    b latch\n");
    let no_order = bypass
        .lines()
        .filter(|s| !s.trim().starts_with("stores "))
        .collect::<Vec<_>>()
        .join("\n");
    let jumped = Region::parse(&module, &no_order).unwrap();
    assert_eq!(jumped.report().instructions[121].word, 0x17ffffd0);
    let reject = |src: &str, msg: &str| {
        assert_ne!(src, text);
        let err = Region::parse(&module, src)
            .err()
            .expect("unexpected success");
        assert!(err.contains(msg), "{msg}: {err}");
    };
    reject(&bypass, "incomplete stores");
    for (old, new, msg) in [
        (
            "  input_address:",
            "    add x8, x8, #4\n  input_address:",
            "not preserved",
        ),
        (
            "  links:\n    ldp w11, w12",
            "  links:\n    ldp w12, w11",
            "W pair lane",
        ),
        ("x12@links.1", "x12@links.0", "W pair lane"),
        (
            "ldp w11, w12, [x9]\n    add x13",
            "ldp w12, w11, [x9]\n    add x13",
            "W pair lane",
        ),
        ("x11@edge.0", "x11@edge.1", "W pair lane"),
        ("x11@edge.0", "x11@unknown.0", "unknown label"),
        ("x11@edge.0", "x11@limits.0", "W pair lane"),
        (
            "add x9, x4, x12, lsl",
            "add x9, x5, x12, lsl",
            "base(incoming)",
        ),
        (
            "  handler_input:",
            "    stp q0, q1, [x5]\n  handler_input:",
            "intervening store",
        ),
        ("incoming[x11", "after[x11", "base(after)"),
        ("graph[x8*4+8]", "graph[x8*4]", "fixed 8-byte"),
        (
            "read 32 from incoming",
            "read 16 from incoming",
            "fixed 16-byte",
        ),
        ("x11@edge.0*8", "x11@edge.0*4", "scaled by 4"),
        ("x11@edge.0*8", "x11@edge.0*3", "power-of-two"),
        (
            "  target:",
            "    mov x11, #0\n  target:",
            "fresh address or index",
        ),
        (
            "  handler_input:",
            "    lsr w9, w8, #0\n  handler_input:",
            "fresh address or index",
        ),
        (
            "  handler_input:",
            "    stp q0, q1, [x9]\n  handler_input:",
            "intervening store",
        ),
        (
            "  save_after:\n    stp q16, q17, [x11]\n  save_incoming:\n    stp q0, q1, [x12]",
            "  save_incoming:\n    stp q0, q1, [x12]\n  save_after:\n    stp q16, q17, [x11]",
            "out-of-order store",
        ),
        (
            "stp q16, q17, [x11]\n  save_incoming:\n    stp q0, q1, [x12]",
            "stp q0, q1, [x12]\n  save_incoming:\n    stp q16, q17, [x11]",
            "fixed 32-byte write",
        ),
        (
            "  save_incoming:",
            "    b invalid\n  save_incoming:",
            "unreachable",
        ),
        (
            "  save_incoming:",
            "    cbz x8, invalid\n  save_incoming:",
            "cannot abandon",
        ),
        (
            "from row to latch",
            "from done to latch",
            "cannot start at return",
        ),
        ("except invalid", "except pass", "straight"),
    ] {
        reject(&text.replacen(old, new, 1), msg);
    }
}

#[test]
fn access_assertions_transfer_but_skipping_a_row_changes_store_order() {
    let m = solver_module();
    let skip = include_str!("../../../../../../examples/ibex3/bytecode/adjacent_skip.lsrm");
    // Only the labels for the join, the first ADD and the latch differ.
    let marked = asserted(skip)
        .replace(
            "    b.eq combine\n    add x9",
            "    b.eq combine\n  left_addr:\n    add x9",
        )
        .replace("  row_def:\n", "")
        .replace("via row_def", "via normals")
        .replace("    cbz x9, advance", "    cbz x9, latch")
        .replace("  advance:\n", "");
    let err = Region::parse(&m, &marked).err().unwrap();
    assert!(err.contains("incomplete stores"), "{err}");
    let accesses = marked.replace(
        "  stores save_after,save_incoming from row to latch except invalid\n",
        "",
    );
    let g = Region::parse(&m, &accesses).unwrap();
    let original = Region::parse(&m, skip).unwrap();
    let (_, leaf) = g.direct_caller("checked", LIMIT).unwrap();
    let (_, before) = original.direct_caller("checked", LIMIT).unwrap();
    assert_eq!(leaf.words, before.words);
    assert_eq!(leaf.words.len(), 150);
    let events = g.event_contract().unwrap();
    assert_eq!((events.reads.len(), events.writes.len()), (12, 2));
    assert!(events.unclaimed.is_empty() && events.order.is_empty());
}

// This is the static interface of examples/direct/windows/forward.py.
// A signature supplies register widths. The fixture is never a candidate
// for execution, and does not claim equivalence to forward.lsrk.
const FORWARD: &str = "machine arm64 graph:
  bind x0=base(log)
  bind w5=len(log)
  bind x6=count
  bind w7=limit
  bind x8=cursor
  read 8 from log[x8*4] via row at header since row
  read 8 from log[x8*4+8] via row at verify since row
  returns x6
  shape:
    tbnz w5, #0, fail
    tbnz w5, #1, fail
    tbnz w5, #2, fail
    tbnz w5, #3, fail
    cbz x6, done
    mov x10, #0
  row:
    add x9, x0, x8, lsl #2
  advance:
    add x8, x8, #4
  header:
    ldp w11, w12, [x9]
    cbz w12, next
    cmp w11, w7
    b.hs fail
  verify:
    ldp w13, w14, [x9, #8]
    cmp w13, w14
    b.ne fail
    lsr w14, w8, #0
  next:
    add x10, x10, #1
    eor x9, x10, x6
    cbnz x9, row
  done:
    ret
  fail:
    ret
";

#[test]
fn forward_address_must_be_fresh_even_when_the_register_survives() {
    let src = "fn graph(log:Slice[u8],count:u64,limit:u32,cursor:u64)->u64:\n  facets no_gc, fuel\n  return count\n";
    let beam = laser_syntax::compact::lower(src).unwrap();
    let m = laser_ir::elaborate_k("forward", &beam, &[], None).0;
    let g = Region::parse(&m, FORWARD).unwrap();
    assert!(
        g.report().diagnostics.is_empty(),
        "{:?}",
        g.report().diagnostics
    );
    let words: Vec<_> = g.report().instructions.iter().map(|i| i.word).collect();
    assert_eq!(
        words,
        [
            0x37000285, 0x37080265, 0x37100245, 0x37180225, 0xb40001e6, 0xd280000a, 0x8b080809,
            0x91001108, 0x2940312b, 0x340000ec, 0x6b07017f, 0x54000122, 0x2941392d, 0x6b0e01bf,
            0x540000c1, 0x53007d0e, 0x9100054a, 0xca060149, 0xb5fffe89, 0xd65f03c0, 0xd65f03c0
        ]
    );
    for target in ["advance", "header"] {
        for scratch in ["x9", "x15"] {
            let changed = FORWARD
                .replace("eor x9", &format!("eor {scratch}"))
                .replace("cbnz x9, row", &format!("cbnz {scratch}, {target}"));
            let err = Region::parse(&m, &changed).err().unwrap();
            assert!(err.contains("fresh address"), "{err}");
        }
    }
}

fn gather() -> (laser_ir::IrModule, String) {
    let source = include_str!("../../../../../../examples/direct/row_gather.lsrk");
    let beam = laser_syntax::compact::lower(source).unwrap();
    let m = laser_ir::elaborate_k("read", &beam, &[], None).0;
    let text=include_str!("../../../../../../examples/direct/row_gather.lsrm")
        .replace("  returns x6","  read 8 from data[x2*4] via address at pair since next\n  read 8 from values[x4@pair.1*4] via lookup at result since next\n  returns x6")
        .replace("    add x3, x0","  address:\n    add x3, x0")
        .replace("    ldp w5","  pair:\n    ldp w5")
        .replace("    add x3, x7","  lookup:\n    add x3, x7")
        .replace("    ldr x4","  result:\n    ldr x4");
    (m, text)
}

#[test]
fn byte_scale_and_pair_lane_are_independent_of_row_width() {
    let (m, text) = gather();
    let g = Region::parse(&m, &text).unwrap();
    let (proof, _) = g.direct_caller("digest", LIMIT).unwrap();
    assert!(proof.contains("EventHistories image views graph requestedEvents"));
    assert!(proof.contains("RowAddresses image indexing graph clocks requested"));
    // x4 holds the measured index at lookup. It may be retired after the ADD.
    Region::parse(&m, &text.replace("  result:", "    mov x4, #0\n  result:")).unwrap();
    for (old, new) in [
        ("w5, w4", "w4, w5"),
        ("@pair.1", "@pair.0"),
        ("@pair.1", "@pair.2"),
        ("@pair.1", "@pair"),
        ("x4@pair", "w4@pair"),
        ("*4] via lookup", "*8] via lookup"),
        ("at pair since next", "at pair since start"),
        ("  lookup:", "    mov x4, #0\n  lookup:"),
        ("  result:", "    ldp w5, w3, [x0]\n  result:"),
        ("  result:", "    ldp w3, w5, [x0]\n  result:"),
        ("  result:", "    ldr x5, [x3], #0\n  result:"),
        ("  result:", "    ldp w4, w5, [x3], #0\n  result:"),
        ("  result:", "    umov x3, v0.d[0]\n  result:"),
        ("  result:", "    lsr w3, w4, #0\n  result:"),
        ("  result:", "    add x3, x3, #8\n  result:"),
        ("  result:", "    add x7, x7, #0\n  result:"),
        ("    ldr x4, [x3]", "    ldr x4, [x3], #8"),
        ("    ldr x4, [x3]", "    str x4, [x3]"),
        ("    ldr x4, [x3]", "    ldr x4, [x3, #8]"),
    ] {
        assert!(
            Region::parse(&m, &text.replacen(old, new, 1)).is_err(),
            "{old} -> {new}"
        );
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_event_tables_must_start_empty_and_follow_actual_words() {
    let (m, text) = gather();
    let g = Region::parse(&m, &text).unwrap();
    let (mut proof, _) = g.direct_caller("digest", LIMIT).unwrap();
    proof.push_str(&g.event_contract().unwrap().conclusion);
    proof.push_str(r#"
namespace Laser.RegionCredits
set_option maxRecDepth 12000
set_option maxHeartbeats 6000000
def firstRead := requestedEvents.getD 0 (.stores ⟨0,0,none,[]⟩)
def secondRead := requestedEvents.getD 1 (.stores ⟨0,0,none,[]⟩)
def firstTable := eventStates.getD 0 []
example : !requestSet [] := by decide +kernel
example : !requestSet [firstRead,firstRead] := by decide +kernel
-- Both destinations, both forms of zero writeback, W and UMOV.
def memoryAt3 : Step := ⟨16,3,0,8,0,[(1,[])]⟩
def normalStep : Step := ⟨16,16,0,0,0,[(1,[])]⟩
example : transfer [(3,true)] [] 0 0x28c01464 memoryAt3 := by decide +kernel
example : transfer [(3,true)] [] 0 0xf8400465 memoryAt3 := by decide +kernel
example : eventWrites memoryAt3 0x28c01464 3 := by decide +kernel
example : eventWrites memoryAt3 0xf8400465 3 := by decide +kernel
example : eventWrites memoryAt3 0x29401464 4 := by decide +kernel
example : eventWrites memoryAt3 0x29401464 5 := by decide +kernel
example : !eventWrites memoryAt3 0x29401464 3 := by decide +kernel
example : eventWrites normalStep 0x4e083c03 3 := by decide +kernel
example : eventWrites normalStep 0x53007c03 3 := by decide +kernel
example : eventStore memoryAt3 0x29001464 := by decide +kernel
-- No history at entry. A nonempty fabricated state is not a seed.
example : !(eventEdges image graph firstRead (firstTable.set 0 [5])) := by decide +kernel
example : !(eventEdges image graph firstRead (firstTable.set 6 [])) := by decide +kernel
example : !(spansCode graph [0] entryTree.tail) := by decide +kernel
example : !(eventsOK image views graph requestedEvents eventStates.tail entryTree) := by decide +kernel
-- Replace the scale, the pair lane, or the read itself while
-- retaining the original requests.
example : !(secondRead.shape (image.set 9 0x8b0404e3) views graph
    (requestedEvents.take 1)) := by decide +kernel
example : !(secondRead.shape (image.set 6 0x29401464) views graph
    (requestedEvents.take 1)) := by decide +kernel
example : !(secondRead.shape (image.set 10 0xf9400464) views graph
    (requestedEvents.take 1)) := by decide +kernel
example : !(secondRead.shape image views graph []) := by decide +kernel
end Laser.RegionCredits
"#);
    replay_certificate(&Scratch::new().unwrap(), &proof).unwrap();
    // Delete the final request AND its table. Even a valid proof for
    // that smaller contract cannot discharge the original conclusion.
    let shorter = text.replace(
        "  read 8 from values[x4@pair.1*4] via lookup at result since next\n",
        "",
    );
    let partial = Region::parse(&m, &shorter).unwrap();
    let (mut truncated, _) = partial.direct_caller("digest", LIMIT).unwrap();
    truncated.push_str(&g.event_contract().unwrap().conclusion);
    let err = replay_certificate(&Scratch::new().unwrap(), &truncated)
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("mismatch") && err.contains("EventHistories"),
        "{err}"
    );
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_event_solver_rejects_swapped_destinations_and_lost_stores() {
    let m = solver_module();
    let source = asserted(SOLVER);
    let g = Region::parse(&m, &source).unwrap();
    let shorter = source.replace(
        "  stores save_after,save_incoming from row to latch except invalid\n",
        "",
    );
    let partial = Region::parse(&m, &shorter).unwrap();
    let (mut truncated, _) = partial.direct_caller("checked", LIMIT).unwrap();
    truncated.push_str(&g.event_contract().unwrap().conclusion);
    let err = replay_certificate(&Scratch::new().unwrap(), &truncated)
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("mismatch") && err.contains("EventHistories"),
        "{err}"
    );
    let (mut proof, _) = g.direct_caller("checked", LIMIT).unwrap();
    proof.push_str(&g.event_contract().unwrap().conclusion);
    proof.push_str(
        r#"
namespace Laser.RegionCredits
set_option maxRecDepth 12000
set_option maxHeartbeats 6000000
def firstStore := requestedEvents.getD 12 (.stores ⟨0,0,none,[]⟩)
def sequenceClaim := requestedEvents.getD 14 (.stores ⟨0,0,none,[]⟩)
example : !requestSet (requestedEvents ++ [sequenceClaim]) := by decide +kernel
def skipStores := graph.modify 121 fun s =>
  { s with op := { s.op with edges := [(73,[])] } }
example : !(sequenceClaim.shape (image.set 45 0xd65f03c0) views graph
    (requestedEvents.take 14)) := by decide +kernel
example : !(firstStore.shape (image.set 67 (image.getD 68 0)) views graph
    (requestedEvents.take 12)) := by decide +kernel
example : !(sequenceClaim.shape image views graph []) := by decide +kernel
example : !(eventEdges (image.set 121 0x17ffffd0) skipStores sequenceClaim
    (eventStates.getD 14 [])) := by decide +kernel
end Laser.RegionCredits
"#,
    );
    replay_certificate(&Scratch::new().unwrap(), &proof).unwrap();
}

// @ref LLP 0047.010.002#revision — run a separate experiment on the
// same image. No user proof input enters the compiler.
#[path = "../../../../../../examples/ibex3/bytecode/commit_tests.rs"]
mod commit_tests;
