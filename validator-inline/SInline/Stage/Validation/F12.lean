import SInline.Stage.Validation.F11

-- @ref LLP 0002.003#34-producers — validate one function and its finite call closure.
namespace SInline.Stage.Validation
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem checked12 : checkedFunction program LaserFragment.fn_946 = .ok () := by
  snapshot_rfl

#print axioms checked12
end SInline.Stage.Validation
