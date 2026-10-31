import SDscan.Split.InlineIdent.Scalar.FollowBridge
import SDscan.Split.InlineIdent.Scalar.LookPC

/-! [inferred] The complete scalar lookahead call follows its actual source PCs.
-- @ref LLP 0002.003#34-producers — use the bounded-byte active branch and the restored caller LR.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarCaptureIndices := interval 3380 27
def scalarAtCallIndices := [1267]++scalarAtBodyIndices++[1278,1279,1280,1281]
def scalarReloadIndices := interval 3407 21
def scalarLookIndices := scalarCaptureIndices++scalarAtCallIndices++scalarReloadIndices

theorem scalar_capture_indices_pin : scalarCaptureIndices.map scalarGet = scalarLookCapture := by
  have bounds : ∀ index ∈ scalarCaptureIndices, 3360 ≤ index ∧ index < 3446 := by decide +kernel
  have equal := List.map_congr_left (fun index member => scalar_get_inline index (bounds index member).1 (bounds index member).2)
  exact equal.trans (by decide +kernel)

theorem scalar_at_call_indices_pin : scalarAtCallIndices.map scalarGet = scalarAtCall := by
  have bounds : ∀ index ∈ scalarAtCallIndices, 1267 ≤ index ∧ index < 1282 := by decide +kernel
  have equal := List.map_congr_left (fun index member => scalar_get_at index (bounds index member).1 (bounds index member).2)
  exact equal.trans (by decide +kernel)

theorem scalar_reload_indices_pin : scalarReloadIndices.map scalarGet = scalarReloadCode := by
  have bounds : ∀ index ∈ scalarReloadIndices, 3360 ≤ index ∧ index < 3446 := by decide +kernel
  have equal := List.map_congr_left (fun index member => scalar_get_inline index (bounds index member).1 (bounds index member).2)
  exact equal.trans (by decide +kernel)

theorem scalar_look_indices_pin : scalarLookIndices.map scalarGet = scalarLookahead := by
  simp only [scalarLookIndices,List.map_append,scalar_capture_indices_pin,scalar_at_call_indices_pin,
    scalar_reload_indices_pin,scalarLookahead]

theorem scalar_capture_length (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarLookCapture s).mem.readLE (s.x 6+0x8e8) 8 = s.mem.readLE (s.x 6+0x47d0) 8 := by
  rw [scalarLookCapture,Lower.execList_append]
  have first := scalar_param_length (Lower.execList (Recipe.saveSlots scalarSlots) s) (by rw [Recipe.saveSlots_x]; exact nowrap)
  rw [Recipe.saveSlots_x] at first
  exact first.trans (scalar_save_length s nowrap)

theorem scalar_capture_prefix_pin : (interval 3380 26).map scalarGet = scalarLookCapture.take 26 := by
  have bounds : ∀ index ∈ interval 3380 26, 3360 ≤ index ∧ index < 3446 := by decide +kernel
  have equal := List.map_congr_left (fun index member => scalar_get_inline index (bounds index member).1 (bounds index member).2)
  exact equal.trans (by decide +kernel)

theorem scalar_capture_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+13520) :
    Follows scalarGet base scalarCaptureIndices s := by
  have split : scalarCaptureIndices = interval 3380 26++[3406] := by decide +kernel
  rw [split,follows_append]
  have straight : ∀ index ∈ interval 3380 26, Lower.Utf8Layer.Straight (scalarGet index) = true := by
    have bounds : ∀ index ∈ interval 3380 26, 3360 ≤ index ∧ index < 3446 := by decide +kernel
    have checked : ∀ index ∈ interval 3380 26, Lower.Utf8Layer.Straight (atScalar index) = true := by decide +kernel
    intro index member
    rw [scalar_get_inline index (bounds index member).1 (bounds index member).2]
    exact checked index member
  refine ⟨linear_follows scalarGet base 3380 26 s pc straight,?_,trivial⟩
  rw [scalar_capture_prefix_pin,Recipe.linear_pc _ s (by decide +kernel),pc]
  change base+13520+104 = base+13624
  bv_omega

theorem scalar_capture_pc (s : Arm64.State) : (Lower.execList scalarLookCapture s).pc = s.pc-8452 := by
  have split : scalarLookCapture = scalarLookCapture.take 26++[.branch true 18446744073709543060#64] := by decide +kernel
  rw [split,Lower.execList_append]
  change (Lower.execList (scalarLookCapture.take 26) s).pc+18446744073709543060#64 = s.pc-8452
  rw [Recipe.linear_pc _ s (by decide +kernel)]
  change s.pc+104+18446744073709543060#64 = s.pc-8452
  bv_omega

theorem scalar_lookahead_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+13520)
    (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (active : s.x 5+1 < s.mem.readLE (s.x 6+0x47d0) 8) :
    Follows scalarGet base scalarLookIndices s := by
  let callState := Lower.execList scalarLookCapture s
  have callBase : callState.x 6 = s.x 6 := scalar_capture_base s
  have callActive : callState.mem.readLE (callState.x 6+2224#64) 8 <
      callState.mem.readLE (callState.x 6+2280#64) 8 := by
    have index : callState.mem.readLE (s.x 6+2224#64) 8 = s.x 5+1 := scalar_capture_index s nowrap
    have length : callState.mem.readLE (s.x 6+2280#64) 8 = s.mem.readLE (s.x 6+0x47d0) 8 := scalar_capture_length s nowrap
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
  apply linear_follows scalarGet base 3407 21
  · rw [scalar_at_call_pc callState (by rw [callBase]; exact nowrap),scalar_capture_link,pc]
    bv_omega
  · have bounds : ∀ index ∈ interval 3407 21, 3360 ≤ index ∧ index < 3446 := by decide +kernel
    have checked : ∀ index ∈ interval 3407 21, Lower.Utf8Layer.Straight (atScalar index) = true := by decide +kernel
    intro index member
    rw [scalar_get_inline index (bounds index member).1 (bounds index member).2]
    exact checked index member

#print axioms scalar_lookahead_follows
end SDscan.Split.InlineIdent
