import SDscan.Split.InlineIdent.Scalar.AtCall
import SDscan.Split.InlineIdent.ScalarHelper.Restore

/-! [inferred] Compose scalar caller capture, bounded-byte call, and caller reload.
-- @ref LLP 0002.003#34-producers — the old byte result is independent of private incoming spill contents.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarLookCapture : List Instr := Recipe.saveSlots scalarSlots++scalarParamCode
def scalarLookahead : List Instr := scalarLookCapture++scalarAtCall++scalarReloadCode

theorem scalar_capture_base (s : Arm64.State) :
    (Lower.execList scalarLookCapture s).x 6 = s.x 6 := by
  rw [scalarLookCapture,Lower.execList_append,scalar_param_gp _ 6 (by decide) (by decide),Recipe.saveSlots_x]

theorem scalar_capture_source (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarLookCapture s).mem.readLE (s.x 6+0x8e0) 8 = s.mem.readLE (s.x 6+0x20e8) 8 := by
  rw [scalarLookCapture,Lower.execList_append]
  have first := scalar_param_source (Lower.execList (Recipe.saveSlots scalarSlots) s) (by rw [Recipe.saveSlots_x]; exact nowrap)
  rw [Recipe.saveSlots_x] at first
  exact first.trans (scalar_save_source s nowrap)

theorem scalar_capture_index (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarLookCapture s).mem.readLE (s.x 6+0x8b0) 8 = s.x 11+1 := by
  rw [scalarLookCapture,Lower.execList_append]
  have first := scalar_param_index (Lower.execList (Recipe.saveSlots scalarSlots) s) (by rw [Recipe.saveSlots_x]; exact nowrap)
  rw [Recipe.saveSlots_x,Recipe.saveSlots_x] at first
  exact first

theorem scalar_lookahead_byte (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (outside : OutsidePrivate (s.x 6) (s.mem.readLE (s.x 6+0x20e8) 8+(s.x 11+1))) :
    (Lower.execList scalarLookahead s).x 13 =
      (s.mem (s.mem.readLE (s.x 6+0x20e8) 8+(s.x 11+1))).setWidth 64 := by
  let beforeCall := Lower.execList scalarLookCapture s
  have base : beforeCall.x 6 = s.x 6 := scalar_capture_base s
  have source : beforeCall.mem.readLE (beforeCall.x 6+0x8e0) 8 = s.mem.readLE (s.x 6+0x20e8) 8 := by
    rw [base]
    exact scalar_capture_source s nowrap
  have index : beforeCall.mem.readLE (beforeCall.x 6+0x8b0) 8 = s.x 11+1 := by
    rw [base]
    exact scalar_capture_index s nowrap
  have result := scalar_at_call_result beforeCall (by rw [base]; exact nowrap) (by rw [source,index,base]; exact outside)
  rw [scalarLookahead,Lower.execList_append,Lower.execList_append,scalar_reload_byte,scalar_at_call_base]
  rw [result,source,index]
  congr 1
  exact scalar_private_memory scalarLookCapture s (by decide +kernel) _ rfl nowrap _ outside

#print axioms scalar_lookahead_byte
end SDscan.Split.InlineIdent.ScalarHelper
