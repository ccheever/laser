import S6.LexSpans.CopyBodyPair

/-!
[inferred] The captured count drives the shared range bridge, which returns the
actual restored j local. The result owns both complete initialized Level stacks
and the all-address source heap agreement used by indentation and recovery.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete root snapshot-copy range.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem copy_loop_joint (view : RootView a c source current count)
    (stack : IndentStack a c a.scratch count current.base)
    (inputs : Inputs c (RootSplit.Snapshot.copyHeaderEnv 0 count)) :
    ∃ t final, Checked lexerS3 a RootSplit.Snapshot.copyLoop c .normal [] t ∧
      RootSplit.Path a {c with todo := .stmt RootSplit.Snapshot.copyLoop::c.todo} t ∧
      RootView a t final current count ∧
      IndentStack a t a.scratch count current.base ∧ IndentStack a t (savedBase a) count current.base ∧
      ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "count") copyBodySource]
        source .normal final ∧ RootRest source final ∧ CopyRest source final ∧ RootSplit.Structural.Keeps RootSplit.Structural.keep c t := by
  let entered := {c with todo := .loopHead copyRange.prep copyRange.cond copyRange.ann copyRange.body none::c.todo}
  let old := (source.context.locals.find? (·.1 == "j")).map Prod.snd
  let inv := fun d s i => CopyPair a current count d s i ∧ CopyRest source s ∧ RootSplit.Structural.Keeps RootSplit.Structural.keep c d
  have initial : inv entered source 0 :=
    ⟨⟨view.with_todo,stack,⟨by intro i hi; omega,by intro i hi; omega⟩,inputs⟩,CopyRest.refl,RootSplit.Structural.Keeps.refl _ _⟩
  obtain ⟨t,middle,path,todo,pair,sourceRange⟩ := range_loop_joint a copyRange 0 count stack.2.1
    "j" copyBodySource old copyProtected (by decide) (by simp [copyProtected,RootSplit.Structural.keep,LaserFragment.fn_935,paramNames])
    inv (fun c s i pair => pair.1.view.ir.2.1) (fun c s i pair => pair.1.inputs)
    (fun c t s i pair path effect => by
      refine ⟨copy_pair_local pair.1 path effect,pair.2.1,?_⟩
      intro name member
      have same : t.frame.read t.state name = c.frame.read c.state name := by
        rw [path.effect.1]
        exact effect.2.2.2.2.2 name (List.mem_append_left _ member)
      exact same.trans (pair.2.2 name member))
    (fun c s i rest rank pair inside index todo => by
      obtain ⟨t,final,path,todo,nextPair,body,roots,keeps⟩ := copy_pair_body pair.1 inside stack.2.1 index todo
      exact ⟨t,final,path,todo,⟨nextPair,pair.2.1.trans roots,pair.2.2.trans keeps⟩,body⟩)
    entered source 0 none c.todo initial (Nat.le_refl _) (Nat.zero_le _) (Or.inl rfl) rfl
  have enter : step lexerS3 {c with todo := .stmt RootSplit.Snapshot.copyLoop::c.todo} = .next entered := rfl
  have entryPath : RootSplit.Path a {c with todo := .stmt RootSplit.Snapshot.copyLoop::c.todo} entered :=
    Split.Path.todoStep a (Split.live_todo view.ir.2.1 _) enter
  have whole := entryPath.trans path
  have checked : Checked lexerS3 a RootSplit.Snapshot.copyLoop c .normal [] t :=
    ⟨whole.count,.normal whole.steps todo whole.effect.2.1,whole.safe,whole.immutable⟩
  let final := restoreScope middle "j" old
  have restored : S6.ScanLine.LocalEffect ["j"] middle final := restore_scope_effect
  have finalView := pair.1.view.local restored (by decide) (by decide) (by decide) (by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "count") copyBodySource]
      source .normal final :=
    Prefix.forRange (ExprPath.num (k := .size) (n := 0) (by decide)) (ExprPath.var view.countRead)
      (by decide) (by have := stack.2.1; omega) sourceRange
  exact ⟨t,final,checked,whole,finalView,pair.1.stack,
    RootSplit.Snapshot.saved_stack_of_copied pair.1.stack pair.1.copied.1 pair.1.copied.2,sourcePath,(pair.2.1.trans (CopyRest.local restored)).root,pair.2.1.trans (CopyRest.local restored),pair.2.2⟩

#print axioms copy_loop_joint
end S6.LexSpans
