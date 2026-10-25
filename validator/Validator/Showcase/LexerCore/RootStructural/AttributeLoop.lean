import Validator.Showcase.LexerCore.RootStructural.AttributeChecks

/-! [inferred] Finite induction for the actual attribute-clear loop.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — loop writes preserve the complete root effect.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

abbrev AttrPath (a : EntryInput) := Split.Path a LaserFragment.fn_935 (AttrWrites a) []

theorem body_checked (a : EntryInput) (c : Config) (i count : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (inside : i < count) (cap : count ≤ 5793)
    (inputs : Inputs c (("j@8550",u64 i)::headerEnv i count)) :
    ∃ t, Checked lexerS3 a attrBody c .normal [] t ∧
      LiveFrame LaserFragment.fn_935 t ∧ Effect LaserFragment.fn_935 c t (AttrWrites a) ∧
      Keeps keep c t ∧ Inputs t (headerEnv (i+1) count) := by
  let env := ("j@8550",u64 i)::headerEnv i count
  have agree : Symbolic.Agrees c.frame c.state env := by
    simpa only [Symbolic.Agrees,Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read] using agrees_of_inputs inputs
  have run := attr_body_exec a c.state i env (by omega) (by rfl)
    (by simp [env,headerEnv,sym_read_cons])
  obtain ⟨t,checked,frame,rel,agrees⟩ := execStores_sound lexerS3 a c (attrLookup a)
    (attr_lookup_sound buffers) c live.shape live.distinct agree (storeRelation_refl c keep)
    (level_lengths buffers) run
  have rel' : StoreRelation c (LaserFragment.fn_935.params.flatMap paramNames) t.frame t.state
      (storedState c.state (levelBuffer a) attrField (levelAddress a i 8) (.bool false) ⟨"lexer.lsr",311,11,[]⟩) := by
    refine ⟨rel.1,?_,rel.2.2⟩
    have localEffect := rel.2.1
    exact ⟨localEffect.1,localEffect.2.1,localEffect.2.2.1,localEffect.2.2.2.1,
      localEffect.2.2.2.2.1,fun n hn => localEffect.2.2.2.2.2 n (keep_params n hn)⟩
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have effect := effect_of_storeRelation live frame callers rel'
    (attr_byteEffect a c.state i (by omega) (level_nowrap buffers) ⟨"lexer.lsr",311,11,[]⟩)
  refine ⟨t,checked,Split.live_after live effect,effect,?_,?_⟩
  · intro n hn
    have hr := rel.2.1.2.2.2.2.2 n hn
    simpa only [Frame.read,frame] using hr
  · intro nv hn
    simp only [headerEnv,List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with rfl | rfl | rfl
    all_goals apply agrees
    all_goals simp [bodyEnv,env,headerEnv,sym_read_cons]

theorem loop_path (a : EntryInput) (count : Nat) (cap : count ≤ 5793) :
    ∀ remaining (c : Config) (i : Nat) (previous : Option (List Nat)), count-i = remaining →
      i ≤ count → LiveFrame LaserFragment.fn_935 c → RootBuffers a c →
      Inputs c (headerEnv i count) →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      ∃ t, AttrPath a {c with todo := .loopHead attrLoopPrep attrLoopCond attrAnn attrBody previous :: c.todo} t ∧
        Keeps keep c t ∧ t.todo = c.todo := by
  intro remaining
  induction remaining using Nat.strongRecOn with
  | ind remaining ih =>
    intro c i previous rankEq bound live buffers inputs decrease
    let entered := {c with todo := .loopHead attrLoopPrep attrLoopCond attrAnn attrBody previous :: c.todo}
    let prepared := {c with todo := .stmt attrLoopPrep :: .loopTest attrLoopPrep attrLoopCond attrAnn attrBody previous :: c.todo}
    have headStep := CoreRules.step_loopHead lexerS3 c (prep := attrLoopPrep) (cond := attrLoopCond)
      (body := attrBody) (previous := previous) (attr_checks c i count bound cap inputs)
    have p1 : AttrPath a entered prepared := Split.Path.todoStep a (Split.live_todo live _) headStep
    let d := {c with todo := .loopTest attrLoopPrep attrLoopCond attrAnn attrBody previous :: c.todo}
    obtain ⟨m,hprep,mlive,meffect,agree,mkeep⟩ := pure_checked a attrLoopPrep d keep
      (Split.live_todo live _) keep_params inputs (attr_prep_exec i count)
    have p2 : AttrPath a prepared m := path_of_checked hprep (meffect.weaken (fun _ h => False.elim h))
    have mrest : m.todo = .loopTest attrLoopPrep attrLoopCond attrAnn attrBody previous :: c.todo := normal_todo hprep
    have minputs : Inputs m (("j@8550",u64 i)::headerEnv i count) := by
      intro nv hn
      apply agree
      simp only [List.mem_cons,headerEnv,List.not_mem_nil,or_false] at hn
      rcases hn with rfl | rfl | rfl | rfl
      all_goals simp [headerEnv,sym_read_cons]
    have mheader : Inputs m (headerEnv i count) := fun nv hn => minputs nv (List.mem_cons_of_mem _ hn)
    have mbuffers := root_buffers_after buffers meffect.1 meffect.2.2.2.2.2.1 hprep.immutable
    let next := {m with todo := c.todo}
    by_cases inside : i < count
    · let r := 9007199254740991-i
      have test : evalBool m.frame m.state attrLoopCond = .ok true := by
        simpa only [inside,decide_true] using attr_test m i count bound cap mheader
      have iteration : checkClauses m.frame m.state attrAnn.iterationInvariants = .ok none := rfl
      have checks : checkClauses m.frame m.state attrAnn.rankChecks = .ok none := rfl
      have extra : attrAnn.extraRanks = [] := rfl
      have sign : rankSign m.frame attrAnn.rank = .ok .unsigned := rfl
      have testStep := CoreRules.step_loopTest_true (prep := attrLoopPrep) (body := attrBody) lexerS3 next r test iteration checks extra sign
        (attr_rank m i count bound cap mheader) (by dsimp [r]; omega) decrease
      have step' : step lexerS3 m = .next {m with todo := .stmt attrBody :: .loopNext attrLoopPrep attrLoopCond attrAnn attrBody [r] :: c.todo} := by
        simpa only [next,Split.restore_todo mrest] using testStep
      have p3 : AttrPath a m {m with todo := .stmt attrBody :: .loopNext attrLoopPrep attrLoopCond attrAnn attrBody [r] :: c.todo} :=
        Split.Path.todoStep a mlive step'
      let b := {m with todo := .loopNext attrLoopPrep attrLoopCond attrAnn attrBody [r] :: c.todo}
      obtain ⟨u,hbody,ulive,ueffect,ukeep,uinputs⟩ := body_checked a b i count (Split.live_todo mlive _) mbuffers inside cap minputs
      have p4 : AttrPath a {m with todo := .stmt attrBody :: .loopNext attrLoopPrep attrLoopCond attrAnn attrBody [r] :: c.todo} u :=
        path_of_checked hbody ueffect
      have urest : u.todo = .loopNext attrLoopPrep attrLoopCond attrAnn attrBody [r] :: c.todo := normal_todo hbody
      let base := {u with todo := c.todo}
      have ubuffers := root_buffers_after mbuffers ueffect.1 ueffect.2.2.2.2.2.1 hbody.immutable
      have nextStep := CoreRules.step_loopNext lexerS3 base (prep := attrLoopPrep) (cond := attrLoopCond)
        (ann := attrAnn) (body := attrBody) (rank := [r])
      have nextStep' : step lexerS3 u = .next {base with todo := .loopHead attrLoopPrep attrLoopCond attrAnn attrBody (some [r]) :: base.todo} := by
        simpa only [base,Split.restore_todo urest] using nextStep
      have p5 := Split.Path.todoStep (writes := AttrWrites a) (mutable := []) a ulive nextStep'
      obtain ⟨t,rest,tkeep,ttodo⟩ := ih (count-(i+1)) (by omega) base (i+1) (some [r]) rfl (by omega)
        (Split.live_todo ulive _) ubuffers uinputs (Or.inr ⟨r,rfl,by dsimp [r]; omega⟩)
      refine ⟨t,p1.trans (p2.trans (p3.trans (p4.trans (p5.trans rest)))),?_,ttodo⟩
      exact mkeep.trans (ukeep.trans tkeep)
    · have test : evalBool m.frame m.state attrLoopCond = .ok false := by
        simpa only [inside,decide_false] using attr_test m i count bound cap mheader
      have testStep := CoreRules.step_loopTest_false lexerS3 next (prep := attrLoopPrep)
        (ann := attrAnn) (body := attrBody) (previous := previous) test
      have step' : step lexerS3 m = .next next := by
        simpa only [next,Split.restore_todo mrest] using testStep
      have p3 : AttrPath a m next := Split.Path.todoStep a mlive step'
      exact ⟨next,p1.trans (p2.trans p3),mkeep,rfl⟩

#print axioms loop_path
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
