import Diag1k.FrozenProbes
import Diag1k.DeadReuse

-- @ref LLP 0010.002#2-choices — prove exact source-check correspondence before timing its reuse.
namespace Diag1k.SourceReuse
open Validator SDscan SDscan.Split
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem all_congr_mem {α : Type} (xs : List α) (p q : α → Bool)
    (h : ∀ a ∈ xs, p a = q a) : xs.all p = xs.all q := by
  revert h
  induction xs with
  | nil => intro h; rfl
  | cons a as ih =>
    intro h
    simp only [List.all_cons]
    rw [h a (by simp)]
    rw [ih (by intro x hx; exact h x (List.mem_cons_of_mem a hx))]

theorem sourceCheck_eq (j : Nat) : FrozenProbes.sourceCheck j = Quote.sourceCheck j := by
  unfold FrozenProbes.sourceCheck Quote.sourceCheck
  apply all_congr_mem
  intro k member
  have small := List.mem_range.mp member
  have bound : 64*j+k < 6105 := by omega
  simp only [FrozenForms.decodeFrozen_eq,DeadReuse.source_word (64*j+k) bound]

theorem source_checked_7 : ∀ j : Fin 8, Quote.sourceCheck (56+j.val) = true := by
  have checked : ∀ j : Fin 8, FrozenProbes.sourceCheck (56+j.val) = true := by decide +kernel
  intro j
  rw [← sourceCheck_eq]
  exact checked j

#print axioms sourceCheck_eq
#print axioms source_checked_7
end Diag1k.SourceReuse
