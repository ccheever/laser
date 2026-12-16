//! @ref LLP 0041#counted-loop-expressions — the author need not spell
//! out an intermediate let just to use a counted loop.
use super::{LASER, Trial};

const ENDS: &str = r#"fn set_end(edit n: u32) -> u32:
  n=1
  return 5

fn limit(n: u32) -> u32:
  return n

@export_abi
pub fn last(n: u64, lo, hi: u32) -> u32:
  facets fuel
  var x: u32=0
  var count: u32=2
  for i in 0..<limit(2):
    x=x+%1
  for i in 0..<as_u32(n):
    x=x+%1
  for i in 0..<hi/2:
    x=x+%1
  for i in 0..<hi-%lo:
    x=x+%1
  for i in 0..<count:
    count=0
    x=x+%1
  count=4
  for i in count..<set_end(edit n: count):
    x=x+%1
  return x+%count

pub fn test_once() -> bool:
  return last(n: 3, lo: 1, hi: 4)==14
"#;

#[test]
fn capture_both_bounds_once_in_source_order() {
    let t = Trial::new("bounds");
    t.build(ENDS, true);
    let report = t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    assert!(report.contains("\"passed\":1"), "{report}");
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--lean",
            "--target=wasm32",
            "-o",
            "d.wasm",
        ],
        true,
    );
}

#[test]
fn cancellation_in_a_range_fact_survives_until_the_arena_edit() {
    let t = Trial::new("drain");
    let src = r#"@export_abi
pub fn drain(n: u32) -> u32:
  facets no_gc, fuel
  var pending: Arena[u32]=arena_new(0)
  if not pending.push(n): return 0
  var x: u32=0
  while pending.len>0:
    let item=pending.at(pending.len-1)
    let _=pending.pop()
    x=x+%item
  return x
pub fn test_last() -> bool:
  return drain(7)==7
"#;
    t.build(src, true);
    let report = t.run(
        LASER,
        &["verify", "decision.lsrk", "--lean", "--json"],
        true,
    );
    assert!(
        report.contains("\"lean_approved_sites\":3") && report.contains("\"lean_total_sites\":3"),
        "{report}"
    );
    t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    let bad = src
        .replace("pending.len-1", "pending.len-2")
        .replace("  var pending", "  certify no_trap\n  var pending");
    assert!(t.build(&bad, false).contains("failed certify no_trap"));
}

#[test]
fn checked_size_is_bounded_only_after_successful_addition() {
    let t = Trial::new("plus");
    let src = r#"@export_abi
pub fn sum(count: u32) -> f64:
  var data: FixedArray[f64,20]=fixed_new()
  let size=count+1
  for j in 0..<size:
    data[j]=1.0
  var total=0.0
  for j in 0..<size:
    total=total+data[count-j]
  return total
"#;
    t.build(src, true);
    let r = t.run(
        LASER,
        &["verify", "decision.lsrk", "--lean", "--json"],
        true,
    );
    assert!(
        r.contains("arith_overflow") && r.contains("bounds_check"),
        "{r}"
    );
    let bad = src.replace("  var data", "  certify no_trap\n  var data");
    assert!(t.build(&bad, false).contains("failed certify no_trap"));
    t.write(
        "caller.rs",
        r#"mod decision;
fn main() {
    assert_eq!(decision::sum(19), Ok(20.0));
    assert!(decision::sum(20).is_err());
    assert!(decision::sum(u32::MAX).is_err());
}"#,
    );
    t.run(
        "rustc",
        &[
            "--edition=2024",
            "caller.rs",
            "-Lnative=.",
            "-lstatic=decision",
        ],
        true,
    );
    t.run("./caller", &[], true);
}

#[test]
fn name_the_loop_and_separate_caller_from_callee_on_both_targets() {
    let t = Trial::new("lines");
    let mut src =
        "fn limit(n: u32) -> u32:\n  return n\n\nfn walk(n: u32) -> u32:\n  facets fuel\n"
            .to_owned();
    for i in 0..34 {
        src.push_str(&format!("  let pad{i}: u32={i}\n"));
    }
    src.push_str(
        "  var t: u32=0
  for i in 0..<limit(n):
    t=t+%1
  return t

@export_abi
pub fn caller(n: u32) -> u32:
  return walk(n)
",
    );
    t.write("decision.lsrk", &src);
    for target in ["--target=native64", "--target=wasm32"] {
        let msg = t.run(LASER, &["build", "decision.lsrk", "--lean", target], false);
        for expected in [
            "decision.walk (function 1)",
            "declared on K line 4",
            "loop on K line 41",
            "decision.caller (function 2)",
            "Calls walk, whose cutpoint check also failed",
        ] {
            assert!(msg.contains(expected), "{expected} missing in {msg}");
        }
    }
}

