import SPromote.ActualTransfers

/-!
[inferred] Scalar transfer instructions preserve SP, vectors and flags. A
physical register is preserved when no sequential copy writes that register;
stores require no register-equality assumptions.
-- @ref LLP 0002.003#118-s4-the-route — preserve reserved state through inserted save/reload instructions.
-/
namespace SPromote.CopyRegisters
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

private theorem write_frame (state : Arm64.State) (register : Fin 31) (value : Addr) :
    (state.writeX (Recipe.reg register) value).sp = state.sp ∧
    (state.writeX (Recipe.reg register) value).v = state.v ∧
    (state.writeX (Recipe.reg register) value).flags = state.flags := by
  simp [Arm64.State.writeX,register.isLt]

theorem state_frame (state : Arm64.State) (operation : Copy words) :
    (Arm64.exec operation.instruction state).sp = state.sp ∧
    (Arm64.exec operation.instruction state).v = state.v ∧
    (Arm64.exec operation.instruction state).flags = state.flags := by
  cases operation with
  | store input slot =>
    rw [Copy.instruction,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
      Recipe.store_offset _ _ _ _ _ (by decide)]
    exact ⟨rfl,rfl,rfl⟩
  | load destination slot =>
    rw [Copy.instruction,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
      Recipe.load_offset _ _ _ _ _ (by decide)]
    exact write_frame state destination _
  | move destination input =>
    rw [Copy.instruction,Recipe.move_correct]
    exact write_frame state destination _

def Avoids (register : Fin 31) : Copy words → Prop
  | .store .. => True
  | .load destination _ | .move destination _ => destination ≠ register

instance (register : Fin 31) (operation : Copy words) : Decidable (Avoids register operation) := by
  cases operation <;> simp only [Avoids] <;> infer_instance

theorem register_frame (state : Arm64.State) (operation : Copy words) (register : Fin 31)
    (avoids : Avoids register operation) : (Arm64.exec operation.instruction state).x register = state.x register := by
  cases operation with
  | store input slot =>
    rw [Copy.instruction,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
      Recipe.store_offset _ _ _ _ _ (by decide)]
  | load destination slot =>
    rw [Copy.instruction,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
      Recipe.load_offset _ _ _ _ _ (by decide)]
    exact Recipe.write_reg_other state destination register _ (Ne.symm avoids)
  | move destination input =>
    rw [Copy.instruction,Recipe.move_correct]
    exact Recipe.write_reg_other state destination register _ (Ne.symm avoids)

theorem sequence_frame (state : Arm64.State) (operations : List (Copy words)) :
    (Lower.execList (operations.map Copy.instruction) state).sp = state.sp ∧
    (Lower.execList (operations.map Copy.instruction) state).v = state.v ∧
    (Lower.execList (operations.map Copy.instruction) state).flags = state.flags := by
  induction operations generalizing state with
  | nil => exact ⟨rfl,rfl,rfl⟩
  | cons head tail ih =>
    have first := state_frame state head
    have later := ih (Arm64.exec head.instruction state)
    exact ⟨later.1.trans first.1,later.2.1.trans first.2.1,later.2.2.trans first.2.2⟩

theorem sequence_register (state : Arm64.State) (operations : List (Copy words)) (register : Fin 31)
    (avoids : ∀ operation ∈ operations, Avoids register operation) :
    (Lower.execList (operations.map Copy.instruction) state).x register = state.x register := by
  induction operations generalizing state with
  | nil => rfl
  | cons head tail ih =>
    exact (ih (Arm64.exec head.instruction state) (fun operation member => avoids operation (by simp [member]))).trans
      (register_frame state head register (avoids head (by simp)))

theorem saves_avoid (index : Nat) (register : Fin 31) :
    ∀ operation ∈ Transfers.saves index, Avoids register operation := by
  intro operation member
  obtain ⟨location,_,rfl⟩ := List.mem_map.mp member
  trivial

#print axioms sequence_frame
#print axioms sequence_register
end SPromote.CopyRegisters
