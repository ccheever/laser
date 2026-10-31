import SDscan.Split.InlineIdent.ScalarHelper.Lookahead

/-! [inferred] The helper restores its saved cursor, limit and caller word.
-- @ref LLP 0002.003#34-producers — reuse ordinary private-word framing for the real bounded-byte call.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_capture_saved (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (slot : Recipe.RegisterSlot) (member : slot ∈ scalarRestores) :
    (Lower.execList scalarLookCapture s).mem.readLE (s.x 6+BitVec.ofNat 64 slot.2) 8 = s.x slot.1 := by
  rw [scalarLookCapture,Lower.execList_append]
  have saved : slot ∈ scalarSlots := by
    have checked : ∀ slot ∈ scalarRestores, slot ∈ scalarSlots := by decide +kernel
    exact checked slot member
  have checked : ∀ slot ∈ scalarRestores, scalarParamCode.all (scalarWordCheck slot.2) = true := by decide +kernel
  have frame := scalar_word_frame slot.2 scalarParamCode (Lower.execList (Recipe.saveSlots scalarSlots) s)
    (List.all_eq_true.mp (checked slot member)) (s.x 6) (Recipe.saveSlots_x _ _ _) nowrap
  exact frame.trans (scalar_saved_value s nowrap slot saved)

theorem scalar_lookahead_restored (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (slot : Recipe.RegisterSlot) (member : slot ∈ scalarRestores) :
    (Lower.execList scalarLookahead s).x slot.1 = s.x slot.1 := by
  rw [scalarLookahead,Lower.execList_append,Lower.execList_append,scalar_reload_value _ slot member,
    scalar_at_call_base,scalar_capture_base]
  have checked : ∀ slot ∈ scalarRestores, scalarAtCall.all (scalarWordCheck slot.2) = true := by decide +kernel
  have frame := scalar_word_frame slot.2 scalarAtCall (Lower.execList scalarLookCapture s)
    (List.all_eq_true.mp (checked slot member)) (s.x 6) (scalar_capture_base s) nowrap
  exact frame.trans (scalar_capture_saved s nowrap slot member)

def scalarLookWritten : List Nat := [0,1,12,13,30]++scalarRestores.map (fun slot => slot.1.val)

theorem scalar_lookahead_gp (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (r : Fin 31) (r0 : r.val ≠ 0) (r1 : r.val ≠ 1) (r12 : r.val ≠ 12) (r13 : r.val ≠ 13) (r30 : r.val ≠ 30) :
    (Lower.execList scalarLookahead s).x r = s.x r := by
  by_cases saved : ∃ slot ∈ scalarRestores, slot.1 = r
  · obtain ⟨slot,member,equal⟩ := saved
    rw [←equal]
    exact scalar_lookahead_restored s nowrap slot member
  · have absent : r.val ∉ scalarLookWritten := by
      intro member
      rcases List.mem_append.mp member with special | restored
      · simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at special
        rcases special with equal|equal|equal|equal|equal <;> contradiction
      · obtain ⟨slot,member,equal⟩ := List.mem_map.mp restored
        exact saved ⟨slot,member,Fin.ext equal⟩
    have checked : scalarLookahead.all (scalarFrameCheck scalarLookWritten) = true := by decide +kernel
    exact scalar_frame_list scalarLookWritten scalarLookahead (List.all_eq_true.mp checked) s r absent

#print axioms scalar_lookahead_gp
end SDscan.Split.InlineIdent.ScalarHelper
