import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Build

/-!
[observed] Syntax port of `S4Homes/R3/Data/Support.lean` to the atomic recipe builder.

[inferred] Builder success is a syntactic fact about emitted code. These
inversions recover successful sub-builders and the private-actual exclusion;
they assert nothing about source or encoded execution.
-- @ref LLP 0002.003#34-producers — derive support restrictions from actual successful recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def BuildRuns (action : Build α) : Prop := ∃ input value output, action.run input = .ok (value, output)

theorem buildRuns_bind {action : Build α} {next : α → Build β}
    (h : BuildRuns (action >>= next)) : BuildRuns action ∧ ∃ value, BuildRuns (next value) := by
  obtain ⟨input, result, output, h⟩ := h
  rw [StateT.run_bind] at h
  cases first : action.run input with
  | error message => simp [first, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨value, state⟩
    have last : (next value).run state = .ok (result, output) := by
      simpa [first, bind, Except.bind] using h
    exact ⟨⟨input, value, state, first⟩, value, state, result, output, last⟩

theorem buildRuns_head {action : Build α} {next : α → Build β}
    (h : BuildRuns (action >>= next)) : BuildRuns action := (buildRuns_bind h).1

theorem buildRuns_tail {action : Build α} {next : α → Build β}
    (h : BuildRuns (action >>= next)) : ∃ value, BuildRuns (next value) := (buildRuns_bind h).2

theorem buildRuns_lift {action : LowerM α} {next : α → Build β}
    (h : BuildRuns (monadLift action >>= next)) : ∃ value, action = .ok value ∧ BuildRuns (next value) := by
  cases action with
  | error message => obtain ⟨_, _, _, h⟩ := h; cases h
  | ok value => exact ⟨value, rfl, h⟩

theorem not_buildRuns_error (error : CompileError) : ¬ BuildRuns (throw error : Build α) := by
  rintro ⟨_, _, _, h⟩
  cases h


end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
