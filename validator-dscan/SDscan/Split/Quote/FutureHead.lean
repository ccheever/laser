import SDscan.Split.Quote.Future
import SDscan.Split.Quote.ContextBoundary

/-! [inferred] The boundary's physical PC fixes the next actual predecessor
instruction. The source future cannot be empty at an in-image boundary.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — identify real source instructions before contextual replay.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem boundary_current_located (run : Run 2) (i : Nat) (s t : FragmentV1Machine.State)
    (future : Future run s) (boundary : ContextBoundary run i s t) :
    Word.Located sourceImage [Dead.code i] s := by
  apply source_at_located [i] s
  · refine ⟨?_,trivial⟩
    have input : s.entry.input = run.a := by rw [future.entry run s]; rfl
    rw [input]
    exact boundary.sourcePC
  · intro j member
    have eq : j = i := by simpa using member
    rw [eq]
    exact boundary.bound

theorem future_nonempty (run : Run 2) (i : Nat) (s t : FragmentV1Machine.State)
    (future : Future run s) (boundary : ContextBoundary run i s t) : future.code ≠ [] := by
  intro empty
  have returned := future.returned
  rw [empty] at returned
  change s.machine.pc = run.target.entry.machine.x 30 at returned
  have outside := source_point_outside run s (future.entry run s) i (by simpa [sourceImage] using boundary.bound)
  have input : s.entry.input = run.a := by rw [future.entry run s]; rfl
  rw [input] at outside
  exact outside (boundary.sourcePC.symm.trans returned)

theorem future_head (run : Run 2) (i : Nat) (s t : FragmentV1Machine.State)
    (future : Future run s) (boundary : ContextBoundary run i s t)
    (instruction : Arm64.Instr) (tail : List Arm64.Instr) (shape : future.code = instruction::tail) :
    instruction = Dead.code i := by
  have located := future.located
  rw [shape] at located
  have expected := boundary_current_located run i s t future boundary
  have small : 4*sourceImage.intentions.length < 2^64 := by simp [sourceImage]
  exact (SPromote.LinearUpgrade.instruction_unique sourceImage s (Dead.code i) instruction small expected.1 located.1).symm

#print axioms future_head
end SDscan.Split.Quote
