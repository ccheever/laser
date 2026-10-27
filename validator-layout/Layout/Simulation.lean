import Validator.Showcase.FragmentV1Machine

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] simulation runs the concrete ghost-augmented Arm64 model.
namespace Layout
open Validator
namespace Simulation
open Showcase.FragmentV1.FragmentV1Machine

theorem run_add (n m : Nat) (s : State) :
    run (n+m) s = (run n s).bind (run m) := by
  induction n generalizing s with
  | zero => simp [run]
  | succ n ih =>
    simp only [Nat.succ_add, run]
    cases hs : step s <;> simp [ih]

/-- Zero target steps permit deletion; multiple target steps permit insertion.
This theorem lifts terminating runs only. Divergence reflection would need a
rank or a positive-progress argument in addition to this structure. -/
structure Forward (rel : State → State → Prop) : Prop where
  step : ∀ s t s', rel s t → Showcase.FragmentV1.FragmentV1Machine.step s = some s' →
    ∃ n t', run n t = some t' ∧ rel s' t'

theorem simulate_run {rel : State → State → Prop} (sim : Forward rel)
    (n : Nat) (s t s' : State) (related : rel s t) (ran : run n s = some s') :
    ∃ m t', run m t = some t' ∧ rel s' t' := by
  induction n generalizing s t with
  | zero =>
    have hs : s = s' := Option.some.inj ran
    exact ⟨0,t,rfl,hs ▸ related⟩
  | succ n ih =>
    cases hs : Showcase.FragmentV1.FragmentV1Machine.step s with
    | none => simp [run, hs] at ran
    | some u =>
      obtain ⟨k,v,hv,hr⟩ := sim.step s t u related hs
      have hu : run n u = some s' := by simpa [run,hs] using ran
      obtain ⟨m,t',ht',hr'⟩ := ih u v hr hu
      exact ⟨k+m,t',by rw [run_add,hv]; exact ht',hr'⟩

end Simulation
end Layout
