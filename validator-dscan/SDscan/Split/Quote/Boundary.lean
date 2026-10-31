import SDscan.Split.Quote.Mask

/-! [inferred] A finite least-boundary witness supplies both the zero-mask
case and the exact nonzero-mask distance, without a solver oracle.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — establish the first hit for arbitrary bytes.
-/
namespace SDscan.Split.Quote
open Validator Showcase
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false

def first (keep : Nat → Bool) : Nat → Nat → Nat
  | start,0 => start
  | start,width+1 => if keep start then first keep (start+1) width else start

 theorem first_spec (keep : Nat → Bool) (width start : Nat) :
    start ≤ first keep start width ∧ first keep start width ≤ start+width ∧
    (∀ i, start ≤ i → i < first keep start width → keep i = true) ∧
    (first keep start width < start+width → keep (first keep start width) = false) := by
  induction width generalizing start with
  | zero => simp [first]; omega
  | succ width ih =>
    simp only [first]
    split
    · rename_i yes
      obtain ⟨lo,hi,before,boundary⟩ := ih (start+1)
      refine ⟨by omega,by omega,?_,?_⟩
      · intro i lower upper
        by_cases eq : i = start
        · simpa only [eq] using yes
        · exact before i (by omega) upper
      · intro short
        exact boundary (by omega)
    · rename_i no
      exact ⟨by omega,by omega,by omega,fun _ => Bool.eq_false_of_ne_true no⟩

noncomputable def blockBoundary (v : V128) : Nat := first (fun i => keepByte (lane v i)) 0 16

 theorem blockBoundary_spec (v : V128) :
    blockBoundary v ≤ 16 ∧
    (∀ i, i < blockBoundary v → keepByte (lane v i) = true) ∧
    (blockBoundary v < 16 → keepByte (lane v (blockBoundary v)) = false) := by
  simpa [blockBoundary] using (first_spec (fun i => keepByte (lane v i)) 16 0).2

 theorem blockBoundary_distance (v : V128) :
    ((mask v).reverse.clz >>> 2).toNat = blockBoundary v :=
  mask_distance v _ (blockBoundary_spec v).1 (blockBoundary_spec v).2.1 (blockBoundary_spec v).2.2

 theorem blockBoundary_zero (v : V128) : mask v = 0 ↔ blockBoundary v = 16 := by
  rw [mask_zero_iff]
  constructor
  · intro all
    have bound := (blockBoundary_spec v).1
    by_cases short : blockBoundary v < 16
    · have yes := all _ short
      have no := (blockBoundary_spec v).2.2 short
      rw [yes] at no
      cases no
    · omega
  · intro eq i hi
    exact (blockBoundary_spec v).2.1 i (by omega)

#print axioms blockBoundary_spec
#print axioms blockBoundary_distance
end SDscan.Split.Quote
