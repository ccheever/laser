import SInline.Stage.CheckedAllocation
import SInline.Stage.Validation

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def allocation : AllocationCandidate := checkedAllocation

theorem validated : program.validate = .ok () := compilation_validated

theorem allocation_checked : check program allocation = .ok () := by
  change check program checkedAllocation = .ok ()
  rw [← compilation_allocation_plan]
  exact compilation_check

theorem entry_shape : EntryShape program := by decide +kernel

theorem no_lanes : program.functions.any (fun fn => fn.locals.any (fun d => d.ty == .lane128)) = false := by decide +kernel

theorem preparations : program.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) = true := by decide +kernel
end SInline.Stage
