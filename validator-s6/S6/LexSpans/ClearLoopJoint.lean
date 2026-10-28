import S6.LexSpans.ClearBodyJoint

/-!
[inferred] The actual count bound drives attribute clearing at the real
source range entry, preserving both stacks and every heap observation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — full paired attribute-clear range.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem clear_loop_source_joint (ctx : LineContext a c l s count depth) (source : LineSource a c scope l s count depth code bad)
    (stack : IndentStack a c a.scratch count l.pos) (held : Inputs c (indentHeld indent))
    (rangeInputs : Inputs c (clearRangeCodeJoint.inputs 0 0 count))
    (todo : c.todo = .stmt clearLoop::rest) :
    ∃ t final, Path a c t ∧ t.todo = rest ∧
      LineContext a t l (s) count depth ∧
      LineSource a t final l (s) count depth code bad ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld indent) ∧
      ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "count") clearLevelSource] scope .normal final := by
  let readonly := clearProtected ++ ["$rangeCursor250"]
  let inv := fun d sc i => LineContext a d l (s) count depth ∧
    LineSource a d sc l (s) count depth code bad ∧
    IndentStack a d a.scratch count l.pos ∧ Inputs d (indentHeld indent) ∧
    Inputs d (clearRangeCodeJoint.inputs 0 i count)
  have localInv : ∀ c t sc i, inv c sc i → Path a c t → Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state → inv t sc i := by
    intro before after sc i pair path effect
    rcases pair with ⟨ctx,source,stack,held,range⟩
    exact ⟨ctx.read_same path (ReadEffect.localUpdate effect)
        (by simp [readonly,clearProtected,tabProtected,LexState.values,LexState.names])
        (by simp [readonly,carryNames,clearProtected,tabProtected]),
      source.read path.effect.1 path.effect.2.1 (RootPhysical.restrict_read_effect (ReadEffect.localUpdate effect)
        (by simp [RootPhysical.keep,readonly,clearProtected,tabProtected,LexState.names])),
      read_stack_move (ReadEffect.localUpdate effect) stack,
      local_inputs effect path.effect.1 held (by simp [readonly,indentHeld,clearProtected]),
      local_inputs effect path.effect.1 range (by simp [readonly,clearRangeCodeJoint,RootRangeCode.inputs,clearProtected] )⟩
  have body : ∀ before sc i rest rank, inv before sc i → i < count → Inputs before [(clearRangeCodeJoint.index,u64 i)] →
      before.todo = .stmt clearRangeCodeJoint.body::.loopNext clearRangeCodeJoint.prep clearRangeCodeJoint.cond clearRangeCodeJoint.ann clearRangeCodeJoint.body [rank]::rest →
      ∃ t final, Path a before t ∧ t.todo = .loopNext clearRangeCodeJoint.prep clearRangeCodeJoint.cond clearRangeCodeJoint.ann clearRangeCodeJoint.body [rank]::rest ∧
      inv t final (i+1) ∧ BodyPath fullLayouts fullProgram clearLevelSource (put sc "j" (Val.nat .size i)) .normal final := by
    intro before sc i rest rank pair more index todo
    obtain ⟨t,final,path,todo,ctx,source,stack,held,range,sourcePath⟩ := clear_body_source_joint
      pair.1 pair.2.1 pair.2.2.1 pair.2.2.2.1 pair.2.2.2.2 index more todo
    exact ⟨t,final,path,todo,⟨ctx,source,stack,held,range⟩,sourcePath⟩
  let entered := {c with todo := .loopHead clearRangeCodeJoint.prep clearRangeCodeJoint.cond clearRangeCodeJoint.ann clearRangeCodeJoint.body none::rest}
  have startPath : Path a c entered := Split.Path.todoStep a ctx.current.2.1 (by
    change step lexerS3 c = .next entered
    simp only [step,perform,todo,←clear_range_shape,RangeCode.loop,performStmt,Pure.pure,Except.pure]
    rfl)
  have initial : inv c scope 0 := by
    exact ⟨ctx,source,stack,held,rangeInputs⟩
  let old := (scope.context.locals.find? (·.1 == "j")).map Prod.snd
  obtain ⟨t,middle,path,todo,after,sourceRange⟩ := range_loop_joint a clearRangeCodeJoint 0 count stack.2.1 "j" clearLevelSource old readonly
    (by simp [readonly,clearRangeCodeJoint,clearProtected,tabProtected,LexState.names])
    (by simp [readonly,LaserFragment.fn_935,paramNames,clearProtected,tabProtected]) inv
    (fun c sc i pair => pair.1.current.2.1) (fun c sc i pair => pair.2.2.2.2) localInv body
    entered scope 0 none rest (localInv c entered scope 0 initial startPath (Hoare.CoreRules.LocalEffect.refl _ _ _))
    (Nat.le_refl _) (Nat.zero_le _) (Or.inl rfl) rfl
  let final := restoreScope middle "j" old
  have finalSource := after.2.1.aux (final := final) restore_scope_effect
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "count") clearLevelSource] scope .normal final :=
    Prefix.forRange (ExprPath.num (k := .size) (n := 0) (by decide)) (ExprPath.var source.view.countRead) (by decide) (by have := stack.2.1; omega) sourceRange
  exact ⟨t,final,startPath.trans path,todo,after.1,finalSource,after.2.2.1,after.2.2.2.1,sourcePath⟩

#print axioms clear_loop_source_joint
end S6.LexSpans