#[test]
fn editing_a_container_changes_later_accesses_but_not_the_trip_count() {
    let t = Trial::new("extent");
    let src = r#"@export_abi
pub fn visit(grow: bool) -> u32:
  facets fuel
  var rows: Arena[u32]=arena_new(128)
  if not rows.fill(2,5): return 0
  var sum: u32=0
  for i in 0..<rows.len:
    sum=sum+%rows[i]
    if grow:
      if not rows.push(3): return 0
    else:
      rows.clear()
      if not rows.push(9): return 0
  return sum

pub fn test_two() -> bool:
  return visit(true)==10
"#;
    t.build(src, true);
    t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    t.write(
        "caller.rs",
        r#"mod decision;
fn main() {
    assert_eq!(decision::visit(true), Ok(10));
    assert!(decision::visit(false).is_err());
}"#,
    );
    t.run(
        "rustc",
        &[
            "--edition=2024",
            "caller.rs",
            "-Lnative=.",
            "-lstatic=decision",
        ],
        true,
    );
    t.run("./caller", &[], true);
    let bad = src.replace("visit(true)", "visit(false)");
    t.write("decision.lsrk", &bad);
    let log = t.run(LASER, &["test", "decision.lsrk", "--json"], false);
    assert!(log.contains("\"passed\":0"), "{log}");
}

// @ref LLP 0034.007#arena-loop-bounds — the hint must never waive a
// cutpoint failure or establish a bound after an edit.
#[test]
fn k_points_out_editable_counted_bounds_without_trusting_them() {
    let t = Trial::new("counted-arena");
    let verify = |text: &str, code: i32| {
        t.write("tokens.lsrk", text);
        t.run(
            LASER,
            &["verify", "tokens.lsrk", "--lean", "--json"],
            code == 0,
        )
    };
    let source = include_str!("../../../../examples/break_tokens.lsrk");
    let direct = source.replace(
        "let count=tokens.len\n\tfor i in 0..<count:",
        "for i in 0..<tokens.len:",
    );
    let hint = "passes edit tokens to link.";
    assert!(!verify(&direct, 0).contains(hint));
    let padding = (0..35)
        .map(|i| format!("let pad{i}: u32={i}\n\t"))
        .collect::<String>();
    let crowded = direct.replace(
        "for i in 0..<tokens.len:",
        &(padding + "for i in 0..<tokens.len:"),
    );
    let msg = verify(&crowded, 1);
    assert!(msg.contains("LEAN_CUTPOINT_FAIL"));
    assert_eq!(msg.matches(hint).count(), 1);
    assert!(msg.contains("let count=tokens.len"));
    assert!(msg.contains("if the arena can shrink"));
    assert!(!verify(source, 0).contains(hint));

    let shrinking = "fn shrink(edit tokens: Arena[u32]) -> bool:
  facets no_gc
  return tokens.pop()

pub fn walk(edit tokens: Arena[u32]) -> u32:
  facets no_gc, fuel
  certify no_trap
  let count=tokens.len
  var n: u32=0
  for i in 0..<count:
    let removed=shrink(edit tokens:)
    n=tokens.at(i)
  return n
";
    let implicit = shrinking
        .replace("  let count=tokens.len\n", "")
        .replace("0..<count:", "0..<tokens.len:");
    for source in [shrinking, &implicit] {
        let msg = verify(source, 1);
        assert!(
            msg.contains("bounds_check") && !msg.contains("LEAN_CUTPOINT_FAIL"),
            "{msg}"
        );
        assert!(!msg.contains("Try binding let"));
    }
}

// @ref LLP 0041#invariants-on-dynamic-loops
const GUARDED: &str = r#"fn available(i,n: u32) -> bool:
  return i<n

pub fn scan(a: Slice[u8]) -> u32:
  facets no_gc, fuel
  var i:u32=0
  while available(i:, n:a.len) and a[i]==0:
    // Both clauses belong to the loop even after a comment.
    invariant i<=a.len
    invariant i<2
    i+=1
    continue
  return i

pub fn test_loop() -> bool:
  return scan(b"")==0 and scan(b"\0\0")==2 and scan(b"\0\0x")==2
"#;

