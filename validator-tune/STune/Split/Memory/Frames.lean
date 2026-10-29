import STune.Split.Memory.Machine

/-!
[inferred] Non-writing instruction pairs frame retained bytes and saved-link
words even when an erased target instruction stutters.
-- @ref LLP 0002.003#34-producers — compose actual byte and ghost frame laws with the optional target step.
-/
namespace STune.Split.Memory.Frames
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem optional (next : Option Instr) (state : FragmentV1Machine.State)
    (empty : ∀ word ∈ next.toList, Arm64.Conformance.stores word state.machine = []) :
    ∀ address, (nextState next state).machine.mem address = state.machine.mem address ∧
      (nextState next state).initialized address = state.initialized address := by
  cases next with
  | none => exact fun _ => ⟨rfl,rfl⟩
  | some word => exact SPromote.MemoryFrame.no_stores (fun _ => True) word state (empty word (by simp))
      |> fun frame address => frame address trivial

theorem bytes (run : Run) (source target : FragmentV1Machine.State) (instruction : Instr) (next : Option Instr)
    (related : Bytes.Related run.a source target)
    (sourceEmpty : Arm64.Conformance.stores instruction source.machine = [])
    (targetEmpty : ∀ word ∈ next.toList, Arm64.Conformance.stores word target.machine = []) :
    Bytes.Related run.a (Word.exec instruction source) (nextState next target) :=
  SPromote.MemoryFrame.pair_frame _ source target _ _ related
    (SPromote.MemoryFrame.no_stores _ instruction source sourceEmpty)
    (fun address _ => optional next target targetEmpty address)

theorem links (run : Run) (source target : FragmentV1Machine.State) (instruction : Instr) (next : Option Instr)
    (related : Links.Related run source target)
    (sourceEmpty : Arm64.Conformance.stores instruction source.machine = [])
    (targetEmpty : ∀ word ∈ next.toList, Arm64.Conformance.stores word target.machine = [])
    (leftLink : (Arm64.exec instruction source.machine).x 30 = source.machine.x 30)
    (rightLink : (nextState next target).machine.x 30 = target.machine.x 30) :
    Links.Related run (Word.exec instruction source) (nextState next target) := by
  apply Links.frame run source target _ _ related leftLink rightLink
  · intro offset member byte bound
    exact SPromote.MemoryFrame.no_stores (fun _ => True) instruction source sourceEmpty _ trivial
  · intro offset member byte bound
    exact (optional next target targetEmpty _).1

end STune.Split.Memory.Frames
