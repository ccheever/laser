import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Classifier
import Validator.Lower.Conditions

/-! [inferred] The actual first-hit scalar sequence and limit clamp.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — join at word 1889 with the bounded cursor.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem compare_lo (a b : BitVec 64) :
    Arm64.condition (Arm64.addWithCarry a (~~~b) true).2 3 = decide (a < b) := by
  exact Lower.condition_sub .lo a b

theorem compare_hs (a b : BitVec 64) :
    Arm64.condition (Arm64.addWithCarry a (~~~b) true).2 2 = decide (b ≤ a) := by
  exact Lower.sub_carry a b

theorem hit_value (s : Arm64.State) :
    (Lower.execList hitCode s).x 11 =
      if s.x 11+((s.x 0).ctz >>> 2) < s.x 10 then s.x 11+((s.x 0).ctz >>> 2) else s.x 10 := by
  simp [hitCode,targetCode,Arm64.execBit,Arm64.execAdd,Arm64.State.read,
    Arm64.State.write,Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,
    Arm64.operand,Arm64.shift,Lower.add_value,BitVec.ctz_eq_reverse_clz,
    show (11 : Fin 31).val = 11 from rfl]
  split <;> split <;> simp_all [BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def] <;> omega

theorem hit_pc (s : Arm64.State) : (Lower.execList hitCode s).pc = s.pc+80 := by
  simp [hitCode,targetCode,BitVec.add_assoc]

theorem hit_value_nat (s : Arm64.State) (cursor distance limit : Nat)
    (position : s.x 11 = BitVec.ofNat 64 cursor)
    (maskDistance : ((s.x 0).ctz >>> 2).toNat = distance)
    (bound : s.x 10 = BitVec.ofNat 64 limit)
    (sumSmall : cursor+distance < 2^64) (limitSmall : limit < 2^64) :
    (Lower.execList hitCode s).x 11 = BitVec.ofNat 64 (min (cursor+distance) limit) := by
  rw [hit_value,position,bound]
  have distanceWord : (s.x 0).ctz >>> 2 = BitVec.ofNat 64 distance := by
    rw [←maskDistance]
    simpa only [BitVec.setWidth_eq] using (BitVec.ofNat_toNat 64 ((s.x 0).ctz >>> 2)).symm
  rw [distanceWord,←BitVec.ofNat_add]
  simp only [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt sumSmall,
    Nat.mod_eq_of_lt limitSmall,decide_eq_true_eq]
  split <;> rename_i order
  · rw [Nat.min_eq_left (by omega)]
  · rw [Nat.min_eq_right (by omega)]

#print axioms hit_value_nat
end SDscan.Split.InlineIdent.Helper
