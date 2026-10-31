import SDscan.Split.HelperIdent.ScalarLocated

/-! [inferred] All scalar body instructions and the unchanged byte-at callee
write only separate private homes and preserve descriptor/return homes.
-- @ref LLP 0002.003#34-producers — check small literal regions independently of execution states.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

def scalarAllowed (i : Instr) : Bool := ((sourceCode.toList.drop 4)++atCode.toList).any (fun other => decide (i = other))

theorem scalar_allowed_frame :
    ∀ i, scalarAllowed i = true → frameOnly i = true ∧
      slotKeeps 8424 i = true ∧ slotKeeps 8432 i = true ∧ slotKeeps 8960 i = true := by
  have checked : ((sourceCode.toList.drop 4)++atCode.toList).all (fun i =>
      frameOnly i && slotKeeps 8424 i && slotKeeps 8432 i && slotKeeps 8960 i) = true := by decide +kernel
  intro i member
  simp only [scalarAllowed,List.any_eq_true,decide_eq_true_eq] at member
  obtain ⟨other,found,equal⟩ := member
  subst other
  have result := List.all_eq_true.mp checked i found
  simp only [Bool.and_eq_true] at result
  exact ⟨result.1.1.1,result.1.1.2,result.1.2,result.2⟩

theorem scalar_main_allowed : scalarGuard.all scalarAllowed = true ∧ scalarLoad.all scalarAllowed = true ∧
    scalarClassify.all scalarAllowed = true ∧ scalarHyphen.all scalarAllowed = true ∧
    scalarIncrement.all scalarAllowed = true ∧ [one_target_instruction% 1884].all scalarAllowed = true := by decide +kernel

theorem scalar_look_allowed (s : Arm64.State) : (scalarLookCode s).all scalarAllowed = true := by
  unfold scalarLookCode
  cases atInside (scalarAtEntry s) <;> decide +kernel

theorem scalar_alpha_allowed : ∀ band : Fin 9,
    (SShape.Split.Values.MacroPaths.instructions (Alpha.helperPlan band.val)).all scalarAllowed = true := by decide +kernel

theorem scalar_frame_only (code : List Instr) (allowed : code.all scalarAllowed = true) : code.all frameOnly = true := by
  apply List.all_eq_true.mpr
  intro i member
  exact (scalar_allowed_frame i (List.all_eq_true.mp allowed i member)).1

theorem source_reserved (code : List Instr) (s : FragmentV1Machine.State) (located : Word.Located SShape.shapedImage code s) :
    ∀ i ∈ code, ReservedInstruction i := by
  intro i member
  exact SShape.shaped_placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member SShape.shapedImage code s located i member)

#print axioms scalar_allowed_frame
end SDscan.Split.HelperIdent
