import S4Shape.IdentTables

-- @ref LLP 0002.003#118-s4-the-route — equality requires the first rejected cursor, beyond summary bounds.
namespace S4Shape.IdentProof

/-- Every preceding cursor is accepted; stop itself is rejected, including the
limit. This is a mathematical characterization, not another interpreter. -/
def FirstStop (accept : Nat → Bool) (start limit stop : Nat) : Prop :=
  start ≤ stop ∧ stop ≤ limit ∧ accept stop = false ∧
    ∀ i, start ≤ i → i < stop → accept i = true

theorem first_stop_unique (accept : Nat → Bool) (left : FirstStop accept start limit i)
    (right : FirstStop accept start limit j) : i = j := by
  by_cases before : i < j
  · have admitted := right.2.2.2 i left.1 before
    rw [left.2.2.1] at admitted
    contradiction
  · by_cases after : j < i
    · have admitted := left.2.2.2 j right.1 after
      rw [right.2.2.1] at admitted
      contradiction
    · omega

/-- Exact finite specification exists independently of either implementation.
The open run proof must show each real execution establishes this predicate. -/
theorem first_stop_exists (accept : Nat → Bool) (start limit : Nat)
    (bound : start ≤ limit) (atLimit : accept limit = false) :
    ∃ stop, FirstStop accept start limit stop := by
  have build : ∀ remaining begin_, begin_ + remaining = limit →
      ∃ stop, FirstStop accept begin_ limit stop := by
    intro remaining
    induction remaining with
    | zero =>
      intro begin_ equal
      have same : begin_ = limit := by omega
      subst begin_
      exact ⟨limit,by unfold FirstStop; exact ⟨Nat.le_refl _,Nat.le_refl _,atLimit,by intros; omega⟩⟩
    | succ remaining ih =>
      intro begin_ equal
      cases test : accept begin_ with
      | false =>
        exact ⟨begin_,by unfold FirstStop; exact ⟨Nat.le_refl _,by omega,test,by intros; omega⟩⟩
      | true =>
        obtain ⟨stop,lower,upper,rejected,prefix_⟩ := ih (begin_+1) (by omega)
        refine ⟨stop,?_⟩
        refine ⟨by omega,upper,rejected,?_⟩
        intro i low high
        by_cases same : i = begin_
        · simpa only [same] using test
        · exact prefix_ i (by omega) high
  exact build (limit-start) start (by omega)

#print axioms first_stop_unique
#print axioms first_stop_exists
end S4Shape.IdentProof