#[test]
fn indexed_while_checks_each_entered_iteration_after_its_guard() {
    let t = Trial::new("loop-clauses");
    t.write("app.lsrk", GUARDED);
    let good = t.run(LASER, &["test", "app.lsrk", "--json"], true);
    assert!(good.contains("\"passed\":1"), "{good}");
    let bad = GUARDED.replace("i<2", "i<1");
    t.write("app.lsrk", &bad);
    let failed = t.run(LASER, &["test", "app.lsrk"], false);
    assert!(failed.contains("invariant"), "{failed}");
    let bad_entry = GUARDED.replace("i<2", "i>0");
    t.write("app.lsrk", &bad_entry);
    let log = t.run(LASER, &["verify", "app.lsrk", "--lean"], true);
    assert!(log.contains("loop invariant not proved on entry"), "{log}");
    t.write(
        "app.lsrk",
        &bad_entry.replace("available(i:, n:a.len) and a[i]==0", "a[i]==0"),
    );
    let log = t.run(LASER, &["verify", "app.lsrk", "--lean"], true);
    assert!(log.contains("loop invariant not proved on entry"), "{log}");
}

#[test]
fn misplaced_and_ill_typed_clauses_are_diagnosed() {
    let t = Trial::new("invalid-clauses");
    for (body, reason) in [
        ("invariant depht<12", "LSR0102"),
        ("invariant i", "LSR0105"),
        ("invariant not i", "LSR0105"),
        ("invariant true and i", "LSR0105"),
        ("i+=1\n    invariant i<2", "start of a loop"),
    ] {
        t.write("app.lsrk", &GUARDED.replace("invariant i<2", body));
        let log = t.run(LASER, &["check", "app.lsrk"], false);
        assert!(log.contains(reason), "{body}: {log}");
    }
    for (clause, reason) in [
        ("requires n", "LSR0105"),
        ("requires nn>1", "LSR0102"),
        ("ensures results>=0", "LSR0102"),
        ("ensures result", "LSR0105"),
    ] {
        t.write(
            "app.lsrk",
            &format!("pub fn f(n:u32) -> u32:\n  {clause}\n  return n\n"),
        );
        let log = t.run(LASER, &["check", "app.lsrk"], false);
        assert!(log.contains(reason), "{clause}: {log}");
    }
}

// @ref LLP 0043.002#revision — keep one slot for the guarded index.
// Reading a descriptor in another alias, or only in a clause, still counts.
#[test]
fn proof_slots_ignore_only_unread_descriptors() {
    let t = Trial::new("proof-slots");
    let mut prefix =
        String::from("pub fn pick(s:Slice[u8],x:u32) -> u8:\n  facets no_gc, fuel\n  certify no_trap\n");
    for i in 0..33 {
        prefix.push_str(&format!("  let d{i}=s\n"));
    }
    let check = |body: &str, ok: bool| {
        t.write("guard.lsrk", &format!("{prefix}{body}"));
        t.run(LASER, &["verify", "guard.lsrk", "--lean", "--json"], ok)
    };
    let good = "  let i=x\n  if i>=s.len: return 0\n  return s[i]\n";
    for op in ["i>=s.len", "s.len<=i"] {
        let log = check(&good.replace("i>=s.len", op), true);
        assert!(log.contains("\"lean_approved_sites\":1"), "{log}");
    }
    check(&good.replace("i>=", "i>"), false);
    check(
        "  var i=x\n  if i>=s.len: return 0\n  i=s.len\n  return s[i]\n",
        false,
    );
    let mut live = String::new();
    for i in 0..31 {
        live.push_str(&format!("  let keep{i}=d{i}\n"));
    }
    let log = check(&format!("{live}{good}"), false);
    assert!(log.contains("32-variable limit"), "{log}");

    let src = format!(
        "{prefix}  let q=d3\n  while false:\n    invariant d4.len==s.len\n    break\n{good}"
    );
    let beam = laser_syntax::compact::lower(&src).unwrap();
    let m = laser_ir::elaborate_k("guard", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let f = &m.functions[0];
    let slots = laser_verify::build_module_trace_schedules(&m);
    let tracked = &slots[&f.id].tracked_lens;
    let names: Vec<_> = tracked
        .iter()
        .map(|id| f.locals[id.0 as usize].name.as_str())
        .collect();
    assert_eq!(names, ["s", "d3", "d4"]);
}

// @ref LLP 0043#break-in-a-match-arm — an explicit source break exits
// the nearest loop. The implicit C case ending exits only its switch.
#[test]
fn breaks_cross_switches_but_stop_at_the_inner_loop() {
    let t = Trial::new("match-loop");
    let k = r#"sum Step:
  Stop
  Go
@export_abi
pub fn test_stop() -> bool:
  var count:u32=0
  for i in 0..<4:
    count+=1
    let x=Step.Stop
    match x:
      Step.Stop: break
      Step.Go: continue
    count+=10
  return count==1

@export_abi
pub fn test_nested() -> bool:
  var n:u32=0
  var passes:u32=0
  while passes<4:
    passes+=1
    match Step.Go:
      Step.Stop: break
      Step.Go:
        for i in 0..<4:
          n+=1
          match Step.Go:
            Step.Stop: return false
            Step.Go:
              if i==0: continue
              break
          n+=10
        if passes==1: continue
        match Step.Stop:
          Step.Stop: break
          Step.Go: return false
    n+=100
  return passes==2 and n==4
"#;
    t.write("control.lsrk", k);
    t.run(LASER, &["test", "control.lsrk"], true);
    t.run(
        LASER,
        &[
            "build",
            "control.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "stop.wasm",
        ],
        true,
    );
    t.run(
        "node",
        &[
            "-e",
            r#"
const bin = require("fs").readFileSync("stop.wasm")
const e = new WebAssembly.Instance(new WebAssembly.Module(bin)).exports
const p = e.memory.grow(1)*65536
for(const f of [e.laser_test_stop,e.laser_test_nested]){
    const mem=new Uint8Array(e.memory.buffer)
    mem[p]=0
    if(f(p)!==0 || mem[p]!==1) process.exit(1)
}
"#,
        ],
        true,
    );
    let beam = r#"pub fn test_integer() -> bool {
    var n:u32 = 0
    for i in 0..4 {
        n = n + 1
        match i {
            0 => { continue }
            _ => { break }
        }
        n = n + 9
    }
    return n == 2
}
"#;
    t.write("integer.lsr", beam);
    t.run(LASER, &["test", "integer.lsr"], true);
}

