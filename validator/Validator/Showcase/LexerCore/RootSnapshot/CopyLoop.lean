import Validator.Showcase.LexerCore.RootSnapshot.CopyBody

/-! [inferred] The copy loop initializes a finite saved prefix and preserves charge.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — well-founded charged snapshot copying.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

abbrev CopyPath (a : EntryInput) := Split.Path a LaserFragment.fn_935 (SavedWrites a) []

theorem copy_loop_path (a : EntryInput) (count paid : Nat) (cap : count ≤ 5793) :
    ∀ remaining (c : Config) (i : Nat) (previous : Option (List Nat)), count-i = remaining →
      i ≤ count → LiveFrame LaserFragment.fn_935 c → RootBuffers a c →
      Inputs c (copyHeaderEnv i count) → IndentStack a c a.scratch count paid → CopiedPrefix a c i →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      ∃ t, CopyPath a {c with todo := .loopHead copyPrep copyCond copyAnn copyBody previous :: c.todo} t ∧
        Keeps keep c t ∧ t.todo = c.todo ∧ IndentStack a t a.scratch count paid ∧ CopiedPrefix a t count := by
  intro remaining
  induction remaining using Nat.strongRecOn with
  | ind remaining ih =>
    intro c i previous rankEq bound live buffers inputs stack copied decrease
    let entered := {c with todo := .loopHead copyPrep copyCond copyAnn copyBody previous :: c.todo}
    let prepared := {c with todo := .stmt copyPrep :: .loopTest copyPrep copyCond copyAnn copyBody previous :: c.todo}
    have headStep := CoreRules.step_loopHead lexerS3 c (prep := copyPrep) (cond := copyCond)
      (body := copyBody) (previous := previous) (copy_checks c i count bound cap inputs)
    have p1 : CopyPath a entered prepared := Split.Path.todoStep a (Split.live_todo live _) headStep
    let d := {c with todo := .loopTest copyPrep copyCond copyAnn copyBody previous :: c.todo}
    obtain ⟨m,hprep,mlive,meffect,agree,mkeep⟩ := pure_checked a copyPrep d keep
      (Split.live_todo live _) copy_keep_params inputs (copy_prep_exec i count)
    have p2 : CopyPath a prepared m := path_of_checked hprep (meffect.weaken (fun _ h => False.elim h))
    have mrest : m.todo = .loopTest copyPrep copyCond copyAnn copyBody previous :: c.todo := normal_todo hprep
    have minputs : Inputs m (("j@6629",u64 i)::copyHeaderEnv i count) := by
      intro nv hn
      apply agree
      simp only [List.mem_cons,copyHeaderEnv,List.not_mem_nil,or_false] at hn
      rcases hn with rfl | rfl | rfl | rfl
      all_goals simp [copyHeaderEnv,sym_read_cons]
    have mheader : Inputs m (copyHeaderEnv i count) := fun nv hn => minputs nv (List.mem_cons_of_mem _ hn)
    have mbuffers := root_buffers_after buffers meffect.1 meffect.2.2.2.2.2.1 hprep.immutable
    have mstack := live_stack_after_saved buffers (meffect.weaken (fun _ h => False.elim h)) stack
    have mmem : m.state.mem = c.state.mem := funext fun x => (meffect.2.2.2.2.1 x (by simp)).1
    have minit : m.state.initialized = c.state.initialized := funext fun x => (meffect.2.2.2.2.1 x (by simp)).2
    have mcopied : CopiedPrefix a m i := by
      simpa only [CopiedPrefix,LevelPrefix,Initialized,levelIndent,mmem,minit] using copied
    let next := {m with todo := c.todo}
    by_cases inside : i < count
    · let r := 9007199254740991-i
      have test : evalBool m.frame m.state copyCond = .ok true := by
        simpa only [inside,decide_true] using copy_test m i count bound cap mheader
      have iteration : checkClauses m.frame m.state copyAnn.iterationInvariants = .ok none := rfl
      have checks : checkClauses m.frame m.state copyAnn.rankChecks = .ok none := rfl
      have extra : copyAnn.extraRanks = [] := rfl
      have sign : rankSign m.frame copyAnn.rank = .ok .unsigned := rfl
      have testStep := CoreRules.step_loopTest_true (prep := copyPrep) (body := copyBody) lexerS3 next r test iteration checks extra sign
        (copy_rank m i count bound cap mheader) (by dsimp [r]; omega) decrease
      have stepActual : step lexerS3 m = .next {m with todo := .stmt copyBody :: .loopNext copyPrep copyCond copyAnn copyBody [r] :: c.todo} := by
        simpa only [next,Split.restore_todo mrest] using testStep
      have p3 : CopyPath a m {m with todo := .stmt copyBody :: .loopNext copyPrep copyCond copyAnn copyBody [r] :: c.todo} :=
        Split.Path.todoStep a mlive stepActual
      let b := {m with todo := .loopNext copyPrep copyCond copyAnn copyBody [r] :: c.todo}
      obtain ⟨u,hbody,ulive,ueffect,ukeep,ustack,ucopied,uinputs⟩ := copy_body_checked a b i count paid
        (Split.live_todo mlive _) mbuffers mstack mcopied inside cap minputs
      have p4 : CopyPath a {m with todo := .stmt copyBody :: .loopNext copyPrep copyCond copyAnn copyBody [r] :: c.todo} u := path_of_checked hbody ueffect
      have urest : u.todo = .loopNext copyPrep copyCond copyAnn copyBody [r] :: c.todo := normal_todo hbody
      let base := {u with todo := c.todo}
      have ubuffers := root_buffers_after mbuffers ueffect.1 ueffect.2.2.2.2.2.1 hbody.immutable
      have nextStep := CoreRules.step_loopNext lexerS3 base (prep := copyPrep) (cond := copyCond)
        (ann := copyAnn) (body := copyBody) (rank := [r])
      have nextStepActual : step lexerS3 u = .next {base with todo := .loopHead copyPrep copyCond copyAnn copyBody (some [r]) :: base.todo} := by
        simpa only [base,Split.restore_todo urest] using nextStep
      have p5 := Split.Path.todoStep (writes := SavedWrites a) (mutable := []) a ulive nextStepActual
      obtain ⟨t,rest,tkeep,ttodo,tstack,tcopied⟩ := ih (count-(i+1)) (by omega) base (i+1) (some [r]) rfl (by omega)
        (Split.live_todo ulive _) ubuffers uinputs ustack ucopied (Or.inr ⟨r,rfl,by dsimp [r]; omega⟩)
      exact ⟨t,p1.trans (p2.trans (p3.trans (p4.trans (p5.trans rest)))),mkeep.trans (ukeep.trans tkeep),ttodo,tstack,tcopied⟩
    · have test : evalBool m.frame m.state copyCond = .ok false := by
        simpa only [inside,decide_false] using copy_test m i count bound cap mheader
      have testStep := CoreRules.step_loopTest_false lexerS3 next (prep := copyPrep)
        (ann := copyAnn) (body := copyBody) (previous := previous) test
      have stepActual : step lexerS3 m = .next next := by
        simpa only [next,Split.restore_todo mrest] using testStep
      have p3 : CopyPath a m next := Split.Path.todoStep a mlive stepActual
      have eq : i = count := by omega
      exact ⟨next,p1.trans (p2.trans p3),mkeep,rfl,mstack,by simpa only [CopiedPrefix,LevelPrefix,Initialized,levelIndent,next,eq] using mcopied⟩

