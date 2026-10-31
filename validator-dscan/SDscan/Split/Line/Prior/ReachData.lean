import SDscan.Split.Line.Prior.Prefix

/-! [inferred] A finite overapproximation stops propagation at a changed
word. Quoted 64-entry chunks bound repeated kernel lookup costs. Kernel constraints identify the only first preceding scan entries.
-- @ref LLP 0002.003#34-producers — certify first-obstacle reachability independently of the proposal computation.
-/
namespace SDscan.Split.Line.Prior
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def commonBit (i : Nat) : Bool := decide (Common i)

syntax (name := priorReachData) "prior_reach_data%" : term
open Meta Elab Term in
@[term_elab priorReachData] unsafe def elabPriorReachData : TermElab := fun _ _ => do
  let codeExpr := Lean.mkConst ``codeAt
  let code ← evalExpr (Nat → Option Instr) (← inferType codeExpr) codeExpr
  let commonExpr := Lean.mkConst ``commonBit
  let common ← evalExpr (Nat → Bool) (← inferType commonExpr) commonExpr
  let callsExpr := mkApp (Lean.mkConst ``DemandData.calls) (Lean.mkConst ``demandData)
  let calls ← evalExpr (List Nat) (← inferType callsExpr) callsExpr
  let mut marked := (Array.replicate 4423 false).set! 0 true
  let mut changed := true
  while changed do
    changed := false
    for i in [:4423] do
      if marked[i]! && common i then
        if let some instruction := code i then
          for j in successors calls i instruction do
            if j < 4423 && !marked[j]! then
              marked := marked.set! j true
              changed := true
  let first := (Array.range 4423).filter fun i => marked[i]! && !common i
  logInfo m!"First preceding scan entries: {first}"
  return toExpr ((Array.range 70).map fun block => marked.extract (64*block) (min 4423 (64*(block+1))))

def reachData : Array (Array Bool) := prior_reach_data%
def reached (i : Nat) : Bool := (reachData[i/64]?.getD #[])[i%64]?.getD false

def reachCheck (i : Nat) : Bool := if reached i then
  if commonBit i then match codeAt i with
    | none => false
    | some instruction => (successors demandData.calls i instruction).all fun j =>
      decide (j ≤ 4423) && (if j < 4423 then reached j else true)
  else match codeAt i with
    | none => true
    | some _ => decide (i ∈ [1832,3361,3669])
  else true
def reachChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all fun offset => reachCheck (64*chunk+offset)

theorem initial_reached : reached 0 = true := by decide +kernel
end SDscan.Split.Line.Prior
