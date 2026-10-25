import Validator.Lower.FragmentV1.Compact
import Validator.Lower.Conditions

/-!
[inferred] Exact scalar normalization and sign extension used by B2. Narrow
results live zero-extended in x registers; signed operands are extended only
at comparison/shift/cast/count operations.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — finite machine widths and explicit signedness.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false

@[simp] theorem signedness_beq (a b : Signedness) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl

@[simp] theorem armWidth_beq_self (a : Arm64.Width) : (a == a) = true := by
  cases a <;> rfl

@[simp] theorem rotate_zero (v : Addr) : v.rotateRight 0 = v := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp [BitVec.getLsbD_rotateRight, hi]

theorem ones64_bits : ∀ i : Fin 64, (18446744073709551615#64).getLsbD i = true := by decide

def lowMask (width : Width) : Addr := BitVec.ofNat 64 (2^width.bits-1)

theorem lowMask_bits : ∀ width : Width, ∀ i : Fin 64,
    (lowMask width).getLsbD i = decide (i.val < width.bits) := by
  intro width
  cases width <;> decide

theorem scalar_masks (width : Width) :
    Arm64.decodeBitMasks .x64 true (width.bits-1) 0 false =
      some (lowMask width, lowMask width) := by
  cases width <;> decide

def normalizeCode (width : Width) (dst : Fin 31) : List Arm64.Instr :=
  if width.bits < 64 then [.bitfield .x64 false (reg dst) (reg dst) 0 (width.bits-1)] else []

def signedCode (width : Width) (sign : Signedness) (dst : Fin 31) : List Arm64.Instr :=
  if sign == .signed && width.bits < 64 then
    [.bitfield .x64 true (reg dst) (reg dst) 0 (width.bits-1)] else []

theorem lowMask_value (width : Width) (v : Addr) :
    v &&& lowMask width = (v.setWidth width.bits).setWidth 64 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [BitVec.getLsbD_and, BitVec.getLsbD_setWidth]
  rw [lowMask_bits width ⟨i, hi⟩]
  simp [hi, Bool.and_comm]

theorem normalizeCode_value (s : Arm64.State) (width : Width) (dst : Fin 31) :
    (Lower.execList (normalizeCode width dst) s).x dst =
      ((s.x dst).setWidth width.bits).setWidth 64 := by
  unfold normalizeCode
  split
  · simpa [Arm64.execBitfield, scalar_masks, Arm64.State.read,
      Arm64.State.write, Arm64.Width.bits, BitVec.and_assoc]
      using lowMask_value width (s.x dst)
  · have hw : width = .w64 := by cases width <;> simp_all [Width.bits]
    subst width
    simp [Width.bits]

theorem signMask_value (width : Width) (v : Addr) :
    ((if v.getLsbD (width.bits-1) then ~~~(0 : Addr) else 0) &&& ~~~lowMask width) |||
      (v &&& lowMask width) = (v.setWidth width.bits).signExtend 64 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  have hw : 0 < width.bits := by cases width <;> decide
  rw [BitVec.getLsbD_signExtend]
  simp only [BitVec.getLsbD_or, BitVec.getLsbD_and, BitVec.getLsbD_not,
    lowMask_bits width ⟨i, hi⟩, BitVec.getLsbD_setWidth, BitVec.msb_setWidth,
    hw, decide_true, Bool.true_and, hi]
  by_cases hl : i < width.bits <;>
    cases hs : v.getLsbD (width.bits-1) <;>
    simp [hl, hs, hi, ones64_bits ⟨i, hi⟩]

theorem signedCode_value (s : Arm64.State) (width : Width) (sign : Signedness) (dst : Fin 31) :
    (Lower.execList (signedCode width sign dst) s).x dst =
      if sign == .signed then ((s.x dst).setWidth width.bits).signExtend 64 else s.x dst := by
  unfold signedCode
  split
  · rename_i hc
    have hs : sign = .signed := by cases sign <;> simp_all
    subst sign
    simpa [Arm64.execBitfield, scalar_masks, Arm64.State.read,
      Arm64.State.write, Arm64.Width.bits, BitVec.and_assoc]
      using signMask_value width (s.x dst)
  · cases sign
    · simp
    · have hw : width = .w64 := by cases width <;> simp_all [Width.bits]
      subst width
      simp [Width.bits]

#print axioms normalizeCode_value
#print axioms signedCode_value
end Recipe
end Validator.Lower.FragmentV1
