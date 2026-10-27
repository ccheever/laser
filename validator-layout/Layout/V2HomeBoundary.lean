import Layout.HomeGuards
import S4V2R.V2.DeployedImage

-- @ref LLP 0002.003#118-s4-the-route — [inferred] preserve the measured finite home-separation result and bind it to the actual proved V2 allocation.
namespace Layout.V2Homes
open AddressUse

set_option maxRecDepth 100000
set_option maxHeartbeats 0

/-- These are the frame extent and LR offsets inventoried from the checked
V2 words. This component proves home separation, not whole-image refinement. -/
def frame : FrameSpec := {
  bytes := 25904
  slots := [1624,2208,2808,3456,4048,6968,7600,8368,8960,11584,12136,
    13728,14352,15824,16552,17336,18600,19864] }

theorem allocation_checked : checkHomeOffsets S4Shape.V2.shapeAllocation frame = true := by
  decide +kernel

theorem actual_allocation_checked :
    checkHomeOffsets S4V2R.V2.shapeRecipeImage.allocation frame = true := by
  have allocation := (Validator.Lower.FragmentV1.S4Homes.placementSound
    Validator.Lower.FragmentV1.S4Homes.atomicWide).1 S4Shape.V2.shapeProgram
      S4Shape.V2.shapeAllocation S4V2R.V2.shapeRecipeImage S4V2R.V2.recipe_compiles
  rw [allocation.2.2.1]
  exact allocation_checked

end Layout.V2Homes
