import SInline.RootEofBody

-- @ref LLP 0002.003#118-s4-the-route — check both concrete EOF loop annotations, preparations, tests and ranks.
namespace SInline.RootEofAdmission
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootPairedBlocks RootEofScalar
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem preparation (a : EntryInput) (s : LexState) (count consumed available i : Nat) :
    Block a Eof.loopPrep RootEofCode.loopPrep (LoopPair a s count consumed available i)
      (LoopPair a s count consumed available i) := by
  apply execute (next := s) (Eof.loop_prep_exec a s count consumed i)
    (show Symbolic.exec S4Shape.V2.shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
      (RootEofCode.loopEnv a s count consumed i) RootEofCode.loopPrep =
      .ok (RootEofCode.loopEnv a s count consumed i,none) from rfl)
  all_goals first
    | exact fun _ _ h => ⟨h.bounded,h.credit⟩
    | simp [Eof.loopEnv,RootEofCode.loopEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept]

private theorem invariants_shape : RootEofCode.loopAnn.invariants =
  [⟨.binary .ge .unsigned (.local "$rangeCursor326") (.lit (u64 1)),⟨"lexer.lsr",322,5,[]⟩⟩] := rfl
private theorem rank_shape : RootEofCode.loopAnn.rank =
  .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local "$rangeCursor326") := rfl

