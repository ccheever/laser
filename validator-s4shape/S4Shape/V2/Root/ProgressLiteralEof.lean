import S4Shape.V2.Root.ProgressLiteralEntryReplay

/-!
[inferred] Close EOF suppression by replaying the frozen scalar preparation
against the literal conditional. The enabled emission path remains a named row.
-- @ref LLP 0002.003#118-s4-the-route — evaluate the actual non-emitting EOF branch on both roots.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 600000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def eofSuccess : Stmt := match eof with | .ite _ _ yes _ => yes | _ => .skip

theorem eof_shape : eof = .ite (.seq .skip .skip) returnCondition eofSuccess .skip := rfl

private theorem nonzero_bits (n : Nat) (bound : n < 2^64) (nonzero : n ≠ 0) :
    BitVec.ofNat 64 n ≠ 0#64 := by
  intro equal
  have := congrArg BitVec.toNat equal
  have zero : n = 0 := by simpa [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound] using this
  exact nonzero zero

theorem frozen_eof_suppressed_exec (a : EntryInput) (s : LexState) (count consumed : Nat)
    (bound : s.nref < 2^64) (nonzero : s.nref ≠ 0) :
    Symbolic.exec LaserFragment.fn_935.locals (LaserFragment.fn_935.params.flatMap paramNames)
      Symbolic.noLengths (RootSplit.Eof.inputs a s count consumed) RootSplit.eof =
      .ok (RootSplit.Eof.preparedEnv a s count consumed,none) := by
  have bits := nonzero_bits s.nref bound nonzero
  have test : Symbolic.eval (RootSplit.Eof.preparedEnv a s count consumed) Symbolic.noLengths
      RootSplit.Eof.test = .ok (.bool false) := by
    simp [RootSplit.Eof.test_shape,Symbolic.eval,Symbolic.read,RootSplit.Eof.preparedEnv,
      u64,unsigned_eq,bits_beq,bits,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,nonzero,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rw [RootSplit.Eof.eof_shape]
  simp only [Symbolic.exec,RootSplit.Eof.preparation_exec,test,Value.asBool,
    Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.false_eq_true,↓reduceIte]

theorem literal_eof_suppressed_prefix (av : EntryInput) (d : Config)
    (todo : d.todo = outerRest)
    (test : evalBool d.frame d.state returnCondition = .ok false) :
    Nonempty (ReplayPrefix av d {d with todo := [Task.stmt returnSetup]}) := by
  let rest : List Task := [Task.stmt returnSetup]
  let branch := Task.branch returnCondition eofSuccess .skip
  let d0 := {d with todo := [Task.stmt (.seq .skip .skip),branch] ++ rest}
  let d1 := {d with todo := [Task.stmt .skip,.stmt .skip,branch] ++ rest}
  let d2 := {d with todo := [Task.stmt .skip,branch] ++ rest}
  let d3 := {d with todo := branch :: rest}
  let d4 := {d with todo := .stmt .skip :: rest}
  let d5 := {d with todo := rest}
  let p0 : ReplayPrefix av d d0 := .single av _ _
    (by simp only [step,perform,todo,outerRest,eof_shape,performStmt,Pure.pure,Except.pure]; rfl)
    (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  let p1 : ReplayPrefix av d0 d1 := .single av _ _ rfl (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  let p2 : ReplayPrefix av d1 d2 := .single av _ _ rfl (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  let p3 : ReplayPrefix av d2 d3 := .single av _ _ rfl (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  let p4 : ReplayPrefix av d3 d4 := .single av _ _
    (by simp only [step,perform,d3,branch,test]; rfl) (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  let p5 : ReplayPrefix av d4 d5 := .single av _ _ rfl (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  exact ⟨p0.trans (p1.trans (p2.trans (p3.trans (p4.trans p5))))⟩

/-- Only the zero-refusal path still owes the dedent loop and actual emit calls. -/
def EofEnabledReplay (af av : EntryInput) : Prop :=
  ∀ c d, RootSplit.Exited af c → ExitedPair af c d →
    c.frame.read c.state "s@5117.nref" = .ok (u64 0) →
    ∃ t u, RootSplit.Path af c t ∧ RootSplit.EofReady af t ∧
      Nonempty (ReplayPrefix av d u) ∧ EofPair af t u

theorem eof_suppressed (af av : EntryInput) (c d : Config)
    (exited : RootSplit.Exited af c) (paired : ExitedPair af c d)
    (suppressed : c.frame.read c.state "s@5117.nref" ≠ .ok (u64 0)) :
    ∃ t u, RootSplit.Path af c t ∧ RootSplit.EofReady af t ∧
      Nonempty (ReplayPrefix av d u) ∧ EofPair af t u := by
  obtain ⟨s,count,consumed,current,line,base,consumedBound,full,stack,budget,consumedRead,todo⟩ := exited
  have refusalRead : c.frame.read c.state "s@5117.nref" = .ok (u64 s.nref) :=
    current.2.2.2.2.1 ("s@5117.nref",u64 s.nref) (by simp [LexState.values])
  have nonzero : s.nref ≠ 0 := by intro zero; exact suppressed (zero ▸ refusalRead)
  have refusalBound : s.nref < 2^64 := by have := current.2.2.2.1.2.1; omega
  have credit : Credit af s.ntok count := by
    have lower := stack.1
    rcases budget.2.2.2 with ⟨bound,capacity⟩
    change s.ntok + ((count-1) + pendingNewline {s with base := consumed} +
      2*(af.n-consumed) + 1) ≤ 2*af.n+1 at bound
    exact ⟨by omega,capacity⟩
  have ready : RootSplit.Eof.Ready af c s count consumed count := ⟨current,stack,consumedRead,credit⟩
  let baseConfig := {c with todo := [Task.stmt RootSplit.returnSetup]}
  obtain ⟨t,checked,frame,localEff,agree⟩ := Symbolic.exec_sound lexerS3 af RootSplit.eof baseConfig
    ready.live.shape ready.live.distinct (agrees_of_inputs ready.reads) (Symbolic.noLengths_sound _ _)
    (frozen_eof_suppressed_exec af s count consumed refusalBound nonzero)
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have endTodo : t.todo = [Task.stmt RootSplit.returnSetup] := by cases checked.segment <;> assumption
  have afterReads : Inputs t (RootSplit.Eof.inputs af s count consumed) := by
    apply inputs_of_agrees agree
    intro nv member
    simp [RootSplit.Eof.inputs,LexState.values] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals simp [Symbolic.read,RootSplit.Eof.preparedEnv,RootSplit.Eof.inputs,LexState.values,
      List.find?,Option.toExcept]
  have afterReady : RootSplit.Eof.Ready af t s count consumed 0 :=
    (ready.todo _).local frame callers localEff rfl rfl ready.bounded
      (ready.shrink (Nat.zero_le _)).credit afterReads
  have effect : Effect LaserFragment.fn_935 baseConfig t (rootWrites af) :=
    (effect_of_local (Split.live_todo ready.live _) frame callers localEff).weaken (fun _ h => h.elim)
  have path : RootSplit.Path af c t := by
    have restore : {baseConfig with todo := .stmt RootSplit.eof :: baseConfig.todo} = c := Split.restore_todo todo
    simpa only [restore] using RootSplit.Eof.checked_path checked effect
  have stateInputs : Inputs t (s.values "s@5117" ++ [("count@5214",u64 count)]) := by
    intro nv member
    apply afterReady.current.2.2.2.2.1 nv
    rcases List.mem_append.mp member with state | tail
    · exact List.mem_append_left _ state
    · simp only [List.mem_singleton] at tail
      subst nv
      simp
  have resources : RootResources af t s count :=
    ⟨afterReady.current.1,afterReady.bounded,stateInputs,
      afterReady.current.2.2.2.2.2.1,afterReady.credit,afterReady.current.2.2.2.2.2.2,
      RootSplit.Eof.stack_paid afterReady.stack consumedBound (Nat.le_refl _)⟩
  have eofReady : RootSplit.EofReady af t :=
    ⟨s,count,consumed,afterReady.live,afterReady.current.2.2.1,resources,consumedBound,(fun h => (full h).2),
      afterReady.consumedRead,endTodo⟩
  have variantRefusal : d.frame.read d.state "s@5117.nref" = .ok (u64 s.nref) := by
    rw [← paired.1.reads "s@5117.nref" (by simp [headerNames,RootSplit.Observation.keep])]
    exact refusalRead
  have test : evalBool d.frame d.state returnCondition = .ok false := by
    have bits := nonzero_bits s.nref refusalBound nonzero
    simp [returnCondition,evalBool,eval,variantRefusal,u64,unsigned_eq,bits_beq,bits,
      Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt refusalBound,nonzero,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
  obtain ⟨prefix_⟩ := literal_eof_suppressed_prefix av d paired.2 test
  let u := {d with todo := [Task.stmt returnSetup]}
  refine ⟨t,u,path,eofReady,⟨prefix_⟩,?_,rfl⟩
  refine ⟨Split.live_todo paired.1.live _,paired.1.callers,?_,?_,?_⟩
  · intro name member
    rw [frame]
    exact paired.1.descriptors name member
  · intro name member
    have inHeader : name ∈ headerNames := by
      simp only [outputNames,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp [headerNames,RootSplit.Observation.keep]
    rw [← paired.1.reads name inHeader]
    simp only [outputNames,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact (afterReady.current.2.2.2.2.1 ("s@5117.ntok",u64 s.ntok) (by simp [LexState.values])).trans
        (current.2.2.2.2.1 ("s@5117.ntok",u64 s.ntok) (by simp [LexState.values])).symm
    · exact (afterReady.current.2.2.2.2.1 ("s@5117.nref",u64 s.nref) (by simp [LexState.values])).trans refusalRead.symm
    · exact (afterReady.consumedRead ("consumed@5293",u64 consumed) (by simp)).trans (consumedRead ("consumed@5293",u64 consumed) (by simp)).symm
  · intro addr member
    rw [localEff.2.1,localEff.2.2.1]
    exact paired.1.memory addr member

theorem eof_replay_of_enabled (af av : EntryInput) (enabled : EofEnabledReplay af av) : EofReplay af av := by
  intro c d exited paired
  by_cases zero : c.frame.read c.state "s@5117.nref" = .ok (u64 0)
  · exact enabled c d exited paired zero
  · exact eof_suppressed af av c d exited paired zero

#print axioms eof_suppressed
#print axioms eof_replay_of_enabled
end S4Shape.V2.RootProgress.Literal
