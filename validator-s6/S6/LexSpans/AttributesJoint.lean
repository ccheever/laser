import S6.LexSpans.AttrCondition

/-!
[inferred] The complete first/second conditional either preserves the actual
Scope or performs the real initialized attribute-clear range.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired successful-line classification and clearing.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem attributes_source_joint (view : RootView a c scope state count)
    (stack : IndentStack a c a.scratch count paid) :
    ∃ t final, Checked lexerS3 a attributes c .normal [] t ∧ Effect LaserFragment.fn_935 c t (rootWrites a) ∧
      Keeps keep c t ∧ RootView a t final state count ∧ IndentStack a t a.scratch count paid ∧
      ScanLine.Prefix fullLayouts fullProgram [attrStatementSource] scope .normal final ∧ CopyRest scope final := by
  have firstBound : state.first < 2^32 := by have := view.ir.2.2.2.1.2.2.2.2.2.2.1; omega
  have secondBound : state.second < 2^32 := by have := view.ir.2.2.2.1.2.2.2.2.2.2.2; omega
  have start : Inputs c [("s@5117.first",u32 state.first),("s@5117.second",u32 state.second)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl <;> exact view.ir.2.2.2.2.1 _ (by simp [LexState.values])
  obtain ⟨env,run,test⟩ := attr_condition_exact state.first state.second firstBound secondBound
  let d := {c with todo := .branch attrCond attrYes .skip::c.todo}
  obtain ⟨m,hp,live,effect,agree,keeps⟩ := pure_checked a attrPrep d keep (Split.live_todo view.ir.2.1 _) keep_params start run
  have realTest : evalBool m.frame m.state attrCond = .ok (decide (state.first≠1 ∨ state.second≠33)) := by
    unfold evalBool
    rw [Symbolic.eval_sound agree (Symbolic.noLengths_sound _ _) attrCond _ test]
    rfl
  let next := {m with todo := c.todo}
  have viewNext := ((view.with_todo (todo := d.todo)).scalar_ir hp effect keeps).with_todo (todo := c.todo)
  have stackNext := stack_after_attrs view.ir.1 (effect.weaken (fun _ h => False.elim h)) stack
  have branch : ∃ t final, Checked lexerS3 a (if decide (state.first≠1 ∨ state.second≠33) then attrYes else .skip) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (rootWrites a) ∧ Keeps keep next t ∧
      RootView a t final state count ∧ IndentStack a t a.scratch count paid ∧
      ScanLine.Prefix fullLayouts fullProgram (if decide (state.first≠1 ∨ state.second≠33) then
        [.forRange "j" (.num .size 0) (.var "count") clearLevelSource] else []) scope .normal final ∧ CopyRest scope final := by
    by_cases clearing : state.first≠1 ∨ state.second≠33
    · simpa only [clearing,decide_true,↓reduceIte] using attr_yes_source_joint viewNext stackNext
    · refine ⟨next,scope,?_,Split.effect_refl (Split.live_todo live _),Keeps.refl _ _,viewNext,stackNext,?_,CopyRest.refl⟩
      · simpa only [clearing,decide_false,Bool.false_eq_true,↓reduceIte] using checked_skip lexerS3 a next
      · simpa only [clearing,decide_false,Bool.false_eq_true,↓reduceIte] using (ScanLine.Prefix.nil : ScanLine.Prefix fullLayouts fullProgram [] scope .normal scope)
  obtain ⟨t,final,hb,branchEffect,branchKeeps,afterView,afterStack,sourceBranch,roots⟩ := branch
  have checked : Checked lexerS3 a attributes c .normal [] t := by
    rw [attributes_shape]
    exact checked_ite attrCond hp realTest hb
  exact ⟨t,final,checked,(effect.weaken (fun _ h => False.elim h)).trans branchEffect,keeps.trans branchKeeps,afterView,afterStack,
    ScanLine.Prefix.branch (attr_condition_source view) (by simpa only [List.append_nil] using sourceBranch),roots⟩

#print axioms attributes_source_joint
end S6.LexSpans
