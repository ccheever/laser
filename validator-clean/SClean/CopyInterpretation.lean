import SClean.Interpretation
import SPromote.CopyRegisters

/-!
[inferred] Direct private loads, stores, and register moves implement the same
symbolic copy. Demand controls which reads need an interpretation.
-- @ref LLP 0002.003#34-producers — reuse proved scalar copy semantics for forwarding and dead values.
-/
namespace SClean.CopyInterpretation
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem copy_view (frame : Addr) (state : Arm64.State) (operation : SPromote.CopyMachine.Copy 3238)
    (frameBase : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64) (q : Nat) :
    view frame (Arm64.exec operation.instruction state) q =
      (if q = operation.pair.1 then view frame state operation.pair.2 else view frame state q) := by
  have destination : operation.pair.1 ≠ 33 := by
    cases operation with
    | store input slot => change 100000+8*slot.val ≠ 33; omega
    | load destination slot | move destination input => change destination.val ≠ 33; have := destination.isLt; omega
  by_cases stack : q = 33
  · subst q
    simp only [view,↓reduceIte,Ne.symm destination,↓reduceIte]
    exact (SPromote.CopyRegisters.state_frame state operation).1
  · simp only [view,stack,↓reduceIte]
    rw [SPromote.CopyMachine.view_copy frame 3238 state operation frameBase nowrap]
    unfold SPromote.Placement.copy SPromote.Placement.write
    split
    · rename_i hit
      have input : operation.pair.2 ≠ 33 := by
        cases operation with
        | store input slot | move destination input => change input.val ≠ 33; have := input.isLt; omega
        | load destination slot => change 100000+8*slot.val ≠ 33; omega
      simp only [view,input,↓reduceIte]
    · rfl

theorem represents (before after : Nat → Prop) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (operation : SPromote.CopyMachine.Copy 3238)
    (frameBase : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (holds : Represents before values environment frame state)
    (carried : ∀ q, after q → q ≠ operation.pair.1 → before q)
    (needed : after operation.pair.1 → before operation.pair.2)
    (sourceValid : valid operation.pair.2 = true) :
    Represents after (Symbolic.update values operation.pair.1 (values operation.pair.2)) environment frame
      (Arm64.exec operation.instruction state) := by
  intro q member allowed
  rw [copy_view frame state operation frameBase nowrap]
  unfold Symbolic.update
  by_cases hit : q = operation.pair.1
  · subst q
    simp only [↓reduceIte]
    exact holds operation.pair.2 (needed member) sourceValid
  · simp only [hit,↓reduceIte]
    exact holds q (carried q member hit) allowed

#print axioms copy_view
#print axioms represents
end SClean.CopyInterpretation