// @ref LLP 0043.002#store-priority — the index must be evaluated before
// the RHS load, even when all the earlier arithmetic results fill the pack.
#[test]
fn saved_store_indices_compete_only_with_spare_bindings() {
    let t = Trial::new("saved-store");
    let src = r#"pub fn write(edit rows:Slice[u64],start,prefix,k:u32,src:Slice[u64]) -> u32:
  facets no_gc
  certify no_trap, bounds_eliminated
  if start>=100: return 0
  if prefix>=100: return 0
  if k>=100: return 0
  let dest=start+prefix+k
  if dest>=rows.len or rows.len-dest<3: return 0
  if src.len<3: return 0
CHECKS  rows[dest]=src[0]
  rows[dest+1]=src[1]
  rows[dest+2]=src[2]
  return rows.tail_mut(dest+3).len
"#;
    let verify = |text: &str, ok| {
        t.write("saved.lsrk", text);
        t.run(LASER, &["verify", "saved.lsrk", "--lean", "--json"], ok)
    };
    let mut checks = String::new();
    for i in 1..=26 {
        checks.push_str(&format!("  if start+{i}==as_u32(src[0]): return 0\n"));
        if i >= 23 {
            let log = verify(&src.replace("CHECKS", &checks), true);
            let n = 13 + i * 2;
            assert!(log.contains(&format!("\"lean_approved_sites\":{n}")), "{log}");
        }
    }
    let good = src.replace("CHECKS", &checks);
    for (from, to) in [
        ("dest<3", "dest<2"),
        ("src.len<3", "src.len<2"),
        ("if start>=100: return 0", ""),
        ("dest+2]", "dest+3]"),
    ] {
        let log = verify(&good.replace(from, to), false);
        assert!(log.contains("failed certify"), "{log}");
    }
    let beam = laser_syntax::compact::lower(&good).unwrap();
    let m = laser_ir::elaborate_k("saved", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let f = &m.functions[0];
    let schedule = laser_verify::build_module_trace_schedules(&m);
    let tracked = &schedule[&f.id].tracked_locals;
    let mut saved = 0;
    for stmt in &f.body {
        if let laser_ir::IrStmt::SliceStore {
            index: laser_ir::PureExpr::Local(id, ..),
            ..
        } = stmt
        {
            assert!(tracked.contains(id));
            saved += usize::from(f.locals[id.0 as usize].is_temp);
        }
    }
    assert_eq!(saved, 2);
    let witness = || laser_verify::build_module_lsrw(&m, "", "").0;
    assert_eq!(witness(), witness());

    // A competing saved arithmetic value still needs its own proof.
    let competing = good
        .replace("Slice[u64]", "Slice[u8]")
        .replace("start+25==as_u32(src[0])", "start+25+as_u32(src[0])==0");
    let log = verify(&competing, false);
    assert!(log.contains("arith_overflow"), "{log}");
    assert!(log.contains("\"lean_approved_sites\":65"), "{log}");
    let params = (0..25).map(|i| format!(",a{i}")).collect::<String>();
    let full = src.replace("CHECKS", "").replace("k:u32", &format!("k{params}:u32"));
    let log = verify(&full, false);
    assert!(log.contains("saved store index at the 32-variable limit"), "{log}");
    assert!(log.contains("\"lean_approved_sites\":11"), "{log}");
}
