import SShape.Split.Control.DataDefs

-- @ref LLP 0002.003#34-producers — quote a live-demand proposal for later kernel checking.
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
local instance : Inhabited Arm64.Instr := ⟨.branch false 0⟩

syntax (name := shapeControlLive) "shape_control_live%" : term
open Meta Elab Term in
@[term_elab shapeControlLive] unsafe def elabShapeControlLive : TermElab := fun _ _ => do
  let ty := mkApp (mkConst ``List [0]) (mkConst ``Arm64.Instr)
  let code ← evalExpr (List Arm64.Instr) ty (mkApp (mkConst ``Image.intentions) (mkConst ``STune.tunedImage))
  let code := code.toArray
  let calls := (List.range 4419).filter fun i => match code[i]! with | .branch true _ => true | _ => false
  let nextExpr := mkApp (Lean.mkConst ``SShape.Split.Control.realNext) (toExpr calls)
  let next ← evalExpr (Nat → List Nat) (← inferType nextExpr) nextExpr
  let effectExpr := Lean.mkConst ``SShape.Split.Control.actualEffects
  let effects ← evalExpr (Nat → List Nat × List Nat) (← inferType effectExpr) effectExpr
  let nextRows := (Array.range 4419).map next
  let effectRows := (Array.range 4419).map effects
  let mut live := Array.replicate 4419 ([] : List Nat)
  let mut changed := true
  let mut iterations := 0
  while changed && iterations < 10000 do
    changed := false
    iterations := iterations+1
    for k in [0:4419] do
      let i := 4418-k
      let after := (nextRows[i]!).flatMap fun n => live[n]!
      let row := effectRows[i]!
      let wanted := SPromote.Static.ordered ((row.1 ++ after.filter (fun q => q ∉ row.2)).filter dataKey)
      if wanted != live[i]! then
        live := live.set! i wanted
        changed := true
  logInfo m!"Control liveness proposal: {iterations} iterations; {calls.length} calls"
  let chunks := (Array.range 70).map fun b => live.extract (64*b) (64*(b+1))
  return toExpr (LiveData.mk calls chunks)

def liveData : LiveData := shape_control_live%
def live (index : Nat) : List Nat := (liveData.rows[index/64]?.getD #[])[index%64]?.getD []

#eval show IO Unit from do
  for i in [76,80,88,91,3362,3376,3390,3413,1844,1867,3934,3967] do
    IO.println s!"live {i}: {live i}"

end SShape.Split.Control
