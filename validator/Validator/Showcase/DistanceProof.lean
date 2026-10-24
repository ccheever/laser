import Validator.Showcase.BodyProof
import Validator.Showcase.ScanLemmas

/-!
[inferred] Step-specific bridge from vector loads to the byte predicates.
-- @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — mask boundary.
-/
namespace Validator.Showcase
namespace IdentStep

theorem address_add (src : Addr) (p j : Nat) :
    src + BitVec.ofNat 64 p + BitVec.ofNat 64 j = src + BitVec.ofNat 64 (p+j) := by
  simp [BitVec.ofNat_add, BitVec.add_assoc]

theorem space_distance (s : State) (m : Mem) (a : Spec.Args) (p e : Nat)
    (hm : s.mem = m) (h0 : s.x 0 = a.src) (h1 : s.x 1 = BitVec.ofNat 64 p)
    (hpe : p ≤ e)
    (before : ∀ j, p ≤ j → j < e → Spec.space (Spec.byteAt m a j) = true)
    (boundary : Spec.space (Spec.byteAt m a e) = false) :
    (spaceDistance s).toNat = min 16 (e-p) := by
  obtain ⟨hb,he⟩ := block_prefix (fun j => Spec.space (Spec.byteAt m a j)) p e hpe before boundary
  apply vector_distance _ (fun i => Spec.space (Spec.byteAt m a (p+i))) _ _ (by omega) hb he
  intro i hi
  simp [spaces_lanes _ _ hi, lane_load _ _ _ hi, hm,h0,h1, address_add, Spec.byteAt]

theorem ident_distance (s : State) (m : Mem) (a : Spec.Args) (p e : Nat)
    (hm : s.mem = m) (h0 : s.x 0 = a.src) (h1 : s.x 1 = BitVec.ofNat 64 p)
    (hpe : p ≤ e)
    (before : ∀ j, p ≤ j → j < e → Spec.continues (Spec.byteAt m a j) (Spec.byteAt m a (j+1)) = true)
    (boundary : Spec.continues (Spec.byteAt m a e) (Spec.byteAt m a (e+1)) = false) :
    (identDistance s).toNat = min 16 (e-p) := by
  obtain ⟨hb,he⟩ := block_prefix (fun j => Spec.continues (Spec.byteAt m a j) (Spec.byteAt m a (j+1))) p e hpe before boundary
  apply vector_distance _ (fun i => Spec.continues (Spec.byteAt m a (p+i)) (Spec.byteAt m a (p+i+1))) _ _ (by omega) hb he
  intro i hi
  simp [ident_lanes _ _ _ hi, lane_load _ _ _ hi, hm,h0,h1, address_add, Spec.byteAt, Nat.add_assoc, Nat.add_comm, Nat.add_left_comm]

end IdentStep
end Validator.Showcase
