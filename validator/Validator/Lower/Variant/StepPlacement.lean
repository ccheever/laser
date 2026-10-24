import Validator.Lower.Placement
import Validator.Lower.Variant.StepContract
import Validator.Showcase.MemoryLemmas

/-!
[inferred] Byte frames turn placement into evolving fetch facts.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — code is ordinary memory.
-/
namespace Validator.Lower.Variant
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

theorem placed_frame (m t : Mem) (a : Showcase.Spec.Args) (code : Addr)
    (hp : Placed m code) (hn : (imageRegion code).NoWrap)
    (hd : (imageRegion code).Disjoint (outputRegion a))
    (hf : OutsideEq (outputRegion a) m t) : Placed t code := by
  change code.toNat + 4*Image.words.length < 2^64 at hn
  intro j hj
  rw [← hp j hj]
  apply readLE_congr
  intro i hi
  apply hf
  have hjb : 4*j+i < 4*Image.words.length := by omega
  have hx : (code + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 i).toNat = code.toNat + (4*j+i) := by
    rw [BitVec.add_assoc, ← BitVec.ofNat_add]
    exact add_toNat code _ (by exact Nat.lt_trans (by omega) hn)
  change ¬(a.out.toNat ≤ (code + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 i).toNat ∧
    (code + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 i).toNat < a.out.toNat+16)
  dsimp [Region.Disjoint, imageRegion, outputRegion] at hd
  rw [hx]
  omega

theorem placed_decode (m : Mem) (code : Addr) (hp : Placed m code)
    (j : Nat) (hj : j < Image.intended.length) :
    Arm64.decode (m.readLE (code + BitVec.ofNat 64 (4*j)) 4) = some (Image.intended[j]) := by
  rw [hp j (by have := Image.sizes; omega)]
  have h := congrArg (fun xs => xs[j]?) Image.decodes
  simpa [List.getElem?_map, List.getElem?_take, hj,
    List.getElem?_eq_getElem (show j < Image.words.length by have := Image.sizes; omega)] using h

end Validator.Lower.Variant
