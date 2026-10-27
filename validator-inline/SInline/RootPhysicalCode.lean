import SInline.RootCode
import S4Shape.V2.RootJoint.PhysicalCode

-- @ref LLP 0002.003#118-s4-the-route — the physical front contains no selected helper; only its enclosing inline line-tail and loop markers change.
namespace SInline.RootPhysicalCode
open Validator Showcase.FragmentV1
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint.Physical
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

 theorem front_unchanged : RootCode.rewrite front = front := rfl
 theorem body_shape : RootCode.body = .seq front RootCode.lineTail := rfl
 theorem front_shape : front = .seq firstHalf (.seq trimPosition routeTail) := rfl
 theorem marker_shape (base n : Nat) : RootCode.marker base n =
    .loopNext RootCode.prep Stages.condition Stages.annotation RootCode.body [n-base]::RootCode.outerRest := rfl

#print axioms body_shape
end SInline.RootPhysicalCode
