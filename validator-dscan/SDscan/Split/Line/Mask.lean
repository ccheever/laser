import SDscan.ScanSpec
import Validator.Lower.VectorBridge

/-! [inferred] The root scan uses a positive LF mask. The ISA bridge is the
existing, kernel-checked bridge used by the UTF-8 lowering.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — relate the pinned NEON mask to actual bytes.
-/
namespace SDscan.Split.Line
open Validator Showcase
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def mask (memory : Mem) (address : Addr) : BitVec 64 :=
  shrn4 (veq (memory.readLE address 16) (splat 10))

theorem mask_eq (memory : Mem) (address : Addr) :
    mask memory address = boundaryMask (fun i => memory (address+BitVec.ofNat 64 i) != 10) := by
  unfold mask
  rw [shrn_truth _ (fun i => memory (address+BitVec.ofNat 64 i) == 10) (by
    intro i hi
    simp only [veq,lane_zip _ _ _ _ hi,lane_load _ _ _ hi,lane_splat _ _ hi])]
  apply pack_congr
  intro i _
  by_cases equal : memory (address+BitVec.ofNat 64 i) = 10 <;> simp [equal]

theorem mask_bit (memory : Mem) (address : Addr) (j : Nat) (bound : j < 64) :
    (mask memory address).getLsbD j = (memory (address+BitVec.ofNat 64 (j/4)) == 10) := by
  rw [mask_eq,boundaryMask_bits _ _ bound]
  exact Bool.not_not _

theorem mask_zero (memory : Mem) (address : Addr) :
    mask memory address = 0 ↔ ∀ i, i < 16 → memory (address+BitVec.ofNat 64 i) ≠ 10 := by
  constructor
  · intro zero i bound equal
    have bit := mask_bit memory address (4*i) (by omega)
    rw [zero] at bit
    simp [show 4*i/4 = i by omega,equal] at bit
  · intro absent
    apply BitVec.eq_of_getLsbD_eq
    intro j bound
    rw [mask_bit _ _ _ bound]
    simpa using absent (j/4) (by omega)

theorem mask_distance (memory : Mem) (address : Addr) (k : Nat) (bound : k < 16)
    (before : ∀ i, i < k → memory (address+BitVec.ofNat 64 i) ≠ 10)
    (hit : memory (address+BitVec.ofNat 64 k) = 10) :
    ((mask memory address).reverse.clz >>> 2).toNat = k := by
  change ((mask memory address).ctz >>> 2).toNat = k
  rw [mask_eq]
  apply Showcase.mask_distance _ k (by omega)
  · intro i hi; exact bne_iff_ne.mpr (before i hi)
  · intro _; simp [hit]

theorem mask_nonzero (memory : Mem) (address : Addr) (k : Nat) (bound : k < 16)
    (hit : memory (address+BitVec.ofNat 64 k) = 10) : mask memory address ≠ 0 := by
  intro zero
  exact (mask_zero memory address).mp zero k bound hit

#print axioms mask_eq
#print axioms mask_distance
end SDscan.Split.Line
