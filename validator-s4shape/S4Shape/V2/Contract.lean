import S4Shape.V2.Program

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — validation stays an explicit positive proof obligation.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

/-- All contract fields apart from validation and entry ABI shape transport
from S3. The two residual checks remain named instead of a monolithic decide. -/
theorem program_contract_of_checks
    (validated : shapeProgram.validate = .ok ()) (entryShape : EntryShape shapeProgram) :
    ProgramContract shapeProgram := by
  refine ⟨validated,entryShape,?_,?_,?_,?_,?_,?_,?_,?_,?_⟩
  all_goals first
    | simpa only [entry_eq] using lexerS3_programContract.2.2.1
    | simpa only [entry_eq] using lexerS3_programContract.2.2.2.1
    | simpa only [entry_eq] using lexerS3_programContract.2.2.2.2.1
    | simpa only [entry_eq] using lexerS3_programContract.2.2.2.2.2.1
    | simpa only [entry_eq] using lexerS3_programContract.2.2.2.2.2.2.1
    | simpa only [Program.layout,layouts_eq] using lexerS3_programContract.2.2.2.2.2.2.2.1
    | simpa only [Program.layout,layouts_eq] using lexerS3_programContract.2.2.2.2.2.2.2.2.1
    | simpa only [Program.layout,layouts_eq] using lexerS3_programContract.2.2.2.2.2.2.2.2.2.1
    | simpa only [Program.layout,layouts_eq] using lexerS3_programContract.2.2.2.2.2.2.2.2.2.2

#print axioms program_contract_of_checks
end S4Shape.V2
