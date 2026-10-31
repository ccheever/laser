import SDscan.ScanSpec
import Validator.Lower.VectorBridge

/-! [inferred] The quote mask is a positive boundary mask. LF is an extra
boundary that the unchanged scalar dispatch may consume as an ordinary byte.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — use the pinned SHRN and lane semantics.
-/
namespace SDscan.Split.Quote
open Validator Showcase
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def keepByte (byte : Byte) : Bool := byte != 34 && byte != 92 && byte != 10

def stopVector (v : V128) : V128 :=
  (veq v (splat 10) ||| veq v (splat 34)) ||| veq v (splat 92)

def mask (v : V128) : U64 := shrn4 (stopVector v)

 theorem stopVector_lane (v : V128) (i : Nat) (hi : i < 16) :
    lane (stopVector v) i = truthByte (!(keepByte (lane v i))) := by
  simp only [stopVector, lane_or, veq, lane_zip, lane_splat, hi, truth_or]
  congr 1
  simp [keepByte, Bool.not_and, bne, Bool.or_comm, Bool.or_left_comm, Bool.or_assoc]

 theorem mask_boundary (v : V128) :
    mask v = boundaryMask (fun i => keepByte (lane v i)) := by
  rw [mask, shrn_truth _ _ (stopVector_lane v)]
  unfold boundaryMask
  apply pack_congr
  intro i _
  dsimp only
  by_cases h : keepByte (lane v i) = true
  · simp [h]
  · simp [Bool.eq_false_of_ne_true h]

 theorem mask_distance (v : V128) (k : Nat) (hk : k ≤ 16)
    (before : ∀ i, i < k → keepByte (lane v i) = true)
    (boundary : k < 16 → keepByte (lane v k) = false) :
    ((mask v).reverse.clz >>> 2).toNat = k := by
  rw [mask_boundary]
  exact Showcase.mask_distance _ k hk before boundary

 theorem mask_zero_iff (v : V128) :
    mask v = 0 ↔ ∀ i, i < 16 → keepByte (lane v i) = true := by
  rw [mask_boundary]
  constructor
  · intro zero i hi
    have bit := boundaryMask_bits (fun i => keepByte (lane v i)) (4*i) (by omega)
    rw [zero] at bit
    simpa [show 4*i/4 = i by omega] using bit.symm
  · intro all
    apply BitVec.eq_of_getLsbD_eq
    intro j hj
    rw [boundaryMask_bits _ j hj, all (j/4) (by omega)]
    simp

 theorem load_mask_distance (memory : Mem) (address : Addr) (k : Nat) (hk : k ≤ 16)
    (before : ∀ i, i < k → keepByte (memory (address+BitVec.ofNat 64 i)) = true)
    (boundary : k < 16 → keepByte (memory (address+BitVec.ofNat 64 k)) = false) :
    ((mask (memory.readLE address 16)).reverse.clz >>> 2).toNat = k := by
  apply mask_distance _ k hk
  · intro i hi
    rw [lane_load _ _ _ (by omega)]
    exact before i hi
  · intro hi
    rw [lane_load _ _ _ hi]
    exact boundary hi

#print axioms mask_boundary
#print axioms load_mask_distance
end SDscan.Split.Quote
