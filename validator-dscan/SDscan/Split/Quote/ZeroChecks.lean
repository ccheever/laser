import SDscan.Split.Quote.ZeroRegion

/-! [observed] Kernel checks of every incoming source edge to the region
where the open-quote flag must still be zero.
-- @ref LLP 0002.003#34-producers — verify the complete finite predecessor table.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem zero_chunks : ∀ chunk : Fin 69, zeroChunk chunk.val = true := by decide +kernel

theorem zero_predecessor (i j : Nat) (bound : i < 4359) (edge : j ∈ Dead.next i)
    (inside : zeroRegion j = true) :
    i = 3668 ∨ (zeroRegion i = true ∧ preserves21 (Dead.code i) = true) := by
  have chunks := zero_chunks ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  have restore : 64*(i/64)+i%64 = i := by omega
  simp only [restore] at cell
  have selected := List.all_eq_true.mp cell j edge
  simpa only [inside,Bool.not_true,Bool.false_or,Bool.or_eq_true,Bool.and_eq_true,beq_iff_eq] using selected

#print axioms zero_predecessor
end SDscan.Split.Quote
