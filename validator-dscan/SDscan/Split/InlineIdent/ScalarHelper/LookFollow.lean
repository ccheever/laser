import SDscan.Split.InlineIdent.ScalarHelper.FollowRead
import SDscan.Split.InlineIdent.ScalarHelper.LookPC

/-! [inferred] The complete scalar lookahead call follows its actual source PCs.
-- @ref LLP 0002.003#34-producers — use the bounded-byte active branch and the restored caller LR.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarCaptureIndices := interval 1854 12
def scalarAtCallIndices := [1267]++scalarAtBodyIndices++[1278,1279,1280,1281]
def scalarReloadIndices := interval 1866 4
def scalarLookIndices := scalarCaptureIndices++scalarAtCallIndices++scalarReloadIndices

theorem scalar_capture_indices_pin : scalarCaptureIndices.map scalarGet = scalarLookCapture := by
  have bounds : ∀ index ∈ scalarCaptureIndices, 1832 ≤ index ∧ index < 1889 := by decide +kernel
  have equal := List.map_congr_left (fun index member => scalar_get_helper index (bounds index member).1 (bounds index member).2)
  exact equal.trans (by decide +kernel)

theorem scalar_at_call_indices_pin : scalarAtCallIndices.map scalarGet = scalarAtCall := by
  have bounds : ∀ index ∈ scalarAtCallIndices, 1267 ≤ index ∧ index < 1282 := by decide +kernel
  have equal := List.map_congr_left (fun index member => scalar_get_at index (bounds index member).1 (bounds index member).2)
  exact equal.trans (by decide +kernel)

theorem scalar_reload_indices_pin : scalarReloadIndices.map scalarGet = scalarReloadCode := by
  have bounds : ∀ index ∈ scalarReloadIndices, 1832 ≤ index ∧ index < 1889 := by decide +kernel
  have equal := List.map_congr_left (fun index member => scalar_get_helper index (bounds index member).1 (bounds index member).2)
  exact equal.trans (by decide +kernel)

theorem scalar_look_indices_pin : scalarLookIndices.map scalarGet = scalarLookahead := by
  simp only [scalarLookIndices,List.map_append,scalar_capture_indices_pin,scalar_at_call_indices_pin,
    scalar_reload_indices_pin,scalarLookahead]

theorem scalar_capture_length (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarLookCapture s).mem.readLE (s.x 6+0x8e8) 8 = s.mem.readLE (s.x 6+0x20f0) 8 := by
  rw [scalarLookCapture,Lower.execList_append]
  have first := scalar_param_length (Lower.execList (Recipe.saveSlots scalarSlots) s) (by rw [Recipe.saveSlots_x]; exact nowrap)
  rw [Recipe.saveSlots_x] at first
  exact first.trans (scalar_save_length s nowrap)

theorem scalar_capture_prefix_pin : (interval 1854 11).map scalarGet = scalarLookCapture.take 11 := by
  have bounds : ∀ index ∈ interval 1854 11, 1832 ≤ index ∧ index < 1889 := by decide +kernel
  have equal := List.map_congr_left (fun index member => scalar_get_helper index (bounds index member).1 (bounds index member).2)
  exact equal.trans (by decide +kernel)

theorem scalar_capture_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+7416) :
    Follows scalarGet base scalarCaptureIndices s := by
  have split : scalarCaptureIndices = interval 1854 11++[1865] := by decide +kernel
  rw [split,follows_append]
  have straight : ∀ index ∈ interval 1854 11, Lower.Utf8Layer.Straight (scalarGet index) = true := by
    have bounds : ∀ index ∈ interval 1854 11, 1832 ≤ index ∧ index < 1889 := by decide +kernel
    have checked : ∀ index ∈ interval 1854 11, Lower.Utf8Layer.Straight (atScalar index) = true := by decide +kernel
    intro index member
    rw [scalar_get_helper index (bounds index member).1 (bounds index member).2]
    exact checked index member
  refine ⟨linear_follows scalarGet base 1854 11 s pc straight,?_,trivial⟩
  rw [scalar_capture_prefix_pin,Recipe.linear_pc _ s (by decide +kernel),pc]
  change base+7416+44 = base+7460
  bv_omega

theorem scalar_capture_pc (s : Arm64.State) : (Lower.execList scalarLookCapture s).pc = s.pc-2348 := by
  have split : scalarLookCapture = scalarLookCapture.take 11++[.branch true 18446744073709549224#64] := by decide +kernel
  rw [split,Lower.execList_append]
  change (Lower.execList (scalarLookCapture.take 11) s).pc+18446744073709549224#64 = s.pc-2348
  rw [Recipe.linear_pc _ s (by decide +kernel)]
  change s.pc+44+18446744073709549224#64 = s.pc-2348
  bv_omega

theorem scalar_lookahead_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+7416)
    (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (active : s.x 11+1 < s.mem.readLE (s.x 6+0x20f0) 8) :
    Follows scalarGet base scalarLookIndices s := by
  let callState := Lower.execList scalarLookCapture s
  have callBase : callState.x 6 = s.x 6 := scalar_capture_base s
  have callActive : callState.mem.readLE (callState.x 6+2224#64) 8 <
      callState.mem.readLE (callState.x 6+2280#64) 8 := by
    have index : callState.mem.readLE (s.x 6+2224#64) 8 = s.x 11+1 := scalar_capture_index s nowrap
    have length : callState.mem.readLE (s.x 6+2280#64) 8 = s.mem.readLE (s.x 6+0x20f0) 8 := scalar_capture_length s nowrap
    rw [callBase,index,length]
    exact active
  have atPC : callState.pc = base+5068 := by
    rw [scalar_capture_pc,pc]
    bv_omega
  have atFollow := scalar_at_follows base callState atPC (by rw [callBase]; exact nowrap) callActive
  have bounds : ∀ index ∈ scalarAtCallIndices, 1267 ≤ index ∧ index < 1282 := by decide +kernel
  have atFollow : Follows scalarGet base scalarAtCallIndices callState :=
    (follows_congr atScalarAt scalarGet base _ _
      (fun index member => (scalar_get_at index (bounds index member).1 (bounds index member).2).symm)).mp atFollow
  rw [scalarLookIndices,follows_append,follows_append,List.map_append,scalar_capture_indices_pin,scalar_at_call_indices_pin,
    Lower.execList_append]
  refine ⟨⟨scalar_capture_follows base s pc,atFollow⟩,?_⟩
  apply linear_follows scalarGet base 1866 4
  · rw [scalar_at_call_pc callState (by rw [callBase]; exact nowrap),scalar_capture_link,pc]
    bv_omega
  · have bounds : ∀ index ∈ interval 1866 4, 1832 ≤ index ∧ index < 1889 := by decide +kernel
    have checked : ∀ index ∈ interval 1866 4, Lower.Utf8Layer.Straight (atScalar index) = true := by decide +kernel
    intro index member
    rw [scalar_get_helper index (bounds index member).1 (bounds index member).2]
    exact checked index member

#print axioms scalar_lookahead_follows
end SDscan.Split.InlineIdent.ScalarHelper
