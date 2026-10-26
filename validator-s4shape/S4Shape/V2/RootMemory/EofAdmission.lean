import S4Shape.V2.RootMemory.EofBody

-- @ref LLP 0002.003#118-s4-the-route — check both concrete EOF loop annotations, preparations, tests and ranks.
namespace S4Shape.V2.RootMemory.EofAdmission
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit PairedBlocks EofScalar
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem preparation (a : EntryInput) (s : LexState) (count consumed available i : Nat) :
    Block a Eof.loopPrep EofCode.loopPrep (LoopPair a s count consumed available i)
      (LoopPair a s count consumed available i) := by
  apply execute (next := s) (Eof.loop_prep_exec a s count consumed i)
    (show Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
      (EofCode.loopEnv a s count consumed i) EofCode.loopPrep =
      .ok (EofCode.loopEnv a s count consumed i,none) from rfl)
  all_goals first
    | exact fun _ _ h => ⟨h.bounded,h.credit⟩
    | simp [Eof.loopEnv,EofCode.loopEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept]

private theorem invariants_shape : EofCode.loopAnn.invariants =
  [⟨.binary .ge .unsigned (.local "$rangeCursor326") (.lit (u64 1)),⟨"lexer.lsr",322,5,[]⟩⟩] := rfl
private theorem rank_shape : EofCode.loopAnn.rank =
  .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local "$rangeCursor326") := rfl

