import SDscan.Split.InlineIdent.ScalarHelper.Params
import SDscan.Split.InlineIdent.Scalar.RegisterFrame

/-! [observed] The inlined caller reloads its saved words, then the byte result.
-- @ref LLP 0002.003#34-producers — retain caller values without equating dead private results.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarReloadCode : List Instr := (sourceCode.toList.drop 34).take 4

theorem scalar_reload_parts : scalarReloadCode = Recipe.restoreSlots scalarRestores++
    [.memory true .x 13 6 (.offset 0x8f0)] := by decide +kernel

theorem scalar_restores_base (s : Arm64.State) :
    (Lower.execList (Recipe.restoreSlots scalarRestores) s).x 6 = s.x 6 := by
  exact Recipe.restoreSlots_other scalarRestores s 6 (by decide +kernel)

theorem scalar_load_result (s : Arm64.State) :
    (Arm64.exec (.memory true .x 13 6 (.offset 0x8f0)) s).x 13 = s.mem.readLE (s.x 6+0x8f0) 8 := by
  simp [Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.readX,Arm64.State.writeX,show (13 : Fin 31).val = 13 from rfl]

theorem scalar_reload_byte (s : Arm64.State) :
    (Lower.execList scalarReloadCode s).x 13 = s.mem.readLE (s.x 6+0x8f0) 8 := by
  rw [scalar_reload_parts,Lower.execList_append]
  change (Arm64.exec (.memory true .x 13 6 (.offset 0x8f0)) (Lower.execList (Recipe.restoreSlots scalarRestores) s)).x 13 = _
  rw [scalar_load_result,Recipe.restoreSlots_mem,scalar_restores_base]

theorem scalar_reload_value (s : Arm64.State) (slot : Recipe.RegisterSlot) (member : slot ∈ scalarRestores) :
    (Lower.execList scalarReloadCode s).x slot.1 = s.mem.readLE (s.x 6+BitVec.ofNat 64 slot.2) 8 := by
  have notThirteen : slot.1 ≠ 13 := by
    have checked : ∀ slot ∈ scalarRestores, slot.1 ≠ 13 := by decide +kernel
    exact checked slot member
  rw [scalar_reload_parts,Lower.execList_append]
  have frame := scalar_frame_list [13] [.memory true .x 13 6 (.offset 0x8f0)]
    (by decide +kernel) (Lower.execList (Recipe.restoreSlots scalarRestores) s) slot.1
    (by intro present; exact notThirteen (Fin.ext (by change slot.1.val = 13; simpa using present)))
  rw [frame]
  exact scalar_restored_value s slot member

theorem scalar_param_gp (s : Arm64.State) (r : Fin 31) (r0 : r.val ≠ 0) (r30 : r.val ≠ 30) :
    (Lower.execList scalarParamCode s).x r = s.x r := by
  have checked : scalarParamCode.all (scalarFrameCheck [0,30]) = true := by decide +kernel
  exact scalar_frame_list [0,30] scalarParamCode (List.all_eq_true.mp checked) s r (by simp [r0,r30])

#print axioms scalar_reload_byte
#print axioms scalar_reload_value
end SDscan.Split.InlineIdent.ScalarHelper
