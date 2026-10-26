import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Complete

/-!
[observed] Port of S3's recipeCall-entry assembly transported to the actual configured
builder and defined-only relation. All three parameter modes are proved;
spill-all establishes suspended-register initialization and setup retains it.
-- @ref LLP 0002.003#118-s4-the-route — assemble configured recipeCall entry while preserving suspended register homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows
open R3
open Showcase.FragmentV1

theorem call_entry (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (homes : HomeLaws) (expressions : ExpressionCorrect p image) :
    CallEntryCorrect p image := by
  exact CallEntry.correct p candidate image h expressions

#print axioms call_entry

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows
