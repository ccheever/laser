import SDscan.Split.InlineIdent.ScalarHelper.LookRestore

/-! [inferred] The scalar lookahead returns to the original letter-test PC.
-- @ref LLP 0002.003#34-producers — caller LR and sequential reload lengths determine the continuation.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_call_link (s : Arm64.State) (offset : Addr) :
    (Arm64.exec (.branch true offset) s).x 30 = s.pc+4 := by
  simp [Arm64.exec,Arm64.State.writeX,show (30 : Fin 31).val = 30 from rfl]

theorem scalar_param_link (s : Arm64.State) :
    (Lower.execList scalarParamCode s).x 30 = s.pc+28 := by
  have parts : scalarParamCode = scalarParamCode.take 6++[.branch true 18446744073709549224#64] := by decide +kernel
  rw [parts,Lower.execList_append]
  change (Arm64.exec (.branch true 18446744073709549224#64) (Lower.execList (scalarParamCode.take 6) s)).x 30 = _
  rw [scalar_call_link,Recipe.linear_pc _ s (by decide +kernel)]
  change s.pc+24+4 = s.pc+28
  bv_omega

theorem scalar_capture_link (s : Arm64.State) :
    (Lower.execList scalarLookCapture s).x 30 = s.pc+48 := by
  rw [scalarLookCapture,Lower.execList_append,scalar_param_link,
    Recipe.linear_pc (Recipe.saveSlots scalarSlots) s (by decide +kernel)]
  change s.pc+20+28 = s.pc+48
  bv_omega

theorem scalar_lookahead_pc (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarLookahead s).pc = s.pc+64 := by
  rw [scalarLookahead,Lower.execList_append,Lower.execList_append,
    Recipe.linear_pc scalarReloadCode _ (by decide +kernel),scalar_at_call_pc]
  · rw [scalar_capture_link]
    change s.pc+48+16 = s.pc+64
    bv_omega
  · rw [scalar_capture_base]
    exact nowrap

#print axioms scalar_lookahead_pc
end SDscan.Split.InlineIdent.ScalarHelper
