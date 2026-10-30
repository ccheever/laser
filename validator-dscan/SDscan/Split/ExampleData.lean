import SDscan.Split.Vacuity
import SDscan.Fetch

/-! [observed] Quote one actual empty-input trace, then kernel-check complete
executions for all five images and exhibit all four row domains without rows.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — concrete source and target completion witnesses rule out vacuity.
-/
namespace SDscan.Split.ExampleData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Lean SDscan.Fetch
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

syntax (name := dscanEmptyTrace) "dscan_empty_trace%" : term
open Meta Elab Term in
@[term_elab dscanEmptyTrace] unsafe def elabDscanEmptyTrace : TermElab := fun _ _ => do
  let initial ← evalExpr FragmentV1Machine.State (mkConst ``FragmentV1Machine.State)
    (mkApp (mkConst ``Vacuity.target) (toExpr (0 : Fin 5)))
  let mut state := initial
  let mut instructions := #[]
  for _ in [:1024] do
    if state.machine.pc == initial.entry.machine.x 30 then
      logInfo m!"Empty-input trace proposal: {instructions.size} instructions"
      return toExpr instructions.toList
    let instruction ← match Arm64.decode (state.machine.mem.readLE state.machine.pc 4) with
      | some instruction => pure instruction
      | none => throwError "empty-input trace cannot decode"
    instructions := instructions.push instruction
    state := Word.exec instruction state
  throwError "empty-input trace exhausted 1024-step bound"

def instructions : List Arm64.Instr := dscan_empty_trace%
def final (stage : Fin 5) : FragmentV1Machine.State := Word.execute instructions (Vacuity.target stage)

deriving instance ToExpr for Token
deriving instance ToExpr for Refusal
deriving instance ToExpr for Visible
deriving instance ToExpr for Observation

syntax (name := dscanEmptyObservation) "dscan_empty_observation%" : term
open Meta Elab Term in
@[term_elab dscanEmptyObservation] unsafe def elabDscanEmptyObservation : TermElab := fun _ _ => do
  let state ← evalExpr FragmentV1Machine.State (mkConst ``FragmentV1Machine.State)
    (mkApp (mkConst ``final) (toExpr (0 : Fin 5)))
  let a ← evalExpr EntryInput (mkConst ``EntryInput) (mkConst ``Vacuity.input)
  match (imageAt 0).machine.observation a state with
  | some observation => return toExpr observation
  | none => throwError "empty-input observation refused"

def observation : Observation := dscan_empty_observation%

instance accessDecision (state : FragmentV1Machine.State) (event : Lower.Access) :
    Decidable (FragmentV1Machine.AccessAllowed state event) := by
  unfold FragmentV1Machine.AccessAllowed Region.NoWrap
  infer_instance

instance safeDecision : (code : List Arm64.Instr) →
    (state : FragmentV1Machine.State) → Decidable (Word.Safe code state)
  | [], _ => isTrue trivial
  | instruction::rest, state => by
    letI := safeDecision rest (Word.exec instruction state)
    unfold Word.Safe
    infer_instance

instance decodeDecision : (code : List Arm64.Instr) →
    (state : FragmentV1Machine.State) → Decidable (Word.Decodes code state)
  | [], _ => isTrue trivial
  | instruction::rest, state => by
    letI := decodeDecision rest (Word.exec instruction state)
    unfold Word.Decodes
    infer_instance

instance codeDecision (image : Artifact) : (code : List Arm64.Instr) →
    (state : FragmentV1Machine.State) → Decidable (Word.InCode image code state)
  | [], _ => isTrue trivial
  | instruction::rest, state => by
    letI := codeDecision image rest (Word.exec instruction state)
    unfold Word.InCode FragmentV1Machine.CodePC FragmentV1Machine.InsideImage
    infer_instance

theorem reserved : ∀ instruction ∈ instructions, ReservedInstruction instruction := by
  have checked : instructions.all SShape.shapeReserved = true := by decide +kernel
  intro instruction member
  exact SShape.shapeReserved_sound instruction (List.all_eq_true.mp checked instruction member)

theorem completeAt (image : Image) (initial : FragmentV1Machine.State)
    (contract : InputContract lexerS3 Vacuity.input initial.machine.mem)
    (entry : ArtifactEntryFor lexerS3 image.toArtifact Vacuity.input initial)
    (safe : Word.Safe instructions initial)
    (checked : decodeCheck image instructions initial = true)
    (inCode : Word.InCode image.toArtifact instructions initial)
    (returned : (Word.execute instructions initial).machine.pc = initial.entry.machine.x 30)
    (observed : image.machine.observation Vacuity.input (Word.execute instructions initial) = some observation)
    (abi : ABIFrame initial.entry.machine (Word.execute instructions initial).machine) :
    MachineCompletion image Vacuity.input initial observation := by
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 image Vacuity.input initial contract entry
  have decoded := decoded_of_check image instructions initial runtime safe checked
  have snapshot : initial.entry.input = Vacuity.input ∧ initial.entry.machine = initial.machine := by
    rw [entry.canonical]; exact ⟨rfl,rfl⟩
  apply Word.completion_of_path image Vacuity.input initial instructions observation
    decoded safe inCode reserved runtime.compatible snapshot.1 returned _ _ observed abi
  · rw [snapshot.2]; exact entry.returnAligned
  · rw [snapshot.1,snapshot.2]; exact entry.returnOutside

theorem complete (stage : Fin 5)
    (safe : Word.Safe instructions (Vacuity.target stage))
    (checked : decodeCheck (imageAt stage) instructions (Vacuity.target stage) = true)
    (inCode : Word.InCode (imageAt stage).toArtifact instructions (Vacuity.target stage))
    (returned : (final stage).machine.pc = (Vacuity.target stage).entry.machine.x 30)
    (observed : (imageAt stage).machine.observation Vacuity.input (final stage) = some observation)
    (abi : ABIFrame (Vacuity.target stage).entry.machine (final stage).machine) :
    MachineCompletion (imageAt stage) Vacuity.input (Vacuity.target stage) observation := by
  have entry := Vacuity.entry stage
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 (imageAt stage) Vacuity.input
    (Vacuity.target stage) (Vacuity.contract stage) entry
  have decoded := decoded_of_check (imageAt stage) instructions (Vacuity.target stage) runtime safe checked
  apply Word.completion_of_path (imageAt stage) Vacuity.input (Vacuity.target stage) instructions observation
    decoded safe inCode reserved runtime.compatible rfl returned
    entry.returnAligned _ observed abi
  exact entry.returnOutside

end SDscan.Split.ExampleData
