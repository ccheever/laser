import S6.LexSpans.RestorePair

/-!
[inferred] The actual saved count captures the restore range. The paired
induction initializes each live record and restores the previous j binding.
-- @ref LLP 0002.003.001#8-the-s6-pilot — full paired refusal restoration range.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
open Hoare
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem restore_loop_source_joint (ready : Ready a c state l.header.count depth l.next code bad)
    (source : LineSource a c scope l state l.header.count depth code bad)
    (inputs : Inputs c (loopEnv a state l.header.count depth l.next code bad 0)) :
    ∃ t final, Checked lexerS3 a copyLoop c .normal [] t ∧ Path a {c with todo := .stmt copyLoop::c.todo} t ∧
      Ready a t state l.header.count depth l.next code bad ∧ IndentStack a t a.scratch l.header.count state.base ∧
      LineSource a t final l state l.header.count depth code bad ∧
      ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "count") restoreBodySource] scope .normal final ∧ CopyRest scope final := by
  let entered := {c with todo := .loopHead restoreRangeCode.prep restoreRangeCode.cond restoreRangeCode.ann restoreRangeCode.body none::c.todo}
  let old := (scope.context.locals.find? (·.1 == "j")).map Prod.snd
  let inv := fun d sc i => RestorePair a l state depth code bad d sc i ∧ CopyRest scope sc
  have initial : inv entered scope 0 :=
    ⟨⟨⟨ready.todo _,by intro j hj; omega,by intro j hj; omega⟩,source.with_todo,inputs⟩,CopyRest.refl⟩
  obtain ⟨t,middle,path,todo,pair,sourceRange⟩ := range_loop_joint a restoreRangeCode 0 l.header.count ready.saved.2.1
    "j" restoreBodySource old restoreProtected (by decide)
    (by simp [restoreProtected,RootSplit.Structural.keep,LaserFragment.fn_935,paramNames]) inv
    (fun c sc i pair => pair.1.inv.ready.live)
    (fun c sc i pair => by intro nv member; exact pair.1.inputs nv (List.mem_append_left _ member))
    (fun c t sc i pair path effect => ⟨restore_pair_local pair.1 path effect,pair.2⟩)
    (fun c sc i rest rank pair inside index todo => by
      obtain ⟨t,final,path,todo,nextPair,body,roots⟩ := restore_pair_body pair.1 inside index todo
      exact ⟨t,final,path,todo,⟨nextPair,pair.2.trans roots⟩,body⟩)
    entered scope 0 none c.todo initial (Nat.le_refl _) (Nat.zero_le _) (Or.inl rfl) rfl
  have entryPath : Path a {c with todo := .stmt copyLoop::c.todo} entered :=
    Split.Path.todoStep a (Split.live_todo ready.live _) rfl
  have whole := entryPath.trans path
  have checked : Checked lexerS3 a copyLoop c .normal [] t :=
    ⟨whole.count,.normal whole.steps todo whole.effect.2.1,whole.safe,whole.immutable⟩
  let final := restoreScope middle "j" old
  have restored : S6.ScanLine.LocalEffect ["j"] middle final := restore_scope_effect
  have finalSource := pair.1.source.aux restored
  have stack := stack_transport pair.1.inv.ready.saved pair.1.inv.prefixLevels pair.1.inv.copied
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "count") restoreBodySource] scope .normal final :=
    Prefix.forRange (ExprPath.num (k := .size) (n := 0) (by decide)) (ExprPath.var source.view.countRead)
      (by decide) (by have := ready.saved.2.1; omega) sourceRange
  exact ⟨t,final,checked,whole,pair.1.inv.ready,stack,finalSource,sourcePath,pair.2.trans (CopyRest.local restored)⟩

#print axioms restore_loop_source_joint
end S6.LexSpans
