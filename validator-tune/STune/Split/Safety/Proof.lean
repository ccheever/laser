import STune.Split.Safety.Dispatcher

/-! [inferred] The safety of the exact fixed tuned projection follows from
actual clean execution and locally proved typed recipe semantics.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the independently assigned universal safety row.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem proof : STune.Split.SafetyRow := by
  intro run
  obtain ⟨old,sameInput,sameState,sameInstructions⟩ := source_antecedent run
  have result := trace run old sameInput (row_sound run old sameInput) old.instructions
    (SClean.Split.Control.reference old) old.target run.target (SClean.Split.Control.initial_heap old)
    (Or.inl (initial_joint run old sameInput sameState)) old.located (SClean.Split.Safety.proof old)
  change Word.Safe (project old.cleaned old.target) run.target at result
  rw [sameInstructions,sameState] at result
  exact result

#print axioms proof
end STune.Split.Safety
