import SPromote.Abstract
import SPromote.SummarySound

/-!
[inferred] Semantic meaning of the constant and definedness certificates.
Call rows describe caller continuations; whole-call preservation must be
established separately before treating those rows as concrete single steps.
-- @ref LLP 0002.003#118-s4-the-route — impossible-edge and initialized-read certificates require semantic soundness.
-/
namespace SPromote.AbstractSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Static Abstract

def Holds (facts : Facts) (state : Arm64.State) : Prop :=
  ∀ register (bound : register < 31) value, lookup register facts.constants = some value →
    state.x ⟨register,bound⟩ = BitVec.ofNat 64 value

theorem lookup_member (register value : Nat) (values : List (Nat × Nat))
    (found : lookup register values = some value) : (register,value) ∈ values := by
  induction values with
  | nil => simp [lookup] at found
  | cons pair tail ih =>
    simp only [lookup] at found
    split at found
    · rename_i same
      have equal : pair.2 = value := Option.some.inj found
      have pairEq : (register,value) = pair := Prod.ext same equal.symm
      rw [pairEq]
      exact List.mem_cons_self
    · exact List.mem_cons_of_mem _ (ih found)

theorem constant_sound (facts : Facts) (state : Arm64.State) (holds : Holds facts state)
    (register : Arm64.Reg) (value : Addr) (known : constant facts register = some value) :
    state.readX register = value := by
  unfold constant at known
  split at known
  · rename_i zero
    have same : (0 : Addr) = value := Option.some.inj known
    rw [← same]
    simp [Arm64.State.readX, zero]
  · rename_i ordinary
    have bound32 : register.toNat < 32 := register.isLt
    have bound : register.toNat < 31 := by omega
    cases found : lookup register.toNat facts.constants with
    | none => simp [found] at known
    | some literal =>
      have same : BitVec.ofNat 64 literal = value :=
        Option.some.inj (by simpa only [found, Option.map_some] using known)
      have equal := holds register.toNat bound literal found
      simpa only [Arm64.State.readX, bound, ↓reduceDIte] using equal.trans same

theorem compare_selected (facts : Facts) (row : Row) (state : Arm64.State)
    (width : Arm64.Width) (nonzero : Bool) (register : Arm64.Reg) (offset : Addr)
    (holds : Holds facts state)
    (shape : row.successors = [row.index+1,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4]) :
    (if ((state.read width register != 0) == nonzero)
      then (BitVec.ofNat 64 (4*row.index)+offset).toNat/4 else row.index+1) ∈
      selected facts row (.compareBranch width nonzero register offset) := by
  cases known : constant facts register with
  | none =>
    simp only [selected, known, shape]
    split <;> simp
  | some value =>
    have equal := constant_sound facts state holds register value known
    simp only [selected, known, Arm64.State.read, equal]
    simp

theorem defined_read_checked (facts : Facts) (row : Row) (instruction : Arm64.Instr)
    (reachable : facts.reachable = true) (checked : Abstract.rowCheck facts row instruction = true)
    (location : Nat) (member : location ∈ row.uses) (promoted : assigned location = true) :
    isDefined facts location = true := by
  simp only [Abstract.rowCheck, reachable, ↓reduceIte, Bool.and_eq_true,
    List.all_eq_true] at checked
  have read := checked.1.1 location member
  simpa only [promoted, Bool.not_true, Bool.false_or] using read

theorem operand_constant_sound (facts : Facts) (state : Arm64.State) (holds : Holds facts state)
    (width : Arm64.Width) (rhs : Arm64.Operand) (value : BitVec width.bits)
    (known : operandConstant facts width rhs = some value) : Arm64.operand state width rhs = value := by
  cases rhs with
  | imm immediate => exact Option.some.inj known
  | extended register extend amount => simp [operandConstant] at known
  | shifted input shift amount =>
    cases shift with
    | lsr => simp [operandConstant] at known
    | asr => simp [operandConstant] at known
    | ror => simp [operandConstant] at known
    | lsl =>
      cases amount with
      | succ amount => simp [operandConstant] at known
      | zero =>
        cases found : constant facts input with
        | none => simp [operandConstant, found] at known
        | some wide =>
          have same : wide.setWidth width.bits = value :=
            Option.some.inj (by simpa only [operandConstant, found, Option.map_some] using known)
          have read := constant_sound facts state holds input wide found
          simp [Arm64.operand, Arm64.shift, Arm64.State.read, read, same]

theorem logical_fold_value (facts : Facts) (state : Arm64.State) (holds : Holds facts state)
    (width : Arm64.Width) (destination left : Arm64.Reg) (rhs : Arm64.Operand)
    (value : BitVec width.bits) (valid : destination.toNat < 31) (leftZero : left.toNat = 31)
    (known : operandConstant facts width rhs = some value) :
    (Arm64.exec (.logical width .orr false destination left rhs) state).readX destination = value.setWidth 64 := by
  have zero : state.read width left = 0 := by simp [Arm64.State.read, Arm64.State.readX, leftZero]
  have read := operand_constant_sound facts state holds width rhs value known
  change (state.write width destination (state.read width left ||| Arm64.operand state width rhs) _).readX destination = _
  rw [zero, read]
  have orZero : (0 : BitVec width.bits) ||| value = value := BitVec.zero_or
  rw [orZero]
  exact SummarySound.register_write_same state destination _ _ valid

theorem new_constant_sound (facts : Facts) (state : Arm64.State) (instruction : Arm64.Instr)
    (register literal : Nat) (holds : Holds facts state)
    (known : newConstant facts instruction = some (register,literal)) :
    (Arm64.exec instruction state).readX (BitVec.ofNat 5 register) = BitVec.ofNat 64 literal := by
  cases instruction with
  | moveWide width operation destination immediate amount =>
    cases operation with
    | movk => simp [newConstant] at known
    | movn =>
      simp only [newConstant] at known
      split at known
      · rename_i valid
        have equal := Prod.mk.inj (Option.some.inj known)
        rcases equal with ⟨rfl,rfl⟩
        simp only [BitVec.ofNat_toNat]
        simp [Arm64.execMoveWide, Arm64.State.write,
          SummarySound.register_write_same, valid]
      · simp at known
    | movz =>
      simp only [newConstant] at known
      split at known
      · rename_i valid
        have equal := Prod.mk.inj (Option.some.inj known)
        rcases equal with ⟨rfl,rfl⟩
        simp only [BitVec.ofNat_toNat]
        simp [Arm64.execMoveWide, Arm64.State.write,
          SummarySound.register_write_same, valid]
      · simp at known
  | logical width operation invert destination left rhs =>
    cases operation with
    | and => simp [newConstant] at known
    | ands => simp [newConstant] at known
    | eor => simp [newConstant] at known
    | orr =>
      cases invert with
      | true => simp [newConstant] at known
      | false =>
        simp only [newConstant] at known
        split at known
        · rename_i valid
          cases folded : operandConstant facts width rhs with
          | none => simp [folded] at known
          | some value =>
            have equal := Prod.mk.inj (Option.some.inj (by simpa only [folded, Option.map_some] using known))
            rcases equal with ⟨rfl,rfl⟩
            simp only [BitVec.ofNat_toNat]
            exact logical_fold_value facts state holds width destination left rhs value valid.1 valid.2 folded
        · simp at known
  | _ => simp [newConstant] at known

#print axioms compare_selected
#print axioms new_constant_sound
end SPromote.AbstractSound
