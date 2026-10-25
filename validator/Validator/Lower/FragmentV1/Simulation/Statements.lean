import Validator.Lower.FragmentV1.Simulation.Statements.SplitAssembly
import Validator.Lower.FragmentV1.Simulation.Statements.Data.Step
import Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough.Step
import Validator.Lower.FragmentV1.Simulation.Statements.LoopExit.Step
import Validator.Lower.FragmentV1.Simulation.Statements.Jumps.Step

/-!
[inferred] The frozen statement simulation is an application of the proved
case assembly to four independent proof lanes; see Statements/SPLIT.md.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose exact small transitions while retaining the public theorem statement.
-/
namespace Validator.Lower.FragmentV1.Simulation
open Showcase.FragmentV1

theorem statement_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    StatementSteps p image :=
  Statements.statement_steps_of_cases h expressions
    (Statements.data_steps p candidate image h expressions)
    (Statements.fallthrough_steps p candidate image h expressions)
    (Statements.loop_exit_steps p candidate image h expressions)
    (Statements.jump_steps p candidate image h expressions)

#print axioms statement_steps
end Validator.Lower.FragmentV1.Simulation
