import S4Homes.Recipe.QRet.ExplicitReturn
import S4Homes.Recipe.QRet.LoopExit
import S4Homes.Recipe.Assembly

/-!
[observed] The three transported rows fill their exact existing assembly
fields. The other ten fields remain explicit premises.
-- @ref LLP 0002.003#115-for-ccheever — discharge only the rows proved in this lane.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1
set_option Elab.async false

theorem rows_of_remaining (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (homes : HomeLaws)
    (expressions : ExpressionCorrect p image)
    (callEntry : ExpressionCorrect p image → R3.CallEntryCorrect p image)
    (returnResume : R3.ReturnResumeCorrect p image)
    (data : ExpressionCorrect p image → R3.DataSteps p image)
    (fallthrough : R3.FallthroughSteps p image)
    (jumps : R3.JumpSteps p image)
    (structural : R3.StructuralSteps p image)
    (tests : ExpressionCorrect p image → R3.TestSteps p image)
    (entrySyntax : Nonempty (R4.EntrySyntax p candidate image))
    (terminal : ExpressionCorrect p image → TerminalCorrect p image) :
    Recipe.Rows atomicWide p candidate image := {
  expressions
  callEntry
  explicitReturn := explicit_return p candidate image h homes
  implicitReturn := implicit_return p candidate image h homes
  returnResume
  data
  fallthrough
  loopExit := loop_exit p candidate image h homes
  jumps
  structural
  tests
  entrySyntax
  terminal }

#print axioms rows_of_remaining
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
