import SInline.RootAttributeStep

-- @ref LLP 0002.003#118-s4-the-route — pair the actual attribute loop admission checks and retain complete source/literal effects.
namespace SInline.RootAttributeAdmission
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem checks (inputs : Inputs d (AttributeCode.headerEnv i count)) :
    checkClauses d.frame d.state AttributeCode.ann.invariants = .ok none := by
  have cursor := inputs ("$rangeCursor306",u64 i) (by simp [AttributeCode.headerEnv])
  rw [AttributeCode.invariants_shape]
  simp [checkClauses,evalBool,eval,cursor,u64,unsigned_ge,Value.asBool,Width.bits,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem test (inputs : Inputs d (AttributeCode.headerEnv i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    evalBool d.frame d.state AttributeCode.test = .ok (decide (i < count)) := by
  have cursor := inputs ("$rangeCursor306",u64 i) (by simp [AttributeCode.headerEnv])
  have finish := inputs ("$rangeEnd305",u64 count) (by simp [AttributeCode.headerEnv])
  simp (disch := omega) [AttributeCode.test_shape,evalBool,eval,cursor,finish,u64,unsigned_lt,
    Value.asBool,Width.bits,Nat.mod_eq_of_lt,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem measure (inputs : Inputs d (AttributeCode.headerEnv i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    eval d.frame d.state AttributeCode.ann.rank = .ok (u64 (9007199254740991-i)) := by
  have cursor := inputs ("$rangeCursor306",u64 i) (by simp [AttributeCode.headerEnv])
  have sub := ofNat64_sub 9007199254740991 i (by omega) (by omega)
  simp [AttributeCode.rank_shape,eval,cursor,u64,unsigned_sub,sub,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem replay (a : EntryInput) (c d : Config) (i count : Nat) (previous : Option (List Nat))
    (live : LiveFrame LaserFragment.fn_935 c) (liveV : LiveFrame inlineRoot d) (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (inputsF : Inputs c (Structural.headerEnv i count)) (inputsV : Inputs d (AttributeCode.headerEnv i count))
    (bound : i ≤ count) (cap : count ≤ 5793)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) :
    ∃ t u,
      AttrPath a {c with todo := .loopHead attrLoopPrep attrLoopCond attrAnn attrBody previous :: c.todo} t ∧
      Nonempty (RootPath.Prefix (AttrWrites a)
        {d with todo := .loopHead AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body previous :: d.todo} u) ∧
      Effect inlineRoot d u (AttrWrites a) ∧ Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      Keeps keep c t ∧ Keeps keep d u ∧
      Inputs t (("j@8550",u64 i)::Structural.headerEnv i count) ∧
      Inputs u (("j@8550",u64 i)::AttributeCode.headerEnv i count) ∧
      t.todo = (if i < count then .stmt attrBody :: .loopNext attrLoopPrep attrLoopCond attrAnn attrBody [9007199254740991-i] :: c.todo else c.todo) ∧
      u.todo = (if i < count then .stmt AttributeCode.body :: .loopNext AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body [9007199254740991-i] :: d.todo else d.todo) := by
  let testF := Task.loopTest attrLoopPrep attrLoopCond attrAnn attrBody previous
  let testV := Task.loopTest AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body previous
  have firstF := step_loopHead lexerS3 c (prep := attrLoopPrep) (cond := attrLoopCond) (body := attrBody)
    (previous := previous) (attr_checks c i count bound cap inputsF)
  have firstV := step_loopHead inlineProgram d (prep := AttributeCode.prep) (cond := AttributeCode.test)
    (body := AttributeCode.body) (previous := previous) (checks inputsV)
  obtain ⟨p,q,preparedF,preparedV,effectF,effectV,paired,keepF,keepV,agreeF,agreeV⟩ := RootAttributeStep.pure a
    {c with todo := testF :: c.todo} {d with todo := testV :: d.todo} attrLoopPrep AttributeCode.prep
    _ _ _ _ (Split.live_todo live _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) inputsF inputsV
    (attr_prep_exec i count) (AttributeCode.prep_exec i count)
  have pTodo : p.todo = Task.loopTest attrLoopPrep attrLoopCond attrAnn attrBody previous :: c.todo := normal_todo preparedF
  have qTodo : q.todo = Task.loopTest AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body previous :: d.todo := normal_todo preparedV
  have pInputs : Inputs p (("j@8550",u64 i)::Structural.headerEnv i count) := by
    apply inputs_of_agrees agreeF
    simp [Structural.headerEnv,Symbolic.read,Option.toExcept]
  have qInputs : Inputs q (("j@8550",u64 i)::AttributeCode.headerEnv i count) := by
    apply inputs_of_agrees agreeV
    simp [AttributeCode.headerEnv,Symbolic.read,Option.toExcept]
  have pHeader : Inputs p (Structural.headerEnv i count) := fun nv member => pInputs nv (List.mem_cons_of_mem _ member)
  have qHeader : Inputs q (AttributeCode.headerEnv i count) := fun nv member => qInputs nv (List.mem_cons_of_mem _ member)
  have prefixF : AttrPath a {c with todo := .loopHead attrLoopPrep attrLoopCond attrAnn attrBody previous :: c.todo} p :=
    (Split.Path.todoStep a (Split.live_todo live _) firstF).trans
      (path_of_checked preparedF (effectF.weaken (fun _ impossible => impossible.elim)))
  have prefixV : RootPath.Prefix (AttrWrites a)
      {d with todo := .loopHead AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body previous :: d.todo} q :=
    ⟨preparedV.count+1,Steps.cons firstV preparedV.segment.path,CallLockstep.effect_bytes (effectV.weaken (fun _ h => h.elim))⟩
  have testedF := attr_test p i count bound cap pHeader
  have testedV := test qHeader bound cap
  by_cases inside : i < count
  · have actualF : step lexerS3 p = .next {p with todo := (.stmt attrBody ::
        .loopNext attrLoopPrep attrLoopCond attrAnn attrBody [9007199254740991-i] :: c.todo)} := by
      have law := step_loopTest_true lexerS3 {p with todo := c.todo} (9007199254740991-i)
        (prep := attrLoopPrep) (body := attrBody) (ann := attrAnn) (previous := previous)
        (by simpa [inside] using testedF) rfl rfl rfl rfl (attr_rank p i count bound cap pHeader) (by omega) decrease
      simpa only [Split.restore_todo pTodo] using law
    have actualV : step inlineProgram q = .next {q with todo := (.stmt AttributeCode.body ::
        .loopNext AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body [9007199254740991-i] :: d.todo)} := by
      have law := step_loopTest_true inlineProgram {q with todo := d.todo} (9007199254740991-i)
        (prep := AttributeCode.prep) (body := AttributeCode.body) (ann := AttributeCode.ann) (previous := previous)
        (by simpa [inside] using testedV) rfl rfl rfl rfl (measure qHeader bound cap) (by omega) decrease
      simpa only [Split.restore_todo qTodo] using law
    exact ⟨_,_,prefixF.trans (Split.Path.todoStep a (Split.live_after (Split.live_todo live _) effectF) actualF),
      ⟨prefixV.trans ⟨1,.single actualV,.refl _ _⟩⟩,effectV.weaken (fun _ h => h.elim),
      AttributeStep.pair_todo paired _ _,keepF,keepV,pInputs,qInputs,by simp [inside],by simp [inside]⟩
  · have actualF : step lexerS3 p = .next {p with todo := c.todo} := by
      have law := step_loopTest_false lexerS3 {p with todo := c.todo}
        (prep := attrLoopPrep) (body := attrBody) (ann := attrAnn) (previous := previous) (by simpa [inside] using testedF)
      simpa only [Split.restore_todo pTodo] using law
    have actualV : step inlineProgram q = .next {q with todo := d.todo} := by
      have law := step_loopTest_false inlineProgram {q with todo := d.todo}
        (prep := AttributeCode.prep) (body := AttributeCode.body) (ann := AttributeCode.ann) (previous := previous) (by simpa [inside] using testedV)
      simpa only [Split.restore_todo qTodo] using law
    exact ⟨_,_,prefixF.trans (Split.Path.todoStep a (Split.live_after (Split.live_todo live _) effectF) actualF),
      ⟨prefixV.trans ⟨1,.single actualV,.refl _ _⟩⟩,effectV.weaken (fun _ h => h.elim),
      AttributeStep.pair_todo paired _ _,keepF,keepV,pInputs,qInputs,by simp [inside],by simp [inside]⟩

#print axioms replay
end SInline.RootAttributeAdmission
