import S4Homes.R3.Contracts

/-!
[observed] S3's run-bind and lifted-run inversion proofs apply unchanged to
the executable allocator Build type. These lemmas inspect no recipes.
-- @ref LLP 0002.003#34-producers — invert actual configured builder runs.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1 FragmentV1Alloc
set_option backward.isDefEq.respectTransparency false

theorem run_bind_ok {α β : Type} {action : Build α} {next : α → Build β}
    {input : BuildState} {output : β × BuildState}
    (run : (action >>= next).run input = .ok output) :
    ∃ value middle, action.run input = .ok (value, middle) ∧ (next value).run middle = .ok output := by
  change (do let (value, middle) ← action.run input; (next value).run middle) = .ok output at run
  cases first : action.run input with
  | error message => simp [first, bind, Except.bind] at run
  | ok pair =>
    rcases pair with ⟨value, middle⟩
    exact ⟨value, middle, rfl, by simpa only [first, bind, Except.bind] using run⟩

theorem run_lift_ok {α β : Type} (action : LowerM α) (next : α → Build β)
    (input : BuildState) (output : β × BuildState)
    (run : (monadLift action >>= next).run input = .ok output) :
    ∃ value, action = .ok value ∧ (next value).run input = .ok output := by
  cases action with
  | error message => cases run
  | ok value => exact ⟨value, rfl, run⟩

end Validator.Lower.FragmentV1.S4Homes.R3
