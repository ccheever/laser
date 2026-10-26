import S4Homes.Recipe.QRet.LoopCases

/-!
[observed] S3's exhaustive loop-exit assembly over configured test and
continuation proofs. ExpressionCorrect remains a premise.
-- @ref LLP 0002.003#118-s4-the-route — close false tests and break completion with the configured compiler.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1

theorem loop_exit (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (_homes : HomeLaws) (expressions : ExpressionCorrect p image) :
    LoopExitSteps p image := by
  intro a ir next s related _ selected stepped _
  cases selected with
  | falseTest prep condition ann body previous rest todo evaluated =>
    exact LoopProof.false_test_step h expressions related prep body condition ann previous rest todo evaluated stepped
  | breakDone ann rest todo =>
    exact LoopProof.break_done_step h related ann rest todo stepped

#print axioms loop_exit
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
