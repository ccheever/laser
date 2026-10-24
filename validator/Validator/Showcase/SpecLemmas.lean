import Validator.Showcase.Spec
import Validator.Showcase.MemoryLemmas

/-!
[inferred] Step-specific footprint: the 16-byte record is the only memory
that can change. Addresses outside it are quantified over the entire Mem.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — caller-supplied output.
-/
namespace Validator.Showcase
namespace Spec

theorem writeIdent_frame (m : Mem) (a : Args) (q e : Nat) (x : Addr)
    (outside : ∀ i, i < 16 → x ≠ a.out + BitVec.ofNat 64 i) :
    writeIdent m a q e x = m x := by
  unfold writeIdent
  rw [writeLE_frame]
  · apply writeLE_frame
    intro i hi
    exact outside i (by omega)
  · intro i hi
    simpa [BitVec.ofNat_add, BitVec.add_assoc] using outside (8+i) (by omega)

theorem step_frame (m : Mem) (a : Args) (x : Addr)
    (outside : ∀ i, i < 16 → x ≠ a.out + BitVec.ofNat 64 i) :
    (step m a).mem x = m x := by
  unfold step
  dsimp only
  split
  · exact writeIdent_frame m a _ _ x outside
  · rfl

end Spec
end Validator.Showcase

namespace Validator.Showcase.Spec
/-- [inferred] All bytes of the overlapping 16-byte loads are readable at
any loop cursor q ≤ n; the largest relative byte address is q+16. -/
theorem padded_load_bound (m : Validator.Mem) (a : Args) (h : Contract m a)
    (q j : Nat) (hq : q ≤ a.n) (hj : j < 17) :
    a.src.toNat ≤ (a.src + BitVec.ofNat 64 q + BitVec.ofNat 64 j).toNat ∧
    (a.src + BitVec.ofNat 64 q + BitVec.ofNat 64 j).toNat < a.src.toNat + a.n + 64 := by
  simp only [BitVec.toNat_add, BitVec.toNat_ofNat]
  have := h.srcNoWrap
  omega

/-- [inferred] The packed column occupies 24 bits under the cursor contract. -/
theorem column_bound (m : Validator.Mem) (a : Args) (h : Contract m a)
    (q : Nat) (hqn : q ≤ a.n) :
    0 < q-a.lineStart+1 ∧ q-a.lineStart+1 < 2^24 := by
  have := h.size
  omega
end Validator.Showcase.Spec
