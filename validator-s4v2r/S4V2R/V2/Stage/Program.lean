import S4Homes.Compiler
import S4Shape.V2.CheckedCompilation

-- @ref LLP 0002.003#34-producers — staged checks on the literal V2 candidate.
namespace S4V2R.V2.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def program : Program := S4Shape.V2.compilationProgram
def allocation : AllocationCandidate := S4Shape.V2.checkedAllocation

theorem validated : program.validate = .ok () := S4Shape.V2.compilation_validated
theorem allocation_checked : check program allocation = .ok () := by
  change check S4Shape.V2.compilationProgram S4Shape.V2.checkedAllocation = .ok ()
  rw [← S4Shape.V2.compilation_allocation_plan]
  exact S4Shape.V2.compilation_check
theorem entry_shape : EntryShape program := S4Shape.V2.CertificateProof.compilation_entry_shape
theorem no_lanes : program.functions.any (fun fn => fn.locals.any (fun d => d.ty == .lane128)) = false :=
  S4Shape.V2.CertificateProof.compilation_no_lanes
theorem preparations : program.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) = true :=
  S4Shape.V2.CertificateProof.compilation_preparations

end S4V2R.V2.Stage
