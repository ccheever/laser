//! Run compact source through the same elaborator and checked interpreter as Beam.
use super::*;

fn module(body: &str) -> IrModule {
    let input =
        format!("fn run(edit s: Slice[u32], a, b, c: u32) -> u32:\n  facets fuel, no_gc\n{body}\n");
    let beam = laser_syntax::compact::lower(&input).unwrap();
    let m = elaborate_source("k", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}
fn run(m: &IrModule, a: usize, b: usize, c: usize) -> (i128, Vec<Val>) {
    let state = Val::Slice((0..8).map(Val::Int).collect());
    let mut args = [
        state,
        Val::Int(a as i128),
        Val::Int(b as i128),
        Val::Int(c as i128),
    ];
    let outcome = PilotState::new(m, 10_000).eval_fn("run", &mut args);
    let ExecOutcome::Return(Val::Int(n)) = outcome else {
        panic!("{outcome:?}")
    };
    let Val::Slice(s) = args[0].clone() else {
        panic!()
    };
    (n, s)
}
#[test]
fn copy_handles_overlap_and_empty_spans() {
    let m = module("  s.copy(a,b,c)\n  return 1");
    for a in 0..=8 {
        for b in 0..=8 {
            for c in 0..=8 - a.max(b) {
                let mut expect: Vec<_> = (0..8).collect();
                expect.copy_within(b..b + c, a);
                assert_eq!(
                    run(&m, a, b, c).1,
                    expect.into_iter().map(Val::Int).collect::<Vec<_>>()
                );
            }
        }
    }
}

#[test]
fn guarded_reads_and_dynamic_loop_conditions() {
    let m = module(
        "  if (a>=s.len or s[a]==0): return 99\n  var i=0\n  while i<a and s[i]!=b:\n    i+=1\n  return i",
    );
    assert_eq!(run(&m, 9, 7, 0).0, 99);
    assert_eq!(run(&m, 7, 2, 0).0, 2);
    assert_eq!(run(&m, 3, 6, 0).0, 3);
}

#[test]
fn counted_loop_captures_end_and_slice_arguments() {
    let m = module(
        "  var end=4\n  for i in 0..<end:\n    end+=1\n  s.fill(1,4,s[6])\n  s.swap(0,1)\n  return end",
    );
    let (n, s) = run(&m, 0, 0, 0);
    assert_eq!(n, 8);
    assert_eq!(s, [6, 0, 6, 6, 4, 5, 6, 7].map(Val::Int));
}

#[test]
fn adjacent_shifts_match_row_moves() {
    let m = module(
        "  let row=s[a]\n  if a<b: s.copy(a,a+1,b-a)\n  if b<a: s.copy(b+1,b,a-b)\n  s[b]=row\n  return row",
    );
    for a in 0..8 {
        for b in 0..8 {
            let mut expected: Vec<_> = (0..8).map(Val::Int).collect();
            let value = expected.remove(a);
            expected.insert(b, value);
            assert_eq!(run(&m, a, b, 0), (a as i128, expected));
        }
    }
}

#[test]
fn field_writes_require_mutability_and_a_matching_value() {
    let check = |body: &str| {
        let src = format!(
            "record State:\n  n: u32\nfn run(s: State, edit out_state: State) -> u32:\n  let local=s\n  {body}\n  return out_state.n\n"
        );
        let beam = laser_syntax::compact::lower(&src).unwrap();
        elaborate_source("k", &beam)
    };
    let ok = check("out_state.n=3");
    assert!(!ok.has_errors(), "{:?}", ok.diagnostics);
    for bad in ["local.n=9", "s.n=9", "s.n+=1", "out_state.n=true"] {
        assert!(check(bad).has_errors(), "accepted {bad}");
    }
}

#[test]
fn only_well_typed_writes_go_to_native_storage() {
    let src = "fn touch(edit arena: Arena[u32], x: u64, edit dst: Slice[f32]) -> bool:\n  ";
    for stmt in [
        "return arena.fill(3, x)",
        "return arena.push(x)",
        "arena[0]=x\n  return true",
        "dst[0]=x\n  return true",
        "arena[x]=3\n  return true",
    ] {
        let input = laser_syntax::compact::lower(&format!("{src}{stmt}\n")).unwrap();
        let m = elaborate_source("types", &input);
        assert!(
            m.diagnostics.iter().any(|d| d.code == "LSR0105"),
            "accepted {stmt}"
        );
    }
    for stmt in ["return arena.push(1)", "arena[0]=1\n  return true"] {
        let source = format!("{}{stmt}\n", src.replace("edit arena:", "arena:"));
        let input = laser_syntax::compact::lower(&source).unwrap();
        let m = elaborate_source("immutable", &input);
        assert!(
            m.diagnostics.iter().any(|d| d.code == "LSR1003"),
            "accepted {stmt}"
        );
    }
}

#[test]
fn same_name_arguments_resolve_in_scope_and_update_the_caller() {
    let src = "fn add(edit total: u32, left, right: u32) -> u32:
  facets no_gc
  total=total+left+right
  return total
fn run() -> bool:
  facets no_gc
  var total: u32=1
  let left: u32=2
  let right: u32=3
  let v=add(edit total:, left:, right:)
  return total==6 and v==6
";
    let compile = |s: &str| elaborate_source("k", &laser_syntax::compact::lower(s).unwrap());
    let m = compile(src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(matches!(
        PilotState::new(&m, 10_000).eval_fn("run", &mut []),
        ExecOutcome::Return(Val::Bool(true))
    ));
    let swapped = compile(&src.replace("left:, right:", "right:, left:"));
    assert!(swapped.diagnostics.iter().any(|d| d.code == "LSR0109"));
    assert!(compile(&src.replace("let left:", "let another:")).has_errors());
}

// @ref LLP 0034.007#short-circuit-guards — an invalid index must stay
// unreachable. An attached else handles failure of either comparison.
#[test]
fn short_circuit_keeps_else_calls_and_loop_exits_in_order() {
    let m = module("  if a<s.len and s[a]!=0:
    s[0]=11
  // This still belongs to the complete condition.

  else: s[0]=22
  if a>=s.len or s[a]==22: return s[0]
  return s[a]");
    for a in [0, 1, 7, 8, 99] {
        let (n, s) = run(&m, a, 0, 0);
        assert_eq!(s[0], Val::Int(if a == 0 || a >= 8 { 22 } else { 11 }));
        assert_eq!(n, if a == 0 || a >= 8 { 22 } else { a as i128 });
    }
    let m = module("  var n=0
  for i in 0..<a:
    if i>=s.len or s[i]==b: continue
    if i>=s.len or s[i]==c: break
    n+=s[i]
  return n");
    assert_eq!(run(&m, 12, 2, 5).0, 8);
    assert_eq!(run(&m, 12, 1, 9).0, 27);
    let m = module("  if a==1 or b<s.len and s[b]==c: return 7
  if (a==2 or b<s.len) and a!=2 and s[b]!=0: return 8
  return 9");
    assert_eq!(run(&m, 1, 99, 5).0, 7);
    assert_eq!(run(&m, 2, 98, 5).0, 9);
    assert_eq!(run(&m, 3, 4, 4).0, 7);
    assert_eq!(run(&m, 3, 4, 5).0, 8);
}

#[test]
fn a_guarded_read_still_needs_boolean_operands() {
    for cond in [
        "i and s[i]!=0",
        "i<s.len and s[i]",
        "i or s[i]!=0",
        "not i or s[i]!=0",
        "i==0 or s[i]",
    ] {
        let k = format!("fn read(s: Slice[u32], i: u32) -> u32:\n  if {cond}: return 1\n  return 0\n");
        let beam = laser_syntax::compact::lower(&k).unwrap();
        assert!(elaborate_source("k", &beam).has_errors(), "{cond}");
    }
}

// @ref LLP 0046.047.000#revision — a failed first read must
// precede even the calculation of an overflowing second position.
#[test]
fn adjacent_traps_and_fresh_edits() {
    let m = module("  let [x,y]=s[a..+2]\n  s[a]=x+y\n  return y");
    assert_eq!(run(&m, 6, 0, 0).0, 7);
    for i in [7, u32::MAX] {
        let mut args = [
            Val::Slice((0..8).map(Val::Int).collect()),
            Val::Int(i.into()),
            Val::Int(0),
            Val::Int(0),
        ];
        let result = PilotState::new(&m, 1000).eval_fn("run", &mut args);
        assert!(
            matches!(
                result,
                ExecOutcome::Trap(laser_pilot::PilotTrap::Bounds { .. })
            ),
            "{result:?}"
        );
    }
}

// @ref LLP 0046.047.001#final-trial-contract — capture once, advance
// before continue, and keep the suffix or prefix unobserved.
#[test]
fn block_offsets_are_anchored_and_make_progress() {
    for (header, expected, skip, after) in [("blocks", 15, 0, 5), ("blocks_from_end", 73, 6, 3)] {
        let code = format!(
            "  var n=a\n  var total:u32=0\n  for i in {header}(n,4):\n    n=0\n    if i==b: continue\n    total=total*10+i+1\n  return total"
        );
        let m = module(&code);
        for n in 0..4 {
            assert_eq!(run(&m, n, 99, 0).0, 0);
        }
        assert_eq!(run(&m, 10, 99, 0).0, expected);
        assert_eq!(run(&m, 10, skip, 0).0, after);
    }
    let m = module("  for i in blocks_from_end(a,3):\n    return i\n  return 0");
    assert_eq!(run(&m, u32::MAX as usize, 0, 0).0, u32::MAX as i128 - 3);
    let m = module(
        "  var sum:u32=0\n  for i in blocks(s.len,4):\n    for j in blocks_from_end(a,2):\n      sum+=i+j\n  return sum",
    );
    assert_eq!(run(&m, 4, 0, 0).0, 12);
    let m = module(
        "  var total:u32=0\n  for i in blocks(a,1):\n    total+=1\n    if i==1: break\n  for j in blocks(a,4294967295):\n    total+=10\n  return total",
    );
    assert_eq!(run(&m, u32::MAX as usize, 0, 0).0, 12);
    assert_eq!(run(&m, 1, 0, 0).0, 1);
    for body in [
        "  var n:u64=8\n  for i in blocks(n,2):\n    return i",
        "  for i in blocks(a,2):\n    i=3",
    ] {
        let src = format!("fn run(a:u32)->u32:\n  facets fuel, no_gc\n{body}\n  return 0\n");
        let beam = laser_syntax::compact::lower(&src).unwrap();
        assert!(elaborate_source("k", &beam).has_errors(), "{body}");
    }
}

// @ref LLP 0046.047.003#revision — an ordinary record distinguishes
// parameter types. It cannot prove the value of a freely chosen field.
#[test]
fn nominal_units_protect_calls_only() {
    let src = include_str!("../../../examples/direct/positions.lsrk");
    let wrong = src.replace(
        "at:row(at:Word(offset:a),words:graph.len)",
        "at:Word(offset:a)",
    );
    let m = laser_ir::elaborate_k(
        "positions",
        &laser_syntax::compact::lower(&wrong).unwrap(),
        &[],
        None,
    )
    .0;
    assert!(
        m.has_errors()
            && m.diagnostics
                .iter()
                .any(|d| d.message.contains("Row") && d.message.contains("Word")),
        "{:?}",
        m.diagnostics
    );
    // Make rejection distinguishable for this one valid all-ones
    // result. Keep both validation calls and the private helpers intact.
    let bad = src.replace("return ALL", "return 0")
        + "\nfn forged(v:Slice[u64])->u64:\n  facets no_gc, fuel\n  return fetch(values:v,at:Row(ordinal:1))\n"
        + "\nfn convert(v:Slice[u64],n:u32)->u64:\n  facets no_gc, fuel\n  return fetch(values:v,at:row(at:Word(offset:n),words:4))\n";
    let m = laser_ir::elaborate_k(
        "positions",
        &laser_syntax::compact::lower(&bad).unwrap(),
        &[],
        None,
    )
    .0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    for offset in [1, 4, u32::MAX] {
        let result = PilotState::new(&m, 1000).eval_fn(
            "convert",
            &mut [Val::Slice(vec![Val::Int(42)]), Val::Int(offset.into())],
        );
        assert!(
            matches!(
                result,
                ExecOutcome::Trap(laser_pilot::PilotTrap::ContractViolation {
                    kind: "requires",
                    ..
                })
            ),
            "{result:?}"
        );
    }
    for name in ["raw_digest", "typed_digest", "gathered"] {
        let result = PilotState::new(&m, 1000).eval_fn(
            name,
            &mut [
                Val::Slice(
                    [u32::MAX, 0, 0, 0]
                        .into_iter()
                        .map(|v| Val::Int(v.into()))
                        .collect(),
                ),
                Val::Slice(vec![Val::Int(u64::MAX.into())]),
            ],
        );
        assert_eq!(result, ExecOutcome::Return(Val::Int(u64::MAX.into())));
    }
    let result = PilotState::new(&m, 1000).eval_fn("forged", &mut [Val::Slice(vec![Val::Int(42)])]);
    assert!(
        matches!(
            result,
            ExecOutcome::Trap(laser_pilot::PilotTrap::Bounds { .. })
        ),
        "{result:?}"
    );
}

#[test]
fn block_fuel_matches_explicit_guard_and_advance() {
    for (header, initial, left, step) in [
        (
            "blocks",
            "0",
            "end-cursor",
            "let i=cursor\n    cursor=cursor+4",
        ),
        (
            "blocks_from_end",
            "end",
            "cursor",
            "cursor=cursor-4\n    let i=cursor",
        ),
    ] {
        let body = "\n    if i==b: continue\n    if i==c: break\n    total+=1\n  return total";
        let brief = module(&format!(
            "  var total:u32=0\n  for i in {header}(a,4):{body}"
        ));
        let hand = module(&format!(
            "  var total:u32=0\n  let end:u32=a\n  var cursor:u32={initial}\n  while {left}>=4:\n    invariant cursor<=end\n    {step}{body}"
        ));
        for (a, b, c) in [(0, 0, 0), (16, 0, 12), (16, 12, 0), (10, 99, 99)] {
            for fuel in 0..12 {
                let eval = |m| {
                    PilotState::new(m, fuel).eval_fn(
                        "run",
                        &mut [Val::Slice(vec![]), Val::Int(a), Val::Int(b), Val::Int(c)],
                    )
                };
                assert_eq!(eval(&brief), eval(&hand), "{header} fuel {fuel}");
            }
        }
    }
}
