import S6.LexSpans.AttrBodyJoint

/-!
[inferred] The actual successful-line clear range restores j and preserves
all other source locals, while every byte and init bit follows the IR path.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired full structural clear range.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem attr_loop_source_joint (view : RootView a c scope state count)
    (stack : IndentStack a c a.scratch count paid) (inputs : Inputs c (attrRange.inputs 0 0 count)) :
    ∃ t final, Checked lexerS3 a attrLoop c .normal [] t ∧
      Path a {c with todo := .stmt attrLoop::c.todo} t ∧
      RootView a t final state count ∧ IndentStack a t a.scratch count paid ∧ Keeps keep c t ∧
      ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "count") clearLevelSource] scope .normal final ∧ CopyRest scope final := by
  let readonly := keep ++ ["$rangeStart304","$rangeEnd305","$rangeCursor306"]
  let entered := {c with todo := .loopHead attrRange.prep attrRange.cond attrRange.ann attrRange.body none::c.todo}
  let old := (scope.context.locals.find? (·.1 == "j")).map Prod.snd
  let inv := fun d sc i => AttrPair a state count paid d sc i ∧ CopyRest scope sc ∧ Keeps keep c d
  have initial : inv entered scope 0 := ⟨⟨view.with_todo,stack,inputs⟩,CopyRest.refl,Keeps.refl _ _⟩
  obtain ⟨t,middle,path,todo,pair,sourceRange⟩ := range_loop_joint a attrRange 0 count stack.2.1
    "j" clearLevelSource old readonly (by decide) (by simp [readonly,LaserFragment.fn_935,paramNames,keep]) inv
    (fun c sc i pair => pair.1.view.ir.2.1) (fun c sc i pair => pair.1.inputs)
    (fun c t sc i pair path effect => by
      refine ⟨attr_pair_local pair.1 path effect,pair.2.1,?_⟩
      intro name member
      have same : t.frame.read t.state name = c.frame.read c.state name := by
        rw [path.effect.1]
        exact effect.2.2.2.2.2 name (List.mem_append_left _ member)
      exact same.trans (pair.2.2 name member))
    (fun c sc i rest rank pair inside index todo => by
      obtain ⟨t,final,path,todo,nextPair,body,roots,keeps⟩ := attr_pair_body pair.1 inside index todo
      exact ⟨t,final,path,todo,⟨nextPair,pair.2.1.trans roots,pair.2.2.trans keeps⟩,body⟩)
    entered scope 0 none c.todo initial (Nat.le_refl _) (Nat.zero_le _) (Or.inl rfl) rfl
  have entryPath : Path a {c with todo := .stmt attrLoop::c.todo} entered :=
    Split.Path.todoStep a (Split.live_todo view.ir.2.1 _) rfl
  have whole := entryPath.trans path
  have checked : Checked lexerS3 a attrLoop c .normal [] t :=
    ⟨whole.count,.normal whole.steps todo whole.effect.2.1,whole.safe,whole.immutable⟩
  let final := restoreScope middle "j" old
  have restored : S6.ScanLine.LocalEffect ["j"] middle final := restore_scope_effect
  have finalView := pair.1.view.local restored (by decide) (by decide) (by decide) (by
    intro name member; simp [parameterNames] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp)
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "count") clearLevelSource] scope .normal final :=
    Prefix.forRange (ExprPath.num (k := .size) (n := 0) (by decide)) (ExprPath.var view.countRead)
      (by decide) (by have := stack.2.1; omega) sourceRange
  exact ⟨t,final,checked,whole,finalView,pair.1.stack,pair.2.2,sourcePath,pair.2.1.trans (CopyRest.local restored)⟩

#print axioms attr_loop_source_joint
end S6.LexSpans