theorem copy_loop_checked (a : EntryInput) (c : Config) (count paid : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (stack : IndentStack a c a.scratch count paid) (inputs : Inputs c (copyHeaderEnv 0 count)) :
    ∃ t, Checked lexerS3 a copyLoop c .normal [] t ∧ Effect LaserFragment.fn_935 c t (SavedWrites a) ∧
      Keeps keep c t ∧ IndentStack a t a.scratch count paid ∧ IndentStack a t (savedBase a) count paid := by
  have empty : CopiedPrefix a c 0 := ⟨by intro i hi; omega,by intro i hi; omega⟩
  obtain ⟨t,path,keeps,todo,tstack,tcopied⟩ := copy_loop_path a count paid stack.2.1 count c 0 none
    (by omega) (by omega) live buffers inputs stack empty (Or.inl rfl)
  have enter := step_while lexerS3 c copyPrep copyBody copyCond copyAnn
  refine ⟨t,?_,path.effect,keeps,tstack,saved_stack_of_copied tstack tcopied.1 tcopied.2⟩
  refine ⟨path.count+1,.normal ?_ todo path.effect.2.1,?_,path.immutable⟩
  · rw [copy_loop_shape]
    exact .cons enter path.steps
  · rw [copy_loop_shape,AccessSafe,enter]
    exact ⟨Or.inl rfl,path.safe⟩

#print axioms copy_loop_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
