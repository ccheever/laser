import SDscan.Split.Line.Prior.ReturnData

/-! [inferred] Recompute private-home demand with the refined LR edges.
Small quoted chunks keep every subsequent kernel check bounded in memory.
-- @ref LLP 0002.003#34-producers — check the proposed memory relation for the actual source's revised call graph.
-/
namespace SDscan.Split.Line.Prior.Private
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := privateData) "line_private_data%" : term
open Meta Elab Term in
@[term_elab privateData] unsafe def elabPrivateData : TermElab := fun _ _ => do
  let slots := Dead.data.slots
  let full := 2^slots.length-1
  let instructions := (Array.range 4423).map codeAt
  let next := (Array.range 4423).map fun i => (instructions[i]!).map (Returns.outgoing i) |>.getD []
  let mut rows : Array Nat := Array.replicate 4424 0
  let mut changed := true
  let mut rounds : Nat := 0
  while changed && rounds < 10000 do
    changed := false
    rounds := rounds+1
    for k in [:4423] do
      let i := 4422-k
      if let some instruction := instructions[i]! then
        let out := (next[i]!).foldl (fun mask j => mask ||| rows[j]!) 0
        let expected := Dead.uses slots instruction ||| (out &&& (full ^^^ Dead.definitions slots instruction))
        let proposed := rows[i]! ||| expected
        if rows[i]! != proposed then
          rows := rows.set! i proposed
          changed := true
  logInfo m!"Refined private demand {rounds} rounds; joins {[1889,3446,3677,3719].map (fun i => (i,rows[i]!))}"
  return toExpr ((Array.range 70).map fun b => rows.extract (64*b) (min 4424 (64*(b+1))))

def data : Array (Array Nat) := line_private_data%
def row (i : Nat) : Nat := (data[i/64]?.getD #[])[i%64]?.getD 0
def check (i : Nat) : Bool := match codeAt i with
  | none => true
  | some instruction =>
      let out := (Returns.outgoing i instruction).foldl (fun mask j => mask ||| row j) 0
      let expected := Dead.uses Dead.data.slots instruction ||| (out &&& (Dead.full ^^^ Dead.definitions Dead.data.slots instruction))
      decide (expected &&& row i = expected)
def chunk (block : Nat) : Bool :=
  (List.range (min 64 (4423-64*block))).all fun offset => check (64*block+offset)

end SDscan.Split.Line.Prior.Private
