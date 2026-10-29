import SShape.Split.Vacuity

/-! [inferred] Quote a bounded concrete source trace, then recheck its actual
locations, safety, observation and ABI with the kernel. Quotation proposes
only data and avoids expanding the previous layer's nested projections.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — positive non-vacuity on an explicit empty-input run.
-/
namespace SShape.Split.ExampleRun
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def sourceStart : FragmentV1Machine.State := Reference.state Vacuity.input Vacuity.target

syntax (name := emptySourceTrace) "empty_source_trace%" : term
open Meta Elab Term in
@[term_elab emptySourceTrace] unsafe def elabEmptySourceTrace : TermElab := fun _ _ => do
  let mut state ← evalExpr FragmentV1Machine.State (mkConst ``FragmentV1Machine.State) (mkConst ``sourceStart)
  let mut instructions := #[]
  for _ in [:1024] do
    if state.machine.pc == state.entry.machine.x 30 then
      logInfo m!"Empty-input source proposal: {instructions.size} instructions"
      return toExpr instructions.toList
    let instruction ← match Arm64.decode (state.machine.mem.readLE state.machine.pc 4) with
      | some instruction => pure instruction
      | none => throwError "empty-input source proposal cannot decode"
    instructions := instructions.push instruction
    state := Word.exec instruction state
  throwError "empty-input source proposal exhausted its fixed bound"

def instructions : List Arm64.Instr := empty_source_trace%
def sourceFinal : FragmentV1Machine.State := Word.execute instructions sourceStart

deriving instance ToExpr for Token
deriving instance ToExpr for Refusal
deriving instance ToExpr for Visible
deriving instance ToExpr for Observation

syntax (name := emptyObservation) "empty_observation%" : term
open Meta Elab Term in
@[term_elab emptyObservation] unsafe def elabEmptyObservation : TermElab := fun _ _ => do
  let state ← evalExpr FragmentV1Machine.State (mkConst ``FragmentV1Machine.State) (mkConst ``sourceFinal)
  let a ← evalExpr EntryInput (mkConst ``EntryInput) (mkConst ``Vacuity.input)
  match STune.tunedImage.machine.observation a state with
  | some observation => return toExpr observation
  | none => throwError "empty-input source observation refused"

def observation : Observation := empty_observation%

private instance accessDecision (state : FragmentV1Machine.State) (event : Lower.Access) :
    Decidable (FragmentV1Machine.AccessAllowed state event) := by
  unfold FragmentV1Machine.AccessAllowed Region.NoWrap
  infer_instance

private instance safeDecision : (instructions : List Arm64.Instr) →
    (state : FragmentV1Machine.State) → Decidable (Word.Safe instructions state)
  | [], _ => isTrue trivial
  | instruction::rest, state => by
    letI := safeDecision rest (Word.exec instruction state)
    unfold Word.Safe
    infer_instance

private def locatedCheck (image : Image) : List Arm64.Instr → FragmentV1Machine.State → Bool
  | [], _ => true
  | instruction::rest, state =>
    let index := sourceIndex state
    decide (index < image.intentions.length) && decide (image.intentions[index]? = some instruction) &&
      decide (state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*index)) &&
      locatedCheck image rest (Word.exec instruction state)

private theorem located_of_check (image : Image) (instructions : List Arm64.Instr)
    (state : FragmentV1Machine.State) (checked : locatedCheck image instructions state = true) :
    Word.Located image instructions state := by
  induction instructions generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    simp only [locatedCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
    exact ⟨⟨sourceIndex state,checked.1.1.1,checked.1.1.2,checked.1.2⟩,ih _ checked.2⟩


theorem source_control : Word.Located STune.tunedImage instructions sourceStart ∧
    sourceFinal.machine.pc = sourceStart.entry.machine.x 30 :=
  ⟨located_of_check _ _ _ (by decide +kernel),by decide +kernel⟩
theorem source_safe : Word.Safe instructions sourceStart := by decide +kernel
theorem source_observed : STune.tunedImage.machine.observation Vacuity.input sourceFinal = some observation := by decide +kernel
theorem source_abi : ABIFrame sourceStart.entry.machine sourceFinal.machine := by decide +kernel

def run : Run := {
  a := Vacuity.input
  memory := Vacuity.target.machine.mem
  target := Vacuity.target
  observation := observation
  instructions := instructions
  contract := Vacuity.contract
  machine := Vacuity.machine
  entry := Vacuity.entry
  located := source_control.1
  safe := source_safe
  returned := source_control.2
  observed := source_observed
  abi := source_abi }

theorem control : Word.Located shapedImage run.shaped run.target ∧
    run.targetFinal.machine.pc = run.target.entry.machine.x 30 := by
  exact ⟨located_of_check _ _ _ (by decide +kernel),by decide +kernel⟩

theorem safety : Word.Safe run.shaped run.target := by decide +kernel

theorem memory : Endpoint.OutputMemory run.a run.sourceFinal run.targetFinal := by
  unfold Endpoint.OutputMemory
  decide +kernel

theorem values :
    (∀ r : Fin 31, r.val ∈ [0,1,2] → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
    (∀ r : Fin 31, 19 ≤ r.val → r.val < 29 → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
    run.targetFinal.machine.x 30 = run.target.entry.machine.x 30 := by decide +kernel

#print axioms run
#print axioms control
#print axioms safety
#print axioms memory
#print axioms values
end SShape.Split.ExampleRun
