import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.Complete

/-!
[observed] Configured S4 return resumption reuses S3's egress/reload/copy/control
assembly, with wide first-write effects and suspended-register initialization.
-- @ref LLP 0002.003#118-s4-the-route — resume defined-only caller homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows
open R3
open Showcase.FragmentV1

theorem return_resume (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (homes : HomeLaws) :
    ReturnResumeCorrect p image := by
  exact ReturnResume.complete p candidate image h homes

#print axioms return_resume
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows
