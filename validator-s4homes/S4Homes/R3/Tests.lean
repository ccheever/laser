import S4Homes.R3.TestSupport.Branch
import S4Homes.R3.TestSupport.LoopBody
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource

/-!
[observed] S3 source inversion and configured branch/loop entry compose the
test row. Expression correctness remains an explicit premise. The S4 data
transports preserve suspended register-spill initialization.
-- @ref LLP 0002.003#118-s4-the-route — reuse generic control proofs for configured tests.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1

theorem test_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (homes : HomeLaws) (expressions : ExpressionCorrect p image) :
    TestSteps p image := by
  intro a ir next s related _ test sourceStep _
  cases test with
  | branch condition yes no rest todo =>
    have same : {ir with todo := .branch condition yes no :: rest} = ir := by
      simp only [← todo]
    obtain ⟨value, evaluated, target⟩ := Simulation.Statements.branch_source
      p ir next rest condition yes no (by simpa only [same] using sourceStep)
    rw [target]
    exact TestSupport.branch_entry h expressions related condition yes no rest todo value evaluated
  | loopTrue prep condition ann body previous rest todo evaluated =>
    have same : {ir with todo := .loopTest prep condition ann body previous :: rest} = ir := by
      simp only [← todo]
    rcases Simulation.Statements.loop_test_source p ir next rest prep body condition ann previous
        (by simpa only [same] using sourceStep) with falseCase | trueCase
    · have impossible := falseCase.1.symm.trans evaluated
      cases impossible
    · obtain ⟨_, rank, target⟩ := trueCase
      rw [target]
      exact TestSupport.loop_body_entry h expressions related prep body condition ann previous rank rest todo evaluated

#print axioms test_steps

end Validator.Lower.FragmentV1.S4Homes.R3
