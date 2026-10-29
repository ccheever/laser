import SClean.Split.Safety.TwinPath

/-!
[inferred] Closed ordinary-access provenance for every actual Run prefix.
The only exception is the separately bounded canonical source-pool load.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the named-region premise used by cleanup safety transport.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

theorem run_caller_path (run : Run) : CallerPath run run.instructions (ReferenceEntry.state run.a run.base run.target) := by
  obtain ⟨instructions,located,safe,scope,returned⟩ := shadow_path run
  have root : sourceIndex (ReferenceEntry.state run.a run.base run.target) = 0 := by
    apply sourceIndex_of_pc _ 0 (by decide)
    change BitVec.ofNat 64 run.base = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*0)
    simp
  apply twin_caller_path run run.instructions _ (shadow run) rfl
  · rw [root]
    exact twin_initial run
  · rw [root,shadow_pc]
    simp
  · exact source_origins_initial run
  · rw [root]
    exact guard_history_initial _
  · exact run.located
  · exact run.safe
  · exact run.scope
  · exact located
  · exact safe
  · exact scope
  · exact returned

theorem source_caller_range (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail)
    (notPool : sourceIndex (sourceAt run head) ≠ 4996) :
    ∀ event ∈ Lower.accesses instruction (sourceAt run head).machine, FixedRange run.a event := by
  have path := run_caller_path run
  rw [split,caller_append] at path
  exact path.2.1 notPool

end SClean.Split.Safety
