-- @ref LLP 0049.017.014#chunk-contracts
import Cycle

namespace Cycle
open Route Pause
variable {σ α : Type} {c : Code} {p : Policy σ α}

-- One invariant across a positive number of edges. The layout may
-- advance physically (unrolling) or revisit the same instruction.
theorem span {count cost : Nat} (atIndex : Nat → Point σ → Prop)
    (step : ∀ i, i < count → ∀ x, atIndex i x →
      ∃ y, Edge c p x y cost ∧ atIndex (i+1) y)
    {x : Point σ} (start : atIndex 0 x) (pos : 0 < count) :
    ∃ y, Edge c p x y (count*cost) ∧ atIndex count y := by
  suffices ∀ n, n ≤ count → 0 < n →
      ∃ y, Edge c p x y (n*cost) ∧ atIndex n y from this _ (Nat.le_refl _) pos
  intro n
  induction n with
  | zero => intro _ h;omega
  | succ n ih =>
    intro le _
    by_cases zero : n = 0
    · subst n
      rw [Nat.one_mul]
      exact step 0 le _ start
    obtain ⟨y,prev,ok⟩ := ih (by omega) (by omega)
    obtain ⟨z,go,after⟩ := step n le _ ok
    rw [Nat.succ_mul]
    exact ⟨z,prev.thenDo go,after⟩


-- A dispatch may spend different numbers of instructions reaching
-- the same continuation. Keep the actual cost existentially, including
-- zero if the cut is already at entry. This is not a progress rule.
theorem resume {x y : Point σ} {fuel rest : Nat} {post : α → Prop}
    {cuts : List Nat} (hit : x.run c (before p cuts) (fuel+1) = some y)
    (tail : Solves c p y rest post) :
    ∃ used, used ≤ fuel ∧ Solves c p x (used+rest) post := by
  obtain ⟨used,lt,eq,_⟩ := sound c p cuts (fuel+1) x.pc x.s x.data y hit
  have step : ∀ n, x.run c p (n+used) = y.run c p n := eq
  obtain ⟨pos,short,ok⟩ := tail
  refine ⟨used,by omega,by omega,?_,?_⟩
  · rw [show used+rest-1=rest-1+used by omega,step,short]
  intro spare
  rw [show spare+(used+rest)=spare+rest+used by omega,step]
  exact ok spare

end Cycle
