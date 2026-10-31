import SDscan.Split.Quote.RootGuard.Step
import SDscan.Split.Quote.ProducedHome

/-! [inferred] The actual trim argument stores carry bounded root positions
and line ends into initialized private homes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — justify both sides of the trim loop's numeric entry.
-/
namespace SDscan.Split.Quote.Trim
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def numericHomes : List Nat := [0x50,0x58,0x450]
theorem unique_start : uniqueHomeCheck 0x50 111 = true := by decide +kernel
theorem unique_end : uniqueHomeCheck 0x58 112 = true := by decide +kernel
theorem unique_result : uniqueHomeCheck 0x450 1248 = true := by decide +kernel

theorem start_home (run : Run 2) (flow : SourceFlowInvariant run) (nStores : SourceN.StoreInvariant run)
    (stores : HomeStoreInvariant run numericHomes) (state : FragmentV1Machine.State) (reached : SourceReachable run state) :
    BoundHome run 0x50 state := by
  apply produced_home run flow stores 0x50 111 (by simp [numericHomes]) (by decide) (by decide) 0 unique_start ?_ ?_ state reached
  · decide +kernel
  · exact RootGuard.trim_start run flow nStores

theorem end_home (run : Run 2) (flow : SourceFlowInvariant run) (nStores : SourceN.StoreInvariant run)
    (stores : HomeStoreInvariant run numericHomes) (state : FragmentV1Machine.State) (reached : SourceReachable run state) :
    BoundHome run 0x58 state := by
  apply produced_home run flow stores 0x58 112 (by simp [numericHomes]) (by decide) (by decide) 13 unique_end ?_ ?_ state reached
  · decide +kernel
  · exact RootGuard.trim_end run flow nStores

end SDscan.Split.Quote.Trim
