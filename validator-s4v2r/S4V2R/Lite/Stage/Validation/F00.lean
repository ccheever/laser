import S4V2R.Lite.Stage.Program
import S4Shape.V2.ValidationSupport

-- @ref LLP 0002.003#34-producers — validate one function and its finite call closure.
namespace S4V2R.Lite.Stage.Validation
open S4Shape.V2.Validation
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem checked00 : checkedFunction program LaserFragment.fn_950 = .ok () := by
  snapshot_rfl

#print axioms checked00
end S4V2R.Lite.Stage.Validation