theorem literal_invariants (reads : Inputs d (EofCode.loopEnv a s count consumed i))
    (lower : 1 ≤ i) (bound : i ≤ 5793) :
    checkClauses d.frame d.state EofCode.loopAnn.invariants = .ok none := by
  have cursor := reads ("$rangeCursor326",u64 i) (by simp [EofCode.loopEnv])
  rw [invariants_shape]
  simp (disch := omega) [checkClauses,evalBool,eval,cursor,u64,unsigned_ge,Value.asBool,
    Width.bits,Nat.mod_eq_of_lt,lower,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem literal_condition (reads : Inputs d (EofCode.loopEnv a s count consumed i))
    (upper : i ≤ count) (slots : count ≤ 5793) :
    evalBool d.frame d.state EofCode.loopTest = .ok (decide (i < count)) := by
  have cursor := reads ("$rangeCursor326",u64 i) (by simp [EofCode.loopEnv])
  have finish := reads ("$rangeEnd325",u64 count) (by simp [EofCode.loopEnv])
  simp (disch := omega) [EofCode.loop_test_shape,Eof.loop_test_shape,evalBool,eval,cursor,finish,u64,
    unsigned_lt,Value.asBool,Width.bits,Nat.mod_eq_of_lt,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem literal_measure (reads : Inputs d (EofCode.loopEnv a s count consumed i)) (bound : i ≤ 5793) :
    eval d.frame d.state EofCode.loopAnn.rank = .ok (u64 (9007199254740991-i)) := by
  have cursor := reads ("$rangeCursor326",u64 i) (by simp [EofCode.loopEnv])
  have sub := ofNat64_sub 9007199254740991 i (by omega) (by omega)
  simp [rank_shape,eval,cursor,u64,unsigned_sub,sub,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem replay (a : EntryInput) (s : LexState) (count consumed available i : Nat)
    (previous : Option (List Nat)) (lower : 1 ≤ i) (upper : i ≤ count) (slots : count ≤ 5793)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old)
    (c d : Config) (h : LoopPair a s count consumed available i c d) :
    ∃ t u,
      Nonempty (FrozenEmit.SourcePrefix (rootWrites a)
        {c with todo := .loopHead Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody previous :: c.todo} t) ∧
      Nonempty (ByteLockstep.Prefix (rootWrites a)
        {d with todo := .loopHead EofCode.loopPrep EofCode.loopTest EofCode.loopAnn EofCode.loopBody previous :: d.todo} u) ∧
      LoopPair a s count consumed available i t u ∧
      t.todo = (if i < count then .stmt Eof.loopBody ::
        .loopNext Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody [9007199254740991-i] :: c.todo else c.todo) ∧
      u.todo = (if i < count then .stmt EofCode.loopBody ::
        .loopNext EofCode.loopPrep EofCode.loopTest EofCode.loopAnn EofCode.loopBody [9007199254740991-i] :: d.todo else d.todo) := by
  let testF := Task.loopTest Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody previous
  let testV := Task.loopTest EofCode.loopPrep EofCode.loopTest EofCode.loopAnn EofCode.loopBody previous
  have firstF := step_loopHead lexerS3 c (prep := Eof.loopPrep) (cond := Eof.loopTest) (body := Eof.loopBody) (previous := previous) (Eof.loop_invariants a c s count consumed i h.2.1 lower (by omega))
  have firstV := step_loopHead shapeProgram d (prep := EofCode.loopPrep) (cond := EofCode.loopTest) (body := EofCode.loopBody) (previous := previous) (literal_invariants h.2.2 lower (by omega))
  obtain ⟨p,q,⟨preparedF⟩,⟨preparedV⟩,prepared,tailF,tailV⟩ := preparation a s count consumed available i
    {c with todo := testF :: c.todo} {d with todo := testV :: d.todo} (at_stable c d _ _ h)
  change p.todo = Task.loopTest Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody previous :: c.todo at tailF
  change q.todo = Task.loopTest EofCode.loopPrep EofCode.loopTest EofCode.loopAnn EofCode.loopBody previous :: d.todo at tailV
  have prefixF := source_trans
    (⟨1,Steps.single firstF,Hoare.ByteEffect.refl _ _⟩ : FrozenEmit.SourcePrefix (rootWrites a) _ _) preparedF
  have prefixV := (⟨1,Steps.single firstV,Hoare.ByteEffect.refl _ _⟩ : ByteLockstep.Prefix (rootWrites a) _ _).trans preparedV
  have testedF := Eof.loop_condition a p s count consumed i prepared.2.1 upper slots
  have testedV := literal_condition prepared.2.2 upper slots
  by_cases inside : i < count
  · have testF : evalBool p.frame p.state Eof.loopTest = .ok true := by simpa [inside] using testedF
    have testV : evalBool q.frame q.state EofCode.loopTest = .ok true := by simpa [inside] using testedV
    have rankF : rankSign p.frame Eof.loopAnn.rank = .ok .unsigned := by
      have shape : Eof.loopAnn.rank = .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local "$rangeCursor326") := rfl
      rw [shape]; rfl
    have rankV : rankSign q.frame EofCode.loopAnn.rank = .ok .unsigned := by rw [rank_shape]; rfl
    have lastF := step_loopTest_true lexerS3 {p with todo := c.todo} (9007199254740991-i) testF
      (ann := Eof.loopAnn) (prep := Eof.loopPrep) (body := Eof.loopBody) (previous := previous)
      rfl rfl rfl rankF (Eof.loop_measure a p s count consumed i prepared.2.1 (by omega)) (by omega) decrease
    have lastV := step_loopTest_true shapeProgram {q with todo := d.todo} (9007199254740991-i) testV
      (ann := EofCode.loopAnn) (prep := EofCode.loopPrep) (body := EofCode.loopBody) (previous := previous)
      rfl rfl rfl rankV (literal_measure prepared.2.2 (by omega)) (by omega) decrease
    have actualF : step lexerS3 p = .next {p with todo := (.stmt Eof.loopBody ::
        .loopNext Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody [9007199254740991-i] :: c.todo)} := by
      simpa only [Split.restore_todo tailF] using lastF
    have actualV : step shapeProgram q = .next {q with todo := (.stmt EofCode.loopBody ::
        .loopNext EofCode.loopPrep EofCode.loopTest EofCode.loopAnn EofCode.loopBody [9007199254740991-i] :: d.todo)} := by
      simpa only [Split.restore_todo tailV] using lastV
    exact ⟨_,_,⟨source_trans prefixF ⟨1,.single actualF,.refl _ _⟩⟩,
      ⟨prefixV.trans ⟨1,.single actualV,.refl _ _⟩⟩,at_stable p q _ _ prepared,by simp [inside],by simp [inside]⟩
  · have testF : evalBool p.frame p.state Eof.loopTest = .ok false := by simpa [inside] using testedF
    have testV : evalBool q.frame q.state EofCode.loopTest = .ok false := by simpa [inside] using testedV
    have lastF := step_loopTest_false lexerS3 {p with todo := c.todo} testF
      (ann := Eof.loopAnn) (prep := Eof.loopPrep) (body := Eof.loopBody) (previous := previous)
    have lastV := step_loopTest_false shapeProgram {q with todo := d.todo} testV
      (ann := EofCode.loopAnn) (prep := EofCode.loopPrep) (body := EofCode.loopBody) (previous := previous)
    have actualF : step lexerS3 p = .next {p with todo := c.todo} := by simpa only [Split.restore_todo tailF] using lastF
    have actualV : step shapeProgram q = .next {q with todo := d.todo} := by simpa only [Split.restore_todo tailV] using lastV
    exact ⟨_,_,⟨source_trans prefixF ⟨1,.single actualF,.refl _ _⟩⟩,
      ⟨prefixV.trans ⟨1,.single actualV,.refl _ _⟩⟩,at_stable p q _ _ prepared,by simp [inside],by simp [inside]⟩

#print axioms literal_invariants
#print axioms replay
end S4Shape.V2.RootMemory.EofAdmission
