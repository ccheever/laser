import SInline.RootSnapshotStep
import S4Shape.V2.RootJoint.SnapshotControl

-- @ref LLP 0002.003#118-s4-the-route — replay both literal and frozen restoration-loop tests, invariants, preparation and rank checks.
namespace SInline.RootSnapshotCopy.Admission
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem source_checks (inputs : Inputs c (Control.headerEnv i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    checkClauses c.frame c.state copyAnn.invariants = .ok none := copy_checks c i count bound cap inputs

private theorem source_test (inputs : Inputs c (Control.headerEnv i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    evalBool c.frame c.state copyCond = .ok (decide (i < count)) := by
  exact copy_test c i count bound cap inputs
private theorem source_measure (inputs : Inputs c (Control.headerEnv i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    eval c.frame c.state copyAnn.rank = .ok (u64 (9007199254740991-i)) := by
  exact copy_rank c i count bound cap inputs

theorem replay (a : EntryInput) (c d : Config) (i count : Nat) (previous : Option (List Nat))
    (live : LiveFrame LaserFragment.fn_935 c)
    (liveV : LiveFrame inlineRoot d)
    (inv : Inv a c count paid i) (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (inputsF : Inputs c (Control.headerEnv i count)) (inputsV : Inputs d (headerV i count))
    (bound : i ≤ count) (cap : count ≤ 5793)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) :
    ∃ t u,
      CopyPath a {c with todo := .loopHead copyPrep copyCond copyAnn copyBody previous :: c.todo} t ∧
      Nonempty (RootPath.Prefix (rootWrites a)
        {d with todo := .loopHead Control.prep Control.test Control.ann SnapshotCopy.body previous :: d.todo} u) ∧
      Effect inlineRoot d u (SavedWrites a) ∧ Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      Inv a t count paid i ∧ Keeps keep c t ∧ Keeps keep d u ∧
      Inputs t (("j@6629",u64 i)::Control.headerEnv i count) ∧
      Inputs u (("j@6629",u64 i)::headerV i count) ∧
      t.todo = (if i < count then .stmt copyBody :: .loopNext copyPrep copyCond copyAnn copyBody [9007199254740991-i] :: c.todo else c.todo) ∧
      u.todo = (if i < count then .stmt SnapshotCopy.body :: .loopNext Control.prep Control.test Control.ann SnapshotCopy.body [9007199254740991-i] :: d.todo else d.todo) := by
  let testF := Task.loopTest copyPrep copyCond copyAnn copyBody previous
  let testV := Task.loopTest Control.prep Control.test Control.ann SnapshotCopy.body previous
  have firstF := step_loopHead lexerS3 c (prep := copyPrep) (cond := copyCond) (body := copyBody)
    (previous := previous) (source_checks inputsF bound cap)
  have firstV := step_loopHead inlineProgram d (prep := Control.prep) (cond := Control.test)
    (body := SnapshotCopy.body) (previous := previous) (Control.checks inputsV)
  obtain ⟨p,q,preparedF,preparedV,effectF,effectV,paired,keepF,keepV,agreeF,agreeV⟩ := RootStageBlocks.pure a
    {c with todo := testF :: c.todo} {d with todo := testV :: d.todo} copyPrep Control.prep
    _ _ _ _ (Split.live_todo live _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) inputsF inputsV
    (Control.prep_execF i count) (Control.prep_execV i count)
  have pTodo : p.todo = Task.loopTest copyPrep copyCond copyAnn copyBody previous :: c.todo := normal_todo preparedF
  have qTodo : q.todo = Task.loopTest Control.prep Control.test Control.ann SnapshotCopy.body previous :: d.todo := normal_todo preparedV
  have pInputs : Inputs p (("j@6629",u64 i)::Control.headerEnv i count) := by
    apply inputs_of_agrees agreeF
    simp [Control.headerEnv,copyHeaderEnv,Symbolic.read,Option.toExcept]
  have qInputs : Inputs q (("j@6629",u64 i)::headerV i count) := by
    apply inputs_of_agrees agreeV
    simp [headerV,Symbolic.read,Option.toExcept]
  have pHeader : Inputs p (Control.headerEnv i count) := fun nv member => pInputs nv (List.mem_cons_of_mem _ member)
  have qHeader : Inputs q (headerV i count) := fun nv member => qInputs nv (List.mem_cons_of_mem _ member)
  have prefixF : CopyPath a {c with todo := .loopHead copyPrep copyCond copyAnn copyBody previous :: c.todo} p :=
    (Split.Path.todoStep a (Split.live_todo live _) firstF).trans
      (path_of_checked preparedF (effectF.weaken (fun _ impossible => impossible.elim)))
  have prefixV : RootPath.Prefix (rootWrites a)
      {d with todo := .loopHead Control.prep Control.test Control.ann SnapshotCopy.body previous :: d.todo} q :=
    ⟨preparedV.count+1,Steps.cons firstV preparedV.segment.path,CallLockstep.effect_bytes (effectV.weaken (fun _ h => h.elim))⟩
  have pInv := Control.pure_after (inv.todo _) effectF preparedF.immutable
  have testedF := source_test pHeader bound cap
  have testedV := Control.condition qHeader bound cap
  by_cases inside : i < count
  · have actualF : step lexerS3 p = .next {p with todo := (.stmt copyBody ::
        .loopNext copyPrep copyCond copyAnn copyBody [9007199254740991-i] :: c.todo)} := by
      have law := step_loopTest_true lexerS3 {p with todo := c.todo} (9007199254740991-i)
        (prep := copyPrep) (body := copyBody) (ann := copyAnn) (previous := previous)
        (by simpa [inside] using testedF) rfl rfl rfl rfl (source_measure pHeader bound cap) (by omega) decrease
      simpa only [Split.restore_todo pTodo] using law
    have actualV : step inlineProgram q = .next {q with todo := (.stmt SnapshotCopy.body ::
        .loopNext Control.prep Control.test Control.ann SnapshotCopy.body [9007199254740991-i] :: d.todo)} := by
      have law := step_loopTest_true inlineProgram {q with todo := d.todo} (9007199254740991-i)
        (prep := Control.prep) (body := SnapshotCopy.body) (ann := Control.ann) (previous := previous)
        (by simpa [inside] using testedV) rfl rfl rfl rfl (Control.measure qHeader bound cap) (by omega) decrease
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
        (prep := Control.prep) (body := SnapshotCopy.body) (ann := Control.ann) (previous := previous) (by simpa [inside] using testedV)
      simpa only [Split.restore_todo qTodo] using law
    exact ⟨_,_,prefixF.trans (Split.Path.todoStep a (Split.live_after (Split.live_todo live _) effectF) actualF),
      ⟨prefixV.trans ⟨1,.single actualV,.refl _ _⟩⟩,effectV.weaken (fun _ h => h.elim),
      AttributeStep.pair_todo paired _ _,pInv.todo _,keepF,keepV,pInputs,qInputs,by simp [inside],by simp [inside]⟩

#print axioms replay
end SInline.RootSnapshotCopy.Admission
