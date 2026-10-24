import Validator.Lower.Simulation

/-!
[inferred] Reusable scalar algebra for the ISA's carry arithmetic and UBFM
aliases. Finite mask computations use kernel `decide`, independently of data.
-- @ref LLP 0002.003#34-producers — instruction meanings through model lemmas.
-/
namespace Validator.Lower
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

theorem add_value (a b : BitVec 64) : (Arm64.addWithCarry a b false).1 = a + b := by
  simp [Arm64.addWithCarry, BitVec.setWidth_add, BitVec.setWidth_setWidth_of_le]

theorem sub_value (a b : BitVec 64) : (Arm64.addWithCarry a (~~~b) true).1 = a - b := by
  simp [Arm64.addWithCarry, BitVec.setWidth_add, BitVec.setWidth_setWidth_of_le,
    BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add, BitVec.add_assoc]

theorem lsl_masks : ∀ k : Fin 64,
    (Arm64.decodeBitMasks .x64 true (63-k.val) ((64-k.val)%64) false).getD (0#64,0#64) =
      ((~~~(0#64) <<< k.val), ~~~(0#64)) := by decide

theorem lsr_masks : ∀ k : Fin 64,
    (Arm64.decodeBitMasks .x64 true 63 k.val false).getD (0#64,0#64) =
      (~~~(0#64), (~~~(0#64) >>> k.val)) := by decide

theorem rotate_lsl (x : BitVec 64) (k : Fin 64) :
    x.rotateRight ((64-k.val)%64) &&& (~~~(0#64) <<< k.val) = x <<< k.val := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [BitVec.getLsbD_and, BitVec.getLsbD_shiftLeft,
    BitVec.getLsbD_not, BitVec.getLsbD_zero, Bool.not_false, Bool.and_true]
  by_cases h : i < k.val
  · simp [h]
  · have his : i-k.val < 64 := by omega
    by_cases hz : k.val = 0
    · simp [hz, hi]
    · have hr : (64-k.val)%64 = 64-k.val := Nat.mod_eq_of_lt (by omega)
      have hc : ¬i < 64-(64-k.val) := by omega
      have he : i-(64-(64-k.val)) = i-k.val := by omega
      simp [h, his, hr, hc, he, hi]

theorem rotate_lsr (x : BitVec 64) (k : Fin 64) :
    x.rotateRight k.val &&& (~~~(0#64) >>> k.val) = x >>> k.val := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [BitVec.getLsbD_and, BitVec.getLsbD_ushiftRight,
    BitVec.getLsbD_not, BitVec.getLsbD_zero, Bool.not_false, Bool.and_true]
  by_cases h : k.val+i < 64
  · have hc : i < 64-k.val := by omega
    simp [BitVec.getLsbD_rotateRight, Nat.mod_eq_of_lt k.isLt, hc, h]
  · have hx : x.getLsbD (k.val+i) = false := BitVec.getLsbD_of_ge x (k.val+i) (by omega)
    simp [h, hx]

theorem lsl_value (s : Arm64.State) (d a : Arm64.Reg) (k : Fin 64) :
    Arm64.execBitfield s .x64 false d a ((64-k.val)%64) (63-k.val) =
      s.writeX d (s.readX a <<< k.val) := by
  simp [Arm64.execBitfield, show (Arm64.Width.x64 == Arm64.Width.x64) = true by decide,
    lsl_masks k, Arm64.State.read, Arm64.State.write, Arm64.Width.bits]
  change s.writeX d ((s.readX a).rotateRight (64-k.val) &&&
    (BitVec.allOnes 64 <<< k.val) &&& BitVec.allOnes 64) = _
  rw [BitVec.and_allOnes]
  simpa only [BitVec.not_zero, BitVec.rotateRight_mod_eq_rotateRight] using
    congrArg (s.writeX d) (rotate_lsl (s.readX a) k)

theorem lsr_value (s : Arm64.State) (d a : Arm64.Reg) (k : Fin 64) :
    Arm64.execBitfield s .x64 false d a k.val 63 =
      s.writeX d (s.readX a >>> k.val) := by
  simp [Arm64.execBitfield, show (Arm64.Width.x64 == Arm64.Width.x64) = true by decide,
    lsr_masks k, Arm64.State.read, Arm64.State.write, Arm64.Width.bits]
  change s.writeX d ((s.readX a).rotateRight k.val &&&
    BitVec.allOnes 64 &&& (BitVec.allOnes 64 >>> k.val)) = _
  rw [BitVec.and_allOnes]
  exact congrArg (s.writeX d) (rotate_lsr (s.readX a) k)

#print axioms add_value
#print axioms sub_value
#print axioms lsl_masks
#print axioms lsr_masks
#print axioms rotate_lsl
#print axioms rotate_lsr
#print axioms lsl_value
#print axioms lsr_value
end Validator.Lower
