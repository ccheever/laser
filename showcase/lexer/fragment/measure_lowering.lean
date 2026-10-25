import Program

-- @ref LLP 0002.003#4-sequence-gates-and-cost — S3 design measurements, not a proof.
open Validator.Showcase.FragmentV1
set_option maxRecDepth 65536
set_option maxHeartbeats 0

abbrev Names := List String
def union (a b : Names) : Names := (a ++ b).eraseDups
def minus (a b : Names) : Names := a.filter (!b.contains ·)
def intersect (a b : Names) : Names := a.filter b.contains

partial def uses : Expr → Names
  | .local n => [n]
  | .lit _ | .len _ => []
  | .unary _ _ e | .boolNot e | .cast _ _ e | .inRange _ e _ _ => uses e
  | .binary _ _ a b | .andThen a b | .orElse a b | .safe _ _ a b _ _ => union (uses a) (uses b)
  | .lane _ es => es.foldl (fun acc e => union acc (uses e)) []

def argUses : CallArg → Names
  | .value e => uses e | .inout ns => ns | .buffer _ => []

-- Backward may-liveness after guard/annotation erasure; inout cells stay live.
-- Break and continue use their nearest lexical target's live-in set.
partial def live (s : Stmt) (out br co : Names) : Names × Names :=
  match s with
  | .skip | .guard .. | .fact .. | .invariant .. | .checkAccess .. => (out, [])
  | .assign d e => (union (minus out [d]) (uses e), [])
  | .load d _ i _ _ | .loadLane d _ i _ => (union (minus out [d]) (uses i), [])
  | .store _ i _ e _ | .storeLane _ i e _ => (union out (union (uses i) (uses e)), [])
  | .ret es => (es.foldl (fun acc e => union acc (uses e)) [], [])
  | .breakLoop => (br, [])
  | .continueLoop => (co, [])
  | .call ds _ args _ =>
    let ins := args.foldl (fun acc a => union acc (argUses a)) []
    let io := args.foldl (fun acc a => match a with | .inout ns => union acc ns | _ => acc) []
    let before := union (minus out ds) ins
    (before, union (intersect out before) io)
  | .seq a b =>
    let (bi, bc) := live b out br co
    let (ai, ac) := live a bi br co
    (ai, union ac bc)
  | .ite prep cond yes no =>
    let (yi, yc) := live yes out br co
    let (ni, nc) := live no out br co
    let (pi, pc) := live prep (union (uses cond) (union yi ni)) br co
    (pi, union pc (union yc nc))
  | .while prep cond _ body => Id.run do
    let mut head : Names := []
    let mut stable := false
    for _ in [:10000] do
      let (bi, _) := live body head out head
      let (hi, _) := live prep (union (uses cond) (union out bi)) br co
      if (minus hi head).isEmpty then
        stable := true
        break
      head := union head hi
    if !stable then panic! "liveness fixed point did not converge"
    let (_, bc) := live body head out head
    let (_, pc) := live prep (union (uses cond) (union out (live body head out head).1)) br co
    return (head, union bc pc)

structure Stats where
  calls : Names := []
  loops : Nat := 0
  depth : Nat := 0
  guards : Names := []
  checks : Nat := 0
  clauses : Nat := 0
  ranks : Nat := 0
  ops : Names := []
  deriving Repr

def Stats.add (a b : Stats) : Stats :=
  ⟨a.calls ++ b.calls, a.loops+b.loops, max a.depth b.depth, a.guards ++ b.guards,
   a.checks+b.checks, a.clauses+b.clauses, a.ranks+b.ranks, union a.ops b.ops⟩

partial def exprOps : Expr → Names
  | .unary op _ a => union ["unary:" ++ reprStr op] (exprOps a)
  | .binary op sign a b => union ["binary:" ++ reprStr op ++ ":" ++ reprStr sign] (union (exprOps a) (exprOps b))
  | .andThen a b | .orElse a b => union (exprOps a) (exprOps b)
  | .boolNot a | .cast _ _ a | .inRange _ a _ _ => exprOps a
  | .safe _ _ _ _ _ _ => ["runtime:safe"]
  | .lane op _ => ["lane:" ++ reprStr op]
  | _ => []

partial def conversionTests : Expr → Nat
  | .inRange _ e _ _ => 1 + conversionTests e
  | .unary _ _ e | .boolNot e | .cast _ _ e => conversionTests e
  | .binary _ _ a b | .andThen a b | .orElse a b | .safe _ _ a b _ _ => conversionTests a + conversionTests b
  | .lane _ es => (es.map conversionTests).foldl (· + ·) 0
  | _ => 0

