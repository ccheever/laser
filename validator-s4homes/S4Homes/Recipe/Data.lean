import S4Homes.Recipe.Data.Steps

/-!
[observed] The proved nozeroWide data row is transported to atomicWide.
Assignment, scalar load and scalar store share the incumbent semantics; the
syntax ports extract the actual recipe builder and complete continuations.
-- @ref LLP 0002.003#118-s4-the-route — assemble wide first writes without unconditional home storage.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open R3
open Showcase.FragmentV1

theorem data_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static atomicWide p candidate image) (homes : HomeLaws) (expressions : ExpressionCorrect atomicWide p image) :
    DataSteps p image := by
  intro a ir next s related _ selected stepped safe
  obtain ⟨stmt, rest, selected, todo⟩ := selected
  cases selected with
  | assign destination value =>
    exact Data.assign_step h homes expressions related destination value rest todo stepped
  | load destination buffer index field check =>
    exact Data.load_step h homes expressions related destination buffer index field check rest todo stepped safe
  | store buffer index field value check =>
    exact Data.store_step h homes expressions related buffer index field value check rest todo stepped safe

#print axioms data_steps

end Validator.Lower.FragmentV1.S4Homes.Recipe