theorem literal_invariants (reads : Inputs d (RootEofCode.loopEnv a s count consumed i))
    (lower : 1 ≤ i) (bound : i ≤ 5793) :
    checkClauses d.frame d.state RootEofCode.loopAnn.invariants = .ok none := by
  have cursor := reads ("$rangeCursor326",u64 i) (by simp [RootEofCode.loopEnv])
  rw [invariants_shape]
  simp (disch := omega) [checkClauses,evalBool,eval,cursor,u64,unsigned_ge,Value.asBool,
    Width.bits,Nat.mod_eq_of_lt,lower,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem literal_condition (reads : Inputs d (RootEofCode.loopEnv a s count consumed i))
    (upper : i ≤ count) (slots : count ≤ 5793) :
    evalBool d.frame d.state RootEofCode.loopTest = .ok (decide (i < count)) := by
  have cursor := reads ("$rangeCursor326",u64 i) (by simp [RootEofCode.loopEnv])
  have finish := reads ("$rangeEnd325",u64 count) (by simp [RootEofCode.loopEnv])
  simp (disch := omega) [RootEofCode.loop_test_shape,Eof.loop_test_shape,evalBool,eval,cursor,finish,u64,
    unsigned_lt,Value.asBool,Width.bits,Nat.mod_eq_of_lt,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem literal_measure (reads : Inputs d (RootEofCode.loopEnv a s count consumed i)) (bound : i ≤ 5793) :
    eval d.frame d.state RootEofCode.loopAnn.rank = .ok (u64 (9007199254740991-i)) := by
  have cursor := reads ("$rangeCursor326",u64 i) (by simp [RootEofCode.loopEnv])
  have sub := ofNat64_sub 9007199254740991 i (by omega) (by omega)
  simp [rank_shape,eval,cursor,u64,unsigned_sub,sub,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem replay (a : EntryInput) (s : LexState) (count consumed available i : Nat)
    (previous : Option (List Nat)) (lower : 1 ≤ i) (upper : i ≤ count) (slots : count ≤ 5793)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old)
    (c d : Config) (h : LoopPair a s count consumed available i c d) :
    ∃ t u,
      Nonempty (FrozenEmit.SourcePrefix (rootWrites a)
        {c with todo := .loopHead Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody previous :: c.todo} t) ∧
      Nonempty (RootPath.Prefix (rootWrites a)
        {d with todo := .loopHead RootEofCode.loopPrep RootEofCode.loopTest RootEofCode.loopAnn RootEofCode.loopBody previous :: d.todo} u) ∧
      LoopPair a s count consumed available i t u ∧
      t.todo = (if i < count then .stmt Eof.loopBody ::
        .loopNext Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody [9007199254740991-i] :: c.todo else c.todo) ∧
      u.todo = (if i < count then .stmt RootEofCode.loopBody ::
        .loopNext RootEofCode.loopPrep RootEofCode.loopTest RootEofCode.loopAnn RootEofCode.loopBody [9007199254740991-i] :: d.todo else d.todo) := by
  let testF := Task.loopTest Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody previous
  let testV := Task.loopTest RootEofCode.loopPrep RootEofCode.loopTest RootEofCode.loopAnn RootEofCode.loopBody previous
  have firstF := step_loopHead lexerS3 c (prep := Eof.loopPrep) (cond := Eof.loopTest) (body := Eof.loopBody) (previous := previous) (Eof.loop_invariants a c s count consumed i h.2.1 lower (by omega))
  have firstV := step_loopHead inlineProgram d (prep := RootEofCode.loopPrep) (cond := RootEofCode.loopTest) (body := RootEofCode.loopBody) (previous := previous) (literal_invariants h.2.2 lower (by omega))
  obtain ⟨p,q,⟨preparedF⟩,⟨preparedV⟩,prepared,tailF,tailV⟩ := preparation a s count consumed available i
    {c with todo := testF :: c.todo} {d with todo := testV :: d.todo} (at_stable c d _ _ h)
  change p.todo = Task.loopTest Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody previous :: c.todo at tailF
  change q.todo = Task.loopTest RootEofCode.loopPrep RootEofCode.loopTest RootEofCode.loopAnn RootEofCode.loopBody previous :: d.todo at tailV
  have prefixF := source_trans
    (⟨1,Steps.single firstF,Hoare.ByteEffect.refl _ _⟩ : FrozenEmit.SourcePrefix (rootWrites a) _ _) preparedF
  have prefixV := (⟨1,Steps.single firstV,Hoare.ByteEffect.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans preparedV
  have testedF := Eof.loop_condition a p s count consumed i prepared.2.1 upper slots
  have testedV := literal_condition prepared.2.2 upper slots
  by_cases inside : i < count
  · have testF : evalBool p.frame p.state Eof.loopTest = .ok true := by simpa [inside] using testedF
    have testV : evalBool q.frame q.state RootEofCode.loopTest = .ok true := by simpa [inside] using testedV
    have rankF : rankSign p.frame Eof.loopAnn.rank = .ok .unsigned := by
      have shape : Eof.loopAnn.rank = .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local "$rangeCursor326") := rfl
      rw [shape]; rfl
    have rankV : rankSign q.frame RootEofCode.loopAnn.rank = .ok .unsigned := by rw [rank_shape]; rfl
    have lastF := step_loopTest_true lexerS3 {p with todo := c.todo} (9007199254740991-i) testF
      (ann := Eof.loopAnn) (prep := Eof.loopPrep) (body := Eof.loopBody) (previous := previous)
      rfl rfl rfl rankF (Eof.loop_measure a p s count consumed i prepared.2.1 (by omega)) (by omega) decrease
    have lastV := step_loopTest_true inlineProgram {q with todo := d.todo} (9007199254740991-i) testV
      (ann := RootEofCode.loopAnn) (prep := RootEofCode.loopPrep) (body := RootEofCode.loopBody) (previous := previous)
      rfl rfl rfl rankV (literal_measure prepared.2.2 (by omega)) (by omega) decrease
    have actualF : step lexerS3 p = .next {p with todo := (.stmt Eof.loopBody ::
        .loopNext Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody [9007199254740991-i] :: c.todo)} := by
      simpa only [Split.restore_todo tailF] using lastF
    have actualV : step inlineProgram q = .next {q with todo := (.stmt RootEofCode.loopBody ::
        .loopNext RootEofCode.loopPrep RootEofCode.loopTest RootEofCode.loopAnn RootEofCode.loopBody [9007199254740991-i] :: d.todo)} := by
      simpa only [Split.restore_todo tailV] using lastV
    exact ⟨_,_,⟨source_trans prefixF ⟨1,.single actualF,.refl _ _⟩⟩,
      ⟨prefixV.trans ⟨1,.single actualV,.refl _ _⟩⟩,at_stable p q _ _ prepared,by simp [inside],by simp [inside]⟩
  · have testF : evalBool p.frame p.state Eof.loopTest = .ok false := by simpa [inside] using testedF
    have testV : evalBool q.frame q.state RootEofCode.loopTest = .ok false := by simpa [inside] using testedV
    have lastF := step_loopTest_false lexerS3 {p with todo := c.todo} testF
      (ann := Eof.loopAnn) (prep := Eof.loopPrep) (body := Eof.loopBody) (previous := previous)
    have lastV := step_loopTest_false inlineProgram {q with todo := d.todo} testV
      (ann := RootEofCode.loopAnn) (prep := RootEofCode.loopPrep) (body := RootEofCode.loopBody) (previous := previous)
    have actualF : step lexerS3 p = .next {p with todo := c.todo} := by simpa only [Split.restore_todo tailF] using lastF
    have actualV : step inlineProgram q = .next {q with todo := d.todo} := by simpa only [Split.restore_todo tailV] using lastV
    exact ⟨_,_,⟨source_trans prefixF ⟨1,.single actualF,.refl _ _⟩⟩,
      ⟨prefixV.trans ⟨1,.single actualV,.refl _ _⟩⟩,at_stable p q _ _ prepared,by simp [inside],by simp [inside]⟩

#print axioms literal_invariants
#print axioms replay
end SInline.RootEofAdmission
