import Validator.Lower.Simulation
import Validator.Showcase.LaneLemmas

/-!
[inferred] Reusable bridge between the ISA's OR-of-shifted-lanes representation
and the fragment's concatenation representation. No classifier predicates occur.
-- @ref LLP 0002.003#2-the-precedents-and-the-route-they-point-to — proved vector primitives.
-/
namespace Validator.Lower
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

-- [inferred] A finite split on bit positions keeps these proofs kernel checked.
private theorem bit_cases (p : Nat → Prop) (n : Nat)
    (h : ∀ i : Fin n, p i.val) : ∀ i, i < n → p i := by
  intro i hi; exact h ⟨i, hi⟩

theorem lanes_pack (f : Nat → Byte) : Arm64.lanes 8 f = Showcase.pack 8 16 f := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  rw [Showcase.pack_bits 8 16 (by decide) f i hi]
  refine bit_cases (fun j => (Arm64.lanes 8 f).getLsbD j =
    (f (j/8)).getLsbD (j%8)) 128 ?_ i hi
  simp [Fin.forall_fin_succ, Arm64.lanes, List.range_succ]

theorem movi_value (s : Arm64.State) (d : Arm64.Reg) (b : Byte) :
    Arm64.execVecMovi s d b false = s.writeV d (Showcase.splat b) := by
  simp [Arm64.execVecMovi, lanes_pack, Showcase.splat]

theorem compare_value (s : Arm64.State) (op : Arm64.VecCmp) (d a b : Arm64.Reg) :
    Arm64.execVecCompare s op d a (some b) = s.writeV d
      ((match op with | .eq => Showcase.veq | .hi => Showcase.vgt | .hs => Showcase.vge)
        (s.readV a) (s.readV b)) := by
  cases op <;> simp [Arm64.execVecCompare, lanes_pack, Showcase.veq, Showcase.vgt,
    Showcase.vge, Showcase.zipBytes, Showcase.truthByte, Showcase.lane, Arm64.lane, decide_eq_true_eq]

theorem shrn_value (s : Arm64.State) (d a : Arm64.Reg) :
    Arm64.execVecShrn s d a 4 = s.writeV d ((Showcase.shrn4 (s.readV a)).setWidth 128) := by
  unfold Arm64.execVecShrn
  apply congrArg (s.writeV d)
  apply congrArg (BitVec.setWidth 128)
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  rw [Showcase.shrn4, Showcase.pack_bits 4 16 (by decide) _ i hi]
  generalize s.readV a = v
  refine bit_cases (fun j =>
    ((List.range 8).foldl (fun acc k => acc |||
      (((Arm64.lane 16 v k >>> 4).setWidth 8).setWidth 64 <<< (8*k))) (0#64)).getLsbD j =
      ((Showcase.lane v (j/4)).extractLsb' (if j/4 % 2 = 0 then 4 else 0) 4).getLsbD (j%4))
      64 ?_ i hi
  simp [Fin.forall_fin_succ, Arm64.lane, Showcase.lane, List.range_succ,
    BitVec.getLsbD_extractLsb']

theorem tbl_index (v : BitVec 128) (idx : Byte) :
    (v >>> (idx.setWidth 128 <<< 3)).setWidth 8 = Showcase.lane v idx.toNat := by
  have h : (idx.setWidth 128 <<< 3).toNat = 8*idx.toNat := by
    have hb := idx.isLt
    simp [BitVec.toNat_shiftLeft, BitVec.toNat_setWidth, Nat.shiftLeft_eq,
      Nat.mod_eq_of_lt (show idx.toNat < 2^128 by omega),
      Nat.mul_comm]
    omega
  change (v >>> (idx.setWidth 128 <<< 3).toNat).setWidth 8 = _
  rw [h, BitVec.setWidth_ushiftRight_eq_extractLsb]
  rfl

theorem tbl_value (s : Arm64.State) (d a b : Arm64.Reg) :
    Arm64.execVecTbl s d a b = s.writeV d (Showcase.tbl (s.readV a) (s.readV b)) := by
  simp only [Arm64.execVecTbl, lanes_pack, Showcase.tbl, Showcase.mapBytes]
  apply congrArg (s.writeV d)
  apply Showcase.pack_congr
  intro i hi
  simp only [tbl_index, BitVec.lt_def]
  rfl

#print axioms tbl_index
#print axioms tbl_value
#print axioms bit_cases
#print axioms lanes_pack
#print axioms movi_value
#print axioms compare_value
#print axioms shrn_value

end Validator.Lower
