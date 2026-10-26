import S4V2R.Lite.Stage.Validation
import S4V2R.Lite.Stage.CheckedAllocation

-- @ref LLP 0002.003#34-producers — retain all configured compiler checks for V2-lite.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem validated : program.validate = .ok () := compilation_validated
theorem allocation_checked : check program allocation = .ok () := compilation_check
theorem entry_shape : EntryShape program := by decide +kernel
theorem no_lanes : program.functions.any (fun fn => fn.locals.any (fun d => d.ty == .lane128)) = false := by
  decide +kernel
theorem preparations : program.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) = true := by
  decide +kernel

#print axioms validated
#print axioms allocation_checked
#print axioms entry_shape
#print axioms preparations
end S4V2R.Lite.Stage
