import Validator.Lower.FragmentV1.Operators
import Validator.Lower.FragmentV1.Homes

/-!
[inferred] The remaining scalar instruction seams: inverse-condition CSINC,
variable shifts with their admitted count, and CLZ/RBIT+CLZ including zero.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — executable scalar operations.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 4096

private theorem inverse_conditions : ∀ cond : Fin 14, ∀ n z c v : Bool,
    Arm64.condition ⟨n,z,c,v⟩ (BitVec.ofNat 4 (cond.val ^^^ 1)) =
      !Arm64.condition ⟨n,z,c,v⟩ (BitVec.ofNat 4 cond.val) := by decide

theorem inverse_condition (flags : Arm64.Flags) (cond : Fin 14) :
    Arm64.condition flags (BitVec.ofNat 4 (cond.val ^^^ 1)) =
      !Arm64.condition flags (BitVec.ofNat 4 cond.val) := by
  exact inverse_conditions cond flags.n flags.z flags.c flags.v

@[simp] theorem exec_shiftVar (s : Arm64.State) (op : Arm64.Shift)
    (dst lhs count : Arm64.Reg) :
    Arm64.exec (.shiftVar .x64 op dst lhs count) s =
      {s.write .x64 dst (Arm64.shift op (s.read .x64 lhs)
        ((s.read .x64 count) &&& 63).toNat) with pc := s.pc+4} := rfl

def conditionCode (dst : Fin 31) (cond : Fin 14) : Arm64.Instr :=
  .select .x64 .csinc (reg dst) 31 31 (BitVec.ofNat 4 (cond.val ^^^ 1))

theorem conditionCode_correct (s : Arm64.State) (dst : Fin 31) (cond : Fin 14) :
    (Arm64.exec (conditionCode dst cond) s).x dst =
      if Arm64.condition s.flags (BitVec.ofNat 4 cond.val) then 1 else 0 := by
  have he : Arm64.exec (conditionCode dst cond) s =
      {s.writeX (reg dst)
        (if Arm64.condition s.flags (BitVec.ofNat 4 (cond.val ^^^ 1)) then 0 else 1)
        with pc := s.pc+4} := by
    simp [conditionCode, Arm64.State.read, Arm64.State.write,
      Arm64.Width.bits, Arm64.State.readX]
  rw [he]
  dsimp only
  rw [write_reg_same]
  change (if Arm64.condition s.flags (BitVec.ofNat 4 (cond.val ^^^ 1)) then (0 : Addr) else 1) = _
  rw [inverse_condition]
  cases h : Arm64.condition s.flags (BitVec.ofNat 4 cond.val) <;> rfl

theorem masked_shift_count (v : Addr) (h : v.toNat < 64) : (v &&& 63).toNat = v.toNat := by
  change v.toNat &&& (2^6-1) = v.toNat
  exact Nat.and_two_pow_sub_one_of_lt_two_pow h

def variableShift (op : Arm64.Shift) (dst lhs count : Fin 31) : Arm64.Instr :=
  .shiftVar .x64 op (reg dst) (reg lhs) (reg count)

theorem variableShift_correct (s : Arm64.State) (op : Arm64.Shift)
    (dst lhs count : Fin 31) (h : (s.x count).toNat < 64) :
    Arm64.exec (variableShift op dst lhs count) s =
      {s.writeX (reg dst) (Arm64.shift op (s.x lhs) (s.x count).toNat) with pc := s.pc+4} := by
  have he : Arm64.exec (variableShift op dst lhs count) s =
      {s.writeX (reg dst) (Arm64.shift op (s.x lhs) ((s.x count) &&& 63).toNat)
        with pc := s.pc+4} := by
    simp [variableShift, Arm64.State.read, Arm64.State.write, Arm64.Width.bits]
  rw [he, masked_shift_count _ h]

def countCode (trailing : Bool) (dst : Fin 31) : List Arm64.Instr :=
  (if trailing then [.bit .x64 .rbit (reg dst) (reg dst)] else []) ++
    [.bit .x64 .clz (reg dst) (reg dst)]

theorem countCode_value (s : Arm64.State) (trailing : Bool) (dst : Fin 31) :
    (Lower.execList (countCode trailing dst) s).x dst =
      if trailing then (s.x dst).ctz else (s.x dst).clz := by
  cases trailing <;> simp [countCode, Arm64.execBit, Arm64.State.read,
    Arm64.State.write, Arm64.Width.bits, BitVec.ctz]

theorem clz_fits32 (v : Addr) : v.clz.toNat < 2^32 := by
  have h : v.clz.toNat ≤ 64 := BitVec.clz_le (x := v)
  omega

theorem count_fits32 (v : Addr) (trailing : Bool) :
    (if trailing then v.ctz else v.clz).toNat < 2^32 := by
  cases trailing
  · exact clz_fits32 v
  · exact clz_fits32 v.reverse

theorem countCode_zero (s : Arm64.State) (trailing : Bool) (dst : Fin 31)
    (h : s.x dst = 0) : (Lower.execList (countCode trailing dst) s).x dst = 64 := by
  rw [countCode_value, h]
  have hz : (0 : Addr).reverse = 0 := BitVec.reverse_eq_zero_iff.mpr rfl
  have hc : (0 : Addr).clz = (64 : Addr) := BitVec.clz_eq_iff_eq_zero.mpr rfl
  cases trailing
  · exact hc
  · exact (congrArg BitVec.clz hz).trans hc

#print axioms conditionCode_correct
#print axioms variableShift_correct
#print axioms countCode_value
#print axioms countCode_zero
end Recipe
end Validator.Lower.FragmentV1
