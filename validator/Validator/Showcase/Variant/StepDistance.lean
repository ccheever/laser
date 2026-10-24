import Validator.Showcase.Variant.StepBody
import Validator.Showcase.ScanLemmas

/-!
[inferred] Step-specific bridge from vector loads to the byte predicates.
-- @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — mask boundary.
-/
namespace Validator.Showcase
namespace IdentStep2
open IdentStep

theorem space_distance (s : State) (m : Mem) (a : Spec.Args) (p e : Nat)
    (hm : s.mem = m) (h0 : s.x 0 = a.src) (h1 : s.x 1 = BitVec.ofNat 64 p)
    (hpe : p ≤ e)
    (before : ∀ j, p ≤ j → j < e → Spec.space (Spec.byteAt m a j) = true)
    (boundary : Spec.space (Spec.byteAt m a e) = false) :
    (spaceDistance s).toNat = min 16 (e-p) := by
  obtain ⟨hb,he⟩ := block_prefix (fun j => Spec.space (Spec.byteAt m a j)) p e hpe before boundary
  unfold spaceDistance
  apply vector_distance _ (fun i => Spec.space (Spec.byteAt m a (p+i))) _ _ (by omega) hb he
  intro i hi
  simp [spaces_lanes _ _ hi, lane_load _ _ _ hi, hm,h0,h1, BitVec.ofNat_add, BitVec.add_assoc, Spec.byteAt]

theorem ident_distance (s : State) (m : Mem) (a : Spec.Args) (p e : Nat)
    (hm : s.mem = m) (h0 : s.x 0 = a.src) (h1 : s.x 1 = BitVec.ofNat 64 p)
    (hpe : p ≤ e)
    (before : ∀ j, p ≤ j → j < e → Spec.continues (Spec.byteAt m a j) (Spec.byteAt m a (j+1)) = true)
    (boundary : Spec.continues (Spec.byteAt m a e) (Spec.byteAt m a (e+1)) = false) :
    (identDistance s).toNat = min 16 (e-p) := by
  obtain ⟨hb,he⟩ := block_prefix (fun j => Spec.continues (Spec.byteAt m a j) (Spec.byteAt m a (j+1))) p e hpe before boundary
  unfold identDistance
  apply vector_distance _ (fun i => Spec.continues (Spec.byteAt m a (p+i)) (Spec.byteAt m a (p+i+1))) _ _ (by omega) hb he
  intro i hi
  rw [ident_lanes _ _ _ hi, lane_ext_next _ _ _ hi, lane_load _ _ _ hi]
  simp [hm,h0,h1, BitVec.ofNat_add, BitVec.add_assoc, Spec.byteAt, Nat.add_assoc]

/-- [inferred] Even the second block's lookahead load fits the unchanged
64-byte padding contract: the paired iteration reads at most 48 bytes. -/
theorem padded_pair_load_bound (m : Mem) (a : Spec.Args) (h : Spec.Contract m a)
    (q j : Nat) (hq : q ≤ a.n) (hj : j < 48) :
    a.src.toNat ≤ (a.src + BitVec.ofNat 64 q + BitVec.ofNat 64 j).toNat ∧
    (a.src + BitVec.ofNat 64 q + BitVec.ofNat 64 j).toNat < a.src.toNat + a.n + 64 := by
  simp only [BitVec.toNat_add, BitVec.toNat_ofNat]
  have := h.srcNoWrap
  omega

end IdentStep2
end Validator.Showcase
