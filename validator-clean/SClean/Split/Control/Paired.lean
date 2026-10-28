import SClean.Split.Control.Sequential

/-!
[inferred] Successful ordinary pairing exposes both real instruction forms.
-- @ref LLP 0002.003#34-producers — extract semantic side conditions from the actual successful symbolic row.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem paired_parts (instruction : Arm64.Instr) (target : Option Arm64.Instr) (values result : Symbolic.Pair)
    (checked : Symbolic.pairedOrdinary instruction target values = some result) :
    ∃ sourceValues targetValues, Symbolic.ordinary instruction values.source = some sourceValues ∧
      Symbolic.optional target values.target = some targetValues := by
  unfold Symbolic.pairedOrdinary at checked
  cases left : Symbolic.ordinary instruction values.source with
  | none => simp only [left,Bind.bind,Option.bind] at checked; contradiction
  | some leftValues =>
    cases right : Symbolic.optional target values.target with
    | none => simp only [left,right,Bind.bind,Option.bind] at checked; contradiction
    | some rightValues => exact ⟨leftValues,rightValues,rfl,rfl⟩

theorem optional_sequential (target : Option Arm64.Instr) (values next : Nat → Expressions.Term)
    (checked : Symbolic.optional target values = some next) :
    ∀ candidate ∈ target.toList, Recipe.sequential candidate = true := by
  cases target with
  | none => intro candidate member; cases member
  | some instruction =>
    intro candidate member
    cases List.mem_singleton.mp member
    exact ordinary_sequential instruction values next checked

theorem ordinary_not_call (instruction : Arm64.Instr) (values next : Nat → Expressions.Term)
    (checked : Symbolic.ordinary instruction values = some next) :
    ∀ offset, instruction ≠ .branch true offset := by
  intro offset same
  rw [same] at checked
  change none = some next at checked
  contradiction

#print axioms paired_parts
end SClean.Split.Control
