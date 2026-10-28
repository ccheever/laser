import S6.LexSpans.DedentBodyJoint

/-!
[inferred] The actual captured popped bound drives both dedent loops. Credit
is consumed only by successful unsuppressed emits, at the actual source call.
-- @ref LLP 0002.003.001#8-the-s6-pilot — full paired dedent emission range.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem dedent_loop_source_joint (helpers : Joint.HelpersReady)
    (ctx : LineContext a c l s count depth) (source : LineSource a c scope l s count depth code bad)
    (stack : IndentStack a c a.scratch count l.pos) (held : Inputs c (indentHeld indent))
    (rangeInputs : Inputs c (dedentRange.inputs 0 0 popped))
    (poppedRead : machineRead scope.context scope.loans "popped" = .ok (Val.nat .size popped))
    (credit : Credit a s.ntok popped) (limit : popped ≤ 5793)
    (todo : c.todo = .stmt dedentLoop::rest) :
    ∃ t final, Path a c t ∧ t.todo = rest ∧
      LineContext a t l (emittedBy s popped) count depth ∧
      LineSource a t final l (emittedBy s popped) count depth code bad ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld indent) ∧
      ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "popped") dedentSourceBody] scope .normal final := by
  let readonly := dedentProtected ++ ["$rangeCursor243"]
  let inv := fun d sc i => LineContext a d l (emittedBy s i) count depth ∧
    LineSource a d sc l (emittedBy s i) count depth code bad ∧
    IndentStack a d a.scratch count l.pos ∧ Inputs d (indentHeld indent) ∧
    Inputs d (dedentRange.inputs 0 i popped) ∧ Credit a (emittedBy s i).ntok (popped-i)
  have localInv : ∀ c t sc i, inv c sc i → Path a c t → Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state → inv t sc i := by
    intro before after sc i pair path effect
    rcases pair with ⟨ctx,source,stack,held,range,credit⟩
    exact ⟨ctx.read_same path (ReadEffect.localUpdate effect)
        (by simp [readonly,dedentProtected,tabProtected,LexState.values,LexState.names])
        (by simp [readonly,carryNames,dedentProtected,tabProtected]),
      source.read path.effect.1 path.effect.2.1 (RootPhysical.restrict_read_effect (ReadEffect.localUpdate effect)
        (by simp [RootPhysical.keep,readonly,dedentProtected,tabProtected,LexState.names])),
      read_stack_move (ReadEffect.localUpdate effect) stack,
      local_inputs effect path.effect.1 held (by simp [readonly,indentHeld,dedentProtected]),
      local_inputs effect path.effect.1 range (by simp [readonly,dedentRange,RootRangeCode.inputs,dedentProtected]),credit⟩
  have body : ∀ before sc i rest rank, inv before sc i → i < popped → Inputs before [(dedentRange.index,u64 i)] →
      before.todo = .stmt dedentRange.body::.loopNext dedentRange.prep dedentRange.cond dedentRange.ann dedentRange.body [rank]::rest →
      ∃ t final, Path a before t ∧ t.todo = .loopNext dedentRange.prep dedentRange.cond dedentRange.ann dedentRange.body [rank]::rest ∧
      inv t final (i+1) ∧ BodyPath fullLayouts fullProgram dedentSourceBody (put sc "j" (Val.nat .size i)) .normal final := by
    intro before sc i rest rank pair more index todo
    obtain ⟨t,final,path,todo,ctx,source,stack,held,range,credit,sourcePath⟩ := dedent_body_source_joint helpers
      pair.1 pair.2.1 pair.2.2.1 pair.2.2.2.1 pair.2.2.2.2.1 pair.2.2.2.2.2 more limit todo
    have eqState : RootSplit.Structural.emitted (emittedBy s i) = emittedBy s (i+1) := emittedBy_succ s i
    have finalInv : inv t final (i+1) := by
      dsimp only [inv]
      rw [←eqState]
      exact ⟨ctx,source,stack,held,range,credit⟩
    exact ⟨t,final,path,todo,finalInv,sourcePath⟩
  let entered := {c with todo := .loopHead dedentRange.prep dedentRange.cond dedentRange.ann dedentRange.body none::rest}
  have startPath : Path a c entered := Split.Path.todoStep a ctx.current.2.1 (by
    change step lexerS3 c = .next entered
    simp only [step,perform,todo,←dedent_range_shape,RangeCode.loop,performStmt,Pure.pure,Except.pure]
    rfl)
  have initial : inv c scope 0 := by
    simp only [inv,emittedBy_zero,Nat.sub_zero]
    exact ⟨ctx,source,stack,held,rangeInputs,credit⟩
  let old := (scope.context.locals.find? (·.1 == "j")).map Prod.snd
  obtain ⟨t,middle,path,todo,after,sourceRange⟩ := range_loop_joint a dedentRange 0 popped limit "j" dedentSourceBody old readonly
    (by simp [readonly,dedentRange,dedentProtected,tabProtected,LexState.names])
    (by simp [readonly,LaserFragment.fn_935,paramNames,dedentProtected,tabProtected]) inv
    (fun c sc i pair => pair.1.current.2.1) (fun c sc i pair => pair.2.2.2.2.1) localInv body
    entered scope 0 none rest (localInv c entered scope 0 initial startPath (Hoare.CoreRules.LocalEffect.refl _ _ _))
    (Nat.le_refl _) (Nat.zero_le _) (Or.inl rfl) rfl
  let final := restoreScope middle "j" old
  have finalSource := after.2.1.aux (final := final) restore_scope_effect
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "popped") dedentSourceBody] scope .normal final :=
    Prefix.forRange (ExprPath.num (k := .size) (n := 0) (by decide)) (ExprPath.var poppedRead) (by decide) (by omega) sourceRange
  exact ⟨t,final,startPath.trans path,todo,after.1,finalSource,after.2.2.1,after.2.2.2.1,sourcePath⟩

#print axioms dedent_loop_source_joint
end S6.LexSpans
