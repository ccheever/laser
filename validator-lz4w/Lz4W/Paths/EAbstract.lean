import Lz4W.Paths.ESupport

/-! [inferred] Answer preservation across E's local abstract transitions.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — preserve the complete parse history.
-/
namespace Lz4W.Paths.E
open Validator Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

/-- [observed] Every local phase after a token has a stable six-step continuation. -/
theorem resume_step_non_token (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (h : a.phase ≠ .token) :
    Abstract.resume src cap (Abstract.step src cap a) = Abstract.resume src cap a := by
  have stable := walk_stable src cap 5 1 (Abstract.step src cap a) (phaseRank_bound _)
  unfold Abstract.resume
  rw [stable]
  cases hp : a.phase
  case token => exact False.elim (h hp)
  all_goals simp only [Abstract.walk, hp, Abstract.step]

private theorem turn_progress (src : ByteArray) (cap p : Nat) (out : ByteArray)
    (last : Option Nat) (q : Nat) (next : ByteArray) (prev : Option Nat)
    (h : Abstract.turn src cap p out last = .next q next prev) : p < q ∧ q ≤ src.size := by
  rw [Abstract.turn_eq] at h
  cases hs : Lz4Spec.sequence src cap p with
  | none => simp [hs] at h
  | some pair =>
    obtain ⟨seq, n⟩ := pair
    have bounds := Lz4Spec.sequence_progress src cap p n seq hs
    simp only [hs] at h
    split at h
    · contradiction
    · cases hm : seq.matchCopy with
      | none => simp [hm] at h
      | some m =>
        simp only [hm] at h
        split at h
        · contradiction
        · cases h
          exact bounds

private theorem resume_token_turn (src : ByteArray) (cap p : Nat) (out : ByteArray)
    (last : Option Nat) :
    Abstract.resume src cap (Abstract.step src cap (Abstract.head p out last)) =
      (do
        let result ← match Abstract.turn src cap p out last with
          | .next q bytes prev => Abstract.loop src cap q bytes prev
          | .done result => result
        if result.size ≤ cap then some result else none) := by
  unfold Abstract.resume Abstract.turn
  rw [walk_stable src cap 5 1 _ (phaseRank_bound _)]
  generalize Abstract.walk src cap 5 (Abstract.step src cap (Abstract.head p out last)) = t
  cases hp : t.phase <;> simp only [hp, bind, Option.bind]

/-- [observed] A token step preserves the root continuation, including the loop's progress guard. -/
theorem resume_token_step (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (h : a.phase = .token) :
    Abstract.resume src cap (Abstract.step src cap a) = Abstract.resume src cap a := by
  rcases a with ⟨p, out, last, phase⟩
  dsimp at h
  subst phase
  change Abstract.resume src cap (Abstract.step src cap (Abstract.head p out last)) = _
  rw [resume_token_turn]
  change _ = (do let result ← Abstract.loop src cap p out last; if result.size ≤ cap then some result else none)
  rw [Abstract.loop]
  cases ht : Abstract.turn src cap p out last with
  | done result => rfl
  | next q bytes prev =>
    have bounds := turn_progress src cap p out last q bytes prev ht
    simp only [bounds, and_self, ↓reduceDIte]

/-- [observed] Token loading is one abstract step. -/
theorem token_steps (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (hp : a.phase = .token) (hpos : a.pos < src.size) :
    Abstract.Steps src cap a
      {a with pos := a.pos+1, phase := .literalLength src[a.pos].toNat} := by
  exact .cons a {a with pos := a.pos+1, phase := .literalLength src[a.pos].toNat} _
    (by simp only [Abstract.step, hp, hpos, ↓reduceDIte]) (.refl _)

#print axioms resume_token_step
#print axioms resume_step_non_token
end Lz4W.Paths.E
