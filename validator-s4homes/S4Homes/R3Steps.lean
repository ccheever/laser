import S4Homes.R3.Assembly
import S4Homes.R3.HomeRead
import S4Homes.R3.ReadOnly
import S4Homes.R3.ReloadObstruction
import S4Homes.R3.Expressions
import S4Homes.R3.CallEntry
import S4Homes.R3.ExplicitReturn
import S4Homes.R3.ImplicitReturn
import S4Homes.R3.ReturnResume
import S4Homes.R3.Data
import S4Homes.R3.Fallthrough
import S4Homes.R3.LoopExit
import S4Homes.R3.Jumps
import S4Homes.R3.Structural
import S4Homes.R3.Tests
import S4Homes.R3.Unsupported

/-!
[inferred] The public R3 replacement is an assembly over named independent
rows. It has no direct admission; its remaining dependencies are explicit.
-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — checkpoint an exhaustive generic simulation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1

theorem statement_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (homes : HomeLaws) (expressions : ExpressionCorrect p image) :
    StatementSteps p image :=
  statement_steps_of_cases p image (data_steps p candidate image h homes expressions)
    (fallthrough p candidate image h homes) (loop_exit p candidate image h homes expressions)
    (jump_steps p candidate image h homes) (structural_steps p candidate image h homes)
    (test_steps p candidate image h homes expressions) (unsupported_steps p candidate image h homes)

theorem frame_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (homes : HomeLaws) (expressions : ExpressionCorrect p image) :
    FrameSteps p image :=
  frame_steps_of_cases p image (call_entry p candidate image h homes expressions)
    (explicit_return p candidate image h homes expressions) (implicit_return p candidate image h homes)
    (return_resume p candidate image h homes)

theorem step_simulates (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (homes : HomeLaws) : NextSteps p image := by
  have h := static_of_compile p candidate image compiled
  have expressions := expression_correct p candidate image h homes
  exact step_simulates_of_cases p image (statement_steps p candidate image h homes expressions)
    (frame_steps p candidate image h homes expressions)

#print axioms step_simulates
end Validator.Lower.FragmentV1.S4Homes.R3
