import SDscan.Split.Line.Join
import SShape.Split.Control.HeapSteps

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the scalar segment's real bytes, ghosts and reserved state at the join.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem instruction_frame_reserved (instruction : Instr) (frame : instructionFrame instruction) :
    ReservedInstruction instruction := by
  intro state
  have framed := frame state
  exact ⟨framed.2.1,framed.2.2.1 6 (by decide),framed.2.2.1 18 (by decide),
    framed.2.2.1 29 (by decide),fun r lo hi => framed.2.2.2 r (by simp; omega)⟩

theorem source_no_store_pin : sourceCode.toList.all SShape.Split.Control.nonStoring = true := by decide +kernel

theorem scalar_effects (steps : Nat) (atEnd : Bool) (state : FragmentV1Machine.State) :
    (Word.execute (scalarLoopCode steps atEnd) state).machine.mem = state.machine.mem ∧
    (Word.execute (scalarLoopCode steps atEnd) state).initialized = state.initialized ∧
    (∀ instruction ∈ scalarLoopCode steps atEnd, ReservedInstruction instruction) := by
  have nonStoring : ∀ instruction ∈ scalarLoopCode steps atEnd,
      SShape.Split.Control.nonStoring instruction = true := by
    intro instruction member
    exact List.all_eq_true.mp source_no_store_pin instruction (scalar_loop_member steps atEnd instruction member)
  have frames := SShape.Split.Control.nonStoring_frame (scalarLoopCode steps atEnd) state nonStoring
  exact ⟨funext (fun address => (frames address).1),funext (fun address => (frames address).2),
    fun instruction member => instruction_frame_reserved instruction
      (source_frames instruction (scalar_loop_member steps atEnd instruction member))⟩

#print axioms scalar_effects
end SDscan.Split.Line
