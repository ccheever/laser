import SClean.StoreInterpretation

/-!
[inferred] Interpret a pure instruction or aligned direct private copy. The
same rule supports a retained instruction and the source side of a deletion.
-- @ref LLP 0002.003#34-producers — lift ordinary symbolic execution to the actual ISA.
-/
namespace SClean.OrdinaryInterpretation
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

/-- All physical scalars and each private source operand queried by this
instruction must be in the block's materialized domain. -/
def Closed (tracked : Nat → Prop) (instruction : Instr) : Prop :=
  (∀ q, q < 31 ∨ q = 32 ∨ q = 33 → tracked q) ∧
  (∀ load rt offset, instruction = .memory load .x rt 6 (.offset offset) → tracked (100000+offset.toNat))

theorem copy (tracked : Nat → Prop) (instruction : Instr) (values next : Nat → Term)
    (environment : Environment) (frame : Addr) (state : Arm64.State)
    (closed : Closed tracked instruction) (frameBase : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (holds : Represents tracked values environment frame state)
    (checked : Symbolic.ordinary instruction values = some next) :
    Represents tracked next environment frame (Arm64.exec instruction state) := by
  run_tac Lean.logInfo "ordinary: start"
  unfold Symbolic.ordinary at checked
  split at checked
  · rename_i load rt offset
    split at checked
    · rename_i validCopy
      run_tac Lean.logInfo "ordinary: direct copy"
      let destination : Fin 31 := ⟨rt.toNat,validCopy.2.2⟩
      let slot : Fin 3238 := ⟨offset.toNat/8,by have := validCopy.2.1; omega⟩
      run_tac Lean.logInfo "ordinary: copy bounds"
      have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; have := validCopy.1; omega
      run_tac Lean.logInfo "ordinary: numeric ready"
      have offsetEq : BitVec.ofNat 64 (8*slot.val) = offset := by
        rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      run_tac Lean.logInfo "ordinary: offset ready"
      have registerEq : Recipe.reg destination = rt := by
        apply BitVec.eq_of_toNat_eq
        rw [Recipe.reg_toNat]
      run_tac Lean.logInfo "ordinary: before case load"
      cases load with
      | false =>
        cases checked
        run_tac Lean.logInfo "ordinary: copy setup"
        have result := CopyInterpretation.represents tracked tracked values environment frame state
          (.store destination slot) frameBase nowrap holds
          (fun _ member _ => member)
          (fun _ => closed.1 destination.val (Or.inl destination.isLt))
          (by change valid destination.val = true; simp [valid,SPromote.WordView.valid,destination.isLt])
        run_tac Lean.logInfo "ordinary: final transport"
        change Represents tracked
          (Symbolic.update values (100000+8*slot.val) (values rt.toNat)) environment frame
          (Arm64.exec (.memory false .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state) at result
        rw [registerEq,offsetEq] at result
        rw [numeric] at result
        exact result
      | true =>
        cases checked
        have needed : tracked (SPromote.ScalarMachine.slotName slot) := by
          change tracked (100000+8*slot.val)
          rw [numeric]
          exact closed.2 true rt offset rfl
        run_tac Lean.logInfo "ordinary: copy setup"
        have result := CopyInterpretation.represents tracked tracked values environment frame state
          (.load destination slot) frameBase nowrap holds
          (fun _ member _ => member) (fun _ => needed)
          (by change valid (100000+8*slot.val) = true; simp [valid,SPromote.WordView.valid,slot.isLt])
        run_tac Lean.logInfo "ordinary: final transport"
        change Represents tracked
          (Symbolic.update values rt.toNat (values (100000+8*slot.val))) environment frame
          (Arm64.exec (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state) at result
        rw [registerEq,offsetEq] at result
        rw [numeric] at result
        exact result
    · contradiction
  · exact Interpretation.pure tracked closed.1 instruction values next environment frame state holds checked

#print axioms copy
end SClean.OrdinaryInterpretation
