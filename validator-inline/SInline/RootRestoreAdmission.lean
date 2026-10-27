import SInline.RootAttributeStep
import S4Shape.V2.RootJoint.RestoreControl

-- @ref LLP 0002.003#118-s4-the-route — replay both literal and frozen restoration-loop tests, invariants, preparation and rank checks.
namespace SInline.RootRefusal.RestoreAdmission
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem source_checks (inputs : Inputs c (CopyControl.headerEnv i count)) :
    checkClauses c.frame c.state copyAnn.invariants = .ok none := by
  have cursor := inputs ("$rangeCursor274",u64 i) (by simp [CopyControl.headerEnv])
  have start := inputs ("$rangeStart272",u64 0) (by simp [CopyControl.headerEnv])
  have shape : copyAnn.invariants =
    [⟨.binary .ge .unsigned (.local "$rangeCursor274") (.local "$rangeStart272"),⟨"lexer.lsr",291,7,[]⟩⟩] := rfl
  rw [shape]
  simp [checkClauses,evalBool,eval,cursor,start,u64,unsigned_ge,Value.asBool,Width.bits,
    Bind.bind,Except.bind,Pure.pure,Except.pure]
private theorem source_test (inputs : Inputs c (CopyControl.headerEnv i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    evalBool c.frame c.state copyTest = .ok (decide (i < count)) := by
  rw [←CopyControl.test_same]
  exact CopyControl.condition inputs bound cap
private theorem source_measure (inputs : Inputs c (CopyControl.headerEnv i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    eval c.frame c.state copyAnn.rank = .ok (u64 (9007199254740991-i)) := by
  exact CopyControl.measure inputs bound cap

theorem replay (a : EntryInput) (c d : Config) (i count : Nat) (previous : Option (List Nat))
    (live : LiveFrame LaserFragment.fn_935 c) (liveV : LiveFrame inlineRoot d)
    (inv : CopyInv a c s count savedDepth next refusal badCol i) (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (inputsF : Inputs c (CopyControl.headerEnv i count)) (inputsV : Inputs d (RestoreControl.headerV i count))
    (bound : i ≤ count) (cap : count ≤ 5793)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) :
    ∃ t u,
      Path a {c with todo := .loopHead copyPrep copyTest copyAnn copyBody previous :: c.todo} t ∧
      Nonempty (RootPath.Prefix (rootWrites a)
        {d with todo := .loopHead CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body previous :: d.todo} u) ∧
      Effect inlineRoot d u (rootWrites a) ∧ Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      CopyInv a t s count savedDepth next refusal badCol i ∧ Keeps keep c t ∧ Keeps keep d u ∧
      Inputs t (("j@8094",u64 i)::CopyControl.headerEnv i count) ∧
      Inputs u (("j@8094",u64 i)::RestoreControl.headerV i count) ∧
      t.todo = (if i < count then .stmt copyBody :: .loopNext copyPrep copyTest copyAnn copyBody [9007199254740991-i] :: c.todo else c.todo) ∧
      u.todo = (if i < count then .stmt CopyCode.body :: .loopNext CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body [9007199254740991-i] :: d.todo else d.todo) := by
  let testF := Task.loopTest copyPrep copyTest copyAnn copyBody previous
  let testV := Task.loopTest CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body previous
  have firstF := step_loopHead lexerS3 c (prep := copyPrep) (cond := copyTest) (body := copyBody)
    (previous := previous) (source_checks inputsF)
  have firstV := step_loopHead inlineProgram d (prep := CopyControl.prep) (cond := CopyControl.test)
    (body := CopyCode.body) (previous := previous) (RestoreControl.checks inputsV)
  obtain ⟨p,q,preparedF,preparedV,effectF,effectV,paired,keepF,keepV,agreeF,agreeV⟩ := RootAttributeStep.pure a
    {c with todo := testF :: c.todo} {d with todo := testV :: d.todo} copyPrep CopyControl.prep
    _ _ _ _ (Split.live_todo live _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) inputsF inputsV
    (CopyControl.prep_execF i count) (RestoreControl.prep_execV i count)
  have pTodo : p.todo = Task.loopTest copyPrep copyTest copyAnn copyBody previous :: c.todo := normal_todo preparedF
  have qTodo : q.todo = Task.loopTest CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body previous :: d.todo := normal_todo preparedV
  have pInputs : Inputs p (("j@8094",u64 i)::CopyControl.headerEnv i count) := by
    apply inputs_of_agrees agreeF
    simp [CopyControl.headerEnv,Symbolic.read,Option.toExcept]
  have qInputs : Inputs q (("j@8094",u64 i)::RestoreControl.headerV i count) := by
    apply inputs_of_agrees agreeV
    simp [RestoreControl.headerV,Symbolic.read,Option.toExcept]
  have pHeader : Inputs p (CopyControl.headerEnv i count) := fun nv member => pInputs nv (List.mem_cons_of_mem _ member)
  have qHeader : Inputs q (RestoreControl.headerV i count) := fun nv member => qInputs nv (List.mem_cons_of_mem _ member)
  have prefixF : Path a {c with todo := .loopHead copyPrep copyTest copyAnn copyBody previous :: c.todo} p :=
    (Split.Path.todoStep a (Split.live_todo live _) firstF).trans
      (path_of_checked preparedF (effectF.weaken (fun _ impossible => impossible.elim)))
  have prefixV : RootPath.Prefix (rootWrites a)
      {d with todo := .loopHead CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body previous :: d.todo} q :=
    ⟨preparedV.count+1,Steps.cons firstV preparedV.segment.path,CallLockstep.effect_bytes (effectV.weaken (fun _ h => h.elim))⟩
  have pInv := CopyControl.pure_after (inv.todo _) effectF keepF
  have testedF := source_test pHeader bound cap
  have testedV := RestoreControl.condition qHeader bound cap
  by_cases inside : i < count
  · have actualF : step lexerS3 p = .next {p with todo := (.stmt copyBody ::
        .loopNext copyPrep copyTest copyAnn copyBody [9007199254740991-i] :: c.todo)} := by
      have law := step_loopTest_true lexerS3 {p with todo := c.todo} (9007199254740991-i)
        (prep := copyPrep) (body := copyBody) (ann := copyAnn) (previous := previous)
        (by simpa [inside] using testedF) rfl rfl rfl rfl (source_measure pHeader bound cap) (by omega) decrease
      simpa only [Split.restore_todo pTodo] using law
    have actualV : step inlineProgram q = .next {q with todo := (.stmt CopyCode.body ::
        .loopNext CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body [9007199254740991-i] :: d.todo)} := by
      have law := step_loopTest_true inlineProgram {q with todo := d.todo} (9007199254740991-i)
        (prep := CopyControl.prep) (body := CopyCode.body) (ann := CopyControl.ann) (previous := previous)
        (by simpa [inside] using testedV) rfl rfl rfl rfl (RestoreControl.measure qHeader bound cap) (by omega) decrease
      simpa only [Split.restore_todo qTodo] using law
    exact ⟨_,_,prefixF.trans (Split.Path.todoStep a (Split.live_after (Split.live_todo live _) effectF) actualF),
      ⟨prefixV.trans ⟨1,.single actualV,.refl _ _⟩⟩,effectV.weaken (fun _ h => h.elim),
      AttributeStep.pair_todo paired _ _,pInv.todo _,keepF,keepV,pInputs,qInputs,by simp [inside],by simp [inside]⟩
  · have actualF : step lexerS3 p = .next {p with todo := c.todo} := by
      have law := step_loopTest_false lexerS3 {p with todo := c.todo}
        (prep := copyPrep) (body := copyBody) (ann := copyAnn) (previous := previous) (by simpa [inside] using testedF)
      simpa only [Split.restore_todo pTodo] using law
    have actualV : step inlineProgram q = .next {q with todo := d.todo} := by
      have law := step_loopTest_false inlineProgram {q with todo := d.todo}
        (prep := CopyControl.prep) (body := CopyCode.body) (ann := CopyControl.ann) (previous := previous) (by simpa [inside] using testedV)
      simpa only [Split.restore_todo qTodo] using law
    exact ⟨_,_,prefixF.trans (Split.Path.todoStep a (Split.live_after (Split.live_todo live _) effectF) actualF),
      ⟨prefixV.trans ⟨1,.single actualV,.refl _ _⟩⟩,effectV.weaken (fun _ h => h.elim),
      AttributeStep.pair_todo paired _ _,pInv.todo _,keepF,keepV,pInputs,qInputs,by simp [inside],by simp [inside]⟩

#print axioms replay
end SInline.RootRefusal.RestoreAdmission
