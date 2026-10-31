import SDscan.Split.Quote.SourceHomeChecks

/-! [observed] The source descriptor is initialized before entering scan
line: the setup region and callee entry have only the checked predecessors.
-- @ref LLP 0002.003#34-producers — check initialization dominance at the physical caller and callee.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def sourceInitRegion (i : Nat) : Bool := decide ((702 ≤ i ∧ i < 738) ∨ i = 3200)
def sourceInitPoint (i : Nat) : Bool :=
  (Dead.next i).all fun j => !sourceInitRegion j || sourceInitRegion i || i == 701
def sourceInitChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => sourceInitPoint (64*chunk+k)

theorem source_init_chunks : ∀ chunk : Fin 69, sourceInitChunk chunk.val = true := by decide +kernel
theorem source_init_predecessor (i j : Nat) (bound : i < 4359) (edge : j ∈ Dead.next i)
    (inside : sourceInitRegion j = true) : sourceInitRegion i = true ∨ i = 701 := by
  have chunks := source_init_chunks ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  have restore : 64*(i/64)+i%64 = i := by omega
  simp only [restore] at cell
  have selected := List.all_eq_true.mp cell j edge
  simpa only [inside,Bool.not_true,Bool.false_or,Bool.or_eq_true,beq_iff_eq] using selected

end SDscan.Split.Quote
