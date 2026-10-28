import SPromote.PathCompletion

/-!
[inferred] Two encoded runs with the required first external return have the
same budget and final machine. This transports the complete ABI witness.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the universal completion ABI conjunct.
-/
namespace SPromote.CompletionUnique
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine

theorem raw (fuel : Nat) (initial final : FragmentV1Machine.State)
    (executed : FragmentV1Machine.run fuel initial = some final) :
    Arm64.run fuel initial.machine = some final.machine := by
  rw [←run_projection,executed]
  rfl

theorem equal (words : List (BitVec 32)) (initial : FragmentV1Machine.State) (left right : Nat)
    (finalLeft finalRight : FragmentV1Machine.State)
    (runLeft : FragmentV1Machine.run left initial = some finalLeft)
    (runRight : FragmentV1Machine.run right initial = some finalRight)
    (externalLeft : ExternalReturnOnlyAtCompletion words left initial)
    (externalRight : ExternalReturnOnlyAtCompletion words right initial) : left = right ∧ finalLeft = finalRight := by
  have rawLeft := raw left initial finalLeft runLeft
  have rawRight := raw right initial finalRight runRight
  have same : left = right := by
    rcases Nat.lt_trichotomy left right with smaller | equal | larger
    · have inside := (externalRight left (by omega) finalLeft.machine rawLeft).1 smaller
      have outside := (externalLeft left (Nat.le_refl _) finalLeft.machine rawLeft).2 rfl
      exact False.elim (outside.2.2 inside)
    · exact equal
    · have inside := (externalLeft right (by omega) finalRight.machine rawRight).1 larger
      have outside := (externalRight right (Nat.le_refl _) finalRight.machine rawRight).2 rfl
      exact False.elim (outside.2.2 inside)
  refine ⟨same,?_⟩
  subst right
  exact Option.some.inj (runLeft.symm.trans runRight)

#print axioms equal
end SPromote.CompletionUnique