partial def exprDepth : Expr → Nat
  | .unary _ _ e | .boolNot e | .cast _ _ e | .inRange _ e _ _ => 1 + exprDepth e
  | .binary _ _ a b | .andThen a b | .orElse a b | .safe _ _ a b _ _ => 1 + max (exprDepth a) (exprDepth b)
  | .lane _ es => 1 + (es.map exprDepth).foldl max 0
  | _ => 1

def executableDepth : Stmt → Nat
  | .seq a b => max (executableDepth a) (executableDepth b)
  | .ite p e a b => max (max (executableDepth p) (exprDepth e)) (max (executableDepth a) (executableDepth b))
  | .while p e _ b => max (max (executableDepth p) (exprDepth e)) (executableDepth b)
  | .assign _ e | .load _ _ e _ _ | .loadLane _ _ e _ => exprDepth e
  | .store _ i _ e _ | .storeLane _ i e _ => max (exprDepth i) (exprDepth e)
  | .ret es => (es.map exprDepth).foldl max 0
  | .call _ _ args _ => (args.map fun a => match a with | .value e => exprDepth e | _ => 0).foldl max 0
  | _ => 0

def conversions : Stmt → Nat
  | .seq a b => conversions a + conversions b
  | .ite p e a b => conversions p + conversionTests e + conversions a + conversions b
  | .while p e _ b => conversions p + conversionTests e + conversions b
  | .assign _ e => conversionTests e
  | .ret es => (es.map conversionTests).foldl (· + ·) 0
  | _ => 0

def stats : Stmt → Stats
  | .seq a b => (stats a).add (stats b)
  | .ite p e a b => ((stats p).add ((stats a).add (stats b))).add { ops := exprOps e }
  | .while p e ann b =>
    let sub := (stats p).add (stats b)
    { sub with
      loops := sub.loops + 1
      depth := sub.depth + 1
      clauses := sub.clauses + ann.invariants.length + ann.rankChecks.length + ann.iterationInvariants.length
      ranks := sub.ranks + 1 + ann.extraRanks.length
      ops := union sub.ops (exprOps e) }
  | .guard _ _ code => { guards := [code] }
  | .invariant _ => { clauses := 1 }
  | .checkAccess .. => { checks := 1 }
  | .load _ _ e _ _ | .loadLane _ _ e _ => { checks := 1, ops := exprOps e }
  | .store _ i _ e _ | .storeLane _ i e _ => { checks := 1, ops := union (exprOps i) (exprOps e) }
  | .call _ f as_ _ => { calls := [f], ops := as_.foldl (fun acc a => match a with
      | .value e => union acc (exprOps e) | _ => acc) [] }
  | .assign _ e => { ops := exprOps e }
  | .ret es => { ops := es.foldl (fun acc e => union acc (exprOps e)) [] }
  | _ => {}

def widths (fn : Function) : List Nat :=
  ([.bool, .int .w8 .unsigned, .int .w16 .unsigned, .int .w32 .unsigned,
   .int .w64 .unsigned, .lane128] : List Ty).map fun t =>
    (fn.locals.filter fun l => match t, l.ty with
      | .bool, .bool | .lane128, .lane128 => true
      | .int w _ _, .int w' _ _ => w == w'
      | _, _ => false).length

def row (fn : Function) : String := Id.run do
  let st := stats fn.body
  let crossing := (live fn.body [] [] []).2
  let counts := ["E_INDEX_OUT_OF_RANGE", "E_OVERFLOW", "E_CONVERSION_OUT_OF_RANGE", "E_UNWRAP_NONE", "E_ASSERT_FAILED"].map
    (fun code => (st.guards.filter (· == code)).length)
  let signed := (fn.locals.filter fun l => match l.ty with | .int _ .signed _ => true | _ => false).length
  let buffers := (fn.params.filter fun p => match p with | .buffer _ => true | _ => false).length
  return s!"{fn.name}\t{fn.locals.length}\t{widths fn}\t{st.calls}\t{st.loops}/{st.depth}\t{counts}\t{st.checks}\t{st.clauses}/{st.ranks}\t{crossing.length}\t{crossing}\t{st.ops}\t{signed}\t{conversions fn.body}\t{buffers}\t{fn.results.length}\t{executableDepth fn.body}"

def main : IO Unit := do
  for fn in LaserFragment.program.functions do IO.println (row fn)
