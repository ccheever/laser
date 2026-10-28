import S6.Helpers.Ident

-- @ref LLP 0002.003.001#8-the-s6-pilot — replay increasing finite histories with exact invariant and rank checks.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1 Surface
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

variable {start finish limit : Nat} {test : Nat → Bool}

theorem newline_path (path : ExprPath ls p e s v t) : ExprPath ls p (.newline e) s v t := by
  intro stack
  exact .next rfl (path stack)

theorem prefix_from_interval (positive : ∀ i, start ≤ i → i < finish → test i = true) (order : start ≤ finish) :
    Prefix test start finish := by
  induction finish generalizing start with
  | zero =>
    have same : start = 0 := by omega
    subst start
    exact .refl
  | succ finish ih =>
    by_cases same : start = finish+1
    · subst start; exact .refl
    · have before : start ≤ finish := by omega
      exact .snoc (ih (by intro i lo hi; exact positive i lo (by omega)) before)
        (positive finish before (by omega))

theorem prefix_order {first last : Nat} (path : Prefix test first last) : first ≤ last := by
  induction path with
  | refl => exact Nat.le_refl _
  | snoc _ _ ih => exact Nat.le_trans ih (Nat.le_succ _)

theorem increasing_loop_history (states : Nat → Scope) (history : Prefix test start finish)
    (tests : ∀ i, start ≤ i → i ≤ finish → ExprPath ls p condition (states i) (.bool (test i)) (states i))
    (invariants : ∀ i, start ≤ i → i ≤ finish → ClausesHold ls p inv (states i))
    (measures : ∀ i, start ≤ i → i < finish → ExprPath ls p rank (states i) (Val.nat .size (limit-i)) (states i))
    (bodies : ∀ i, start ≤ i → i < finish → BodyPath ls p body (states i) .normal (states (i+1)))
    (bound : finish ≤ limit) (small : limit < 2^64) (stop : test finish = false)
    (tail : BodyPath ls p rest (states finish) flow final) :
    LoopTestPath ls p condition inv rank body rest none (states start) flow final := by
  have advance : ∀ ending, Prefix test start ending → ending ≤ finish →
      (∀ (previous : Option Int), (decide (((limit-ending : Nat) : Int) < 0) ||
        previous.any (fun old => ((limit-ending : Nat) : Int) >= old)) = false →
        LoopTestPath ls p condition inv rank body rest previous (states ending) flow final) →
      ∀ (previous : Option Int), (decide (((limit-start : Nat) : Int) < 0) ||
        previous.any (fun old => ((limit-start : Nat) : Int) >= old)) = false →
        LoopTestPath ls p condition inv rank body rest previous (states start) flow final := by
    intro ending history
    induction history with
    | refl => intro _ last; exact last
    | @snoc i prior positive ih =>
      intro endingBound last
      apply ih (by omega)
      intro previous valid
      have lo : start ≤ i := prefix_order prior
      apply LoopTestPath.next (by simpa only [positive] using tests i lo (by omega))
        (measures i lo (by omega)) (size_asInt _ (by omega)) valid (bodies i lo (by omega))
        (Or.inl rfl) (invariants (i+1) (by omega) endingBound)
      apply last
      change (decide (((limit-(i+1) : Nat) : Int) < 0) || decide (((limit-(i+1) : Nat) : Int) >= ((limit-i : Nat) : Int))) = false
      simp [show ¬(((limit-(i+1) : Nat) : Int) < 0) by omega,
        show ¬(((limit-(i+1) : Nat) : Int) >= ((limit-i : Nat) : Int)) by omega]
  have lo : start ≤ finish := prefix_order history
  apply advance finish history (Nat.le_refl _)
  · intro previous valid
    exact LoopTestPath.stop (by simpa only [stop] using tests finish lo (Nat.le_refl _)) tail
  · simp

#print axioms newline_path
#print axioms prefix_order
#print axioms prefix_from_interval
#print axioms increasing_loop_history
end S6.Pilot
