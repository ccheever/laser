import SInline.Program

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — validation stays an explicit positive proof obligation.
namespace SInline
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

/-- All contract fields apart from validation and entry ABI shape transport
from S3. The two residual checks remain named instead of a monolithic decide. -/
theorem program_contract_of_checks
    (validated : inlineProgram.validate = .ok ()) (entryShape : EntryShape inlineProgram) :
    ProgramContract inlineProgram := by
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
end SInline
