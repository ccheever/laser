import SDscan.Split.InlineIdent.Replay.PrivateFrame
import SDscan.Split.InlineIdent.Scalar.Loop
import SDscan.Split.InlineIdent.ScalarHelper.Loop

/-! [observed] Every scalar scan store is one of its finite proposed dirty homes.
-- @ref LLP 0002.003#34-producers — validate physical scalar words before applying memory framing.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_inline_stores_checked :
    (((List.range 86).map (3360+·) ++ (List.range 15).map (1267+·)).map scalarGet).all
      (replayPrivateStoreCheck replayData.inlineHomes) = true := by decide +kernel

theorem replay_helper_stores_checked :
    (((List.range 57).map (1832+·) ++ (List.range 15).map (1267+·)).map ScalarHelper.scalarGet).all
      (replayPrivateStoreCheck replayData.helperHomes) = true := by decide +kernel

theorem replay_inline_scalar_stores (indices : List Nat) (checked : scalarScanPathCheck indices = true) :
    ∀ instruction ∈ indices.map scalarGet,
      replayPrivateStoreCheck replayData.inlineHomes instruction = true := by
  have ranges := ((Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).1).1)
  have inside := (Bool.and_eq_true_iff.mp ranges).1
  intro instruction member
  obtain ⟨index,indexMember,rfl⟩ := List.mem_map.mp member
  have range := of_decide_eq_true (List.all_eq_true.mp inside index indexMember)
  apply List.all_eq_true.mp replay_inline_stores_checked
  apply List.mem_map.mpr
  refine ⟨index,?_,rfl⟩
  rcases range with left | right
  · exact List.mem_append_left _ (List.mem_map.mpr ⟨index-3360,List.mem_range.mpr (by omega),by omega⟩)
  · exact List.mem_append_right _ (List.mem_map.mpr ⟨index-1267,List.mem_range.mpr (by omega),by omega⟩)

theorem replay_helper_scalar_stores (indices : List Nat) (checked : ScalarHelper.scalarScanPathCheck indices = true) :
    ∀ instruction ∈ indices.map ScalarHelper.scalarGet,
      replayPrivateStoreCheck replayData.helperHomes instruction = true := by
  have ranges := ((Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).1).1)
  have inside := (Bool.and_eq_true_iff.mp ranges).1
  intro instruction member
  obtain ⟨index,indexMember,rfl⟩ := List.mem_map.mp member
  have range := of_decide_eq_true (List.all_eq_true.mp inside index indexMember)
  apply List.all_eq_true.mp replay_helper_stores_checked
  apply List.mem_map.mpr
  refine ⟨index,?_,rfl⟩
  rcases range with left | right
  · exact List.mem_append_left _ (List.mem_map.mpr ⟨index-1832,List.mem_range.mpr (by omega),by omega⟩)
  · exact List.mem_append_right _ (List.mem_map.mpr ⟨index-1267,List.mem_range.mpr (by omega),by omega⟩)

#print axioms replay_inline_scalar_stores
#print axioms replay_helper_scalar_stores
end SDscan.Split.InlineIdent
