import S4V2R.Lite.Stage.Validation.F04

-- @ref LLP 0002.003#34-producers — validate one function and its finite call closure.
namespace S4V2R.Lite.Stage.Validation
open S4Shape.V2.Validation
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem checked05 : checkedFunction program LaserFragment.fn_948 = .ok () := by
  snapshot_rfl

#print axioms checked05
end S4V2R.Lite.Stage.Validation
