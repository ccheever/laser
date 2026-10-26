import S4Shape.V2.Prep.RootEofSyntax
import S4Shape.V2.Prep.RootEofCheckpoint
import S4Shape.V2.Prep.OuterSteps
import Validator.Showcase.LexerCore.Composition

-- @ref LLP 0002.003#118-s4-the-route — reuse the complete S3 root stage path up to the mandatory EOF refusal test and retain its checked branch decision.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

structure RootEofGate (a : EntryInput) (entry : Config) where
  before : Config
  after : Config
  state : LexState
  count : Nat
  consumed : Nat
  steps : Nat
  reached : Steps lexerS3 steps {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} before
  frame : before.frame = entry.frame
  callers : before.callers = []
  pending : before.todo = .stmt (.assign "$equalityRight321" (.lit (u64 0))) ::
    .branch Eof.test Eof.success .skip :: .stmt returnSetup :: entry.todo
  next : step lexerS3 before = .next after
  afterTodo : after.todo = .branch Eof.test Eof.success .skip :: .stmt returnSetup :: entry.todo
  afterFrame : after.frame = entry.frame
  ready : Eof.Ready a after state count consumed count
  line : state.line ≤ a.n
  test : evalBool after.frame after.state Eof.test = .ok (decide (state.nref = 0))

 theorem root_eof_gate (pre : RootPre a entry) : Nonempty (RootEofGate a entry) := by
  obtain ⟨head,initialized,inv,base,count0,previous⟩ := root_initialization a entry pre
  obtain ⟨e,loop,exited⟩ := outer_assembled a (physical_line_step a (helper_summaries a))
    (snapshot_step a (helper_summaries a))
    (indentation_scan_step a (helper_summaries a) (scan_line_summary a (helper_summaries a)))
    (refusal_recovery_step a) (structural_success_step a (helper_summaries a)) head inv
  have prefix_ := initialized.trans loop
  obtain ⟨s,count,consumed,current,line,baseBound,consumedBound,full,stack,budget,consumedRead,eTodo⟩ := exited
  have credit : Credit a s.ntok count := by
    have lower := stack.1
    rcases budget.2.2.2 with ⟨bound,capacity⟩
    change s.ntok+((count-1)+pendingNewline {s with base := consumed}+2*(a.n-consumed)+1) ≤ 2*a.n+1 at bound
    exact ⟨by omega,capacity⟩
  have ready : Eof.Ready a e s count consumed count := ⟨current,stack,consumedRead,credit⟩
  have entryTodo : entry.todo = [.stmt LaserFragment.fn_935.body] := by
    obtain ⟨_,m,contract,started⟩ := pre
    rw [RootSplit.Init.entry_config started]
    rfl
  have entryCallers : entry.callers = [] := by
    obtain ⟨_,m,contract,started⟩ := pre
    rw [RootSplit.Init.entry_config started]
    rfl
  have initial : outerSuffix entry.todo entry = {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} := by
    simp only [outerSuffix,entryCallers,outerCallers,List.isEmpty_nil,ite_true,entryTodo,List.cons_append,List.nil_append]
  let suffix := .stmt returnSetup :: entry.todo
  let baseConfig := {e with todo := suffix}
  let prepBase := {e with todo := .branch Eof.test Eof.success .skip :: suffix}
  let firstBase := {e with todo := .stmt (.assign "$equalityRight321" (.lit (u64 0))) :: prepBase.todo}
  have extended : outerSuffix entry.todo e = {baseConfig with todo := .stmt eof :: baseConfig.todo} := by
    simp only [outerSuffix,current.2.2.1,outerCallers,List.isEmpty_nil,ite_true,eTodo,outerRest,
      baseConfig,suffix,List.cons_append,List.nil_append]
  have prefixPath : Steps lexerS3 prefix_.count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo}
      {baseConfig with todo := .stmt eof :: baseConfig.todo} := by
    rw [← initial,← extended]
    exact steps_outerSuffix prefix_.steps
  have entryPrep : Steps lexerS3 2 {baseConfig with todo := .stmt eof :: baseConfig.todo}
      {firstBase with todo := .stmt (.assign "$equalityLeft320" (.local "s@5117.nref")) :: firstBase.todo} := by
    have firstStep : step lexerS3 {baseConfig with todo := .stmt eof :: baseConfig.todo} =
        .next {prepBase with todo := .stmt Eof.preparation :: prepBase.todo} := by
      simp only [eof,Eof.eof_shape]
      rfl
    have secondStep := step_seq lexerS3 prepBase (.assign "$equalityLeft320" (.local "s@5117.nref"))
      (.assign "$equalityRight321" (.lit (u64 0)))
    rw [←Eof.prep_shape] at secondStep
    exact (Steps.single firstStep).trans (Steps.single secondStep)
  let env := ("$equalityLeft320",u64 s.nref)::Eof.inputs a s count consumed
  have firstExec : CoreRules.Symbolic.exec LaserFragment.fn_935.locals Eof.scalarKeep CoreRules.Symbolic.noLengths
      (Eof.inputs a s count consumed) (.assign "$equalityLeft320" (.local "s@5117.nref")) = .ok (env,none) := by
    apply CoreRules.Symbolic.pure_assign (value := u64 s.nref) _ (by rfl) (by decide +kernel) rfl
    simp [CoreRules.Symbolic.eval,CoreRules.Symbolic.read,Eof.inputs,LexState.values,Option.toExcept]
  obtain ⟨p,first,pReady,pEffect,pAgree⟩ := Eof.scalar (c := firstBase) (ready.todo _) ready.reads firstExec
    rfl rfl ready.bounded ready.credit (by simp [env,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have pTodo : p.todo = .stmt (.assign "$equalityRight321" (.lit (u64 0))) ::
      .branch Eof.test Eof.success .skip :: suffix := by cases first.segment; assumption
  obtain ⟨b,binding,decl⟩ := CoreRules.binding_of_decl pReady.live.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "$equalityRight321") =
      some ⟨"$equalityRight321",.int .w64 .unsigned .size,"$equalityRight321"⟩ from rfl)
  have write : p.frame.write p.state "$equalityRight321" (u64 0) = .ok (p.state.setCell b.cell (u64 0)) := by
    simp [Frame.write,binding,decl,u64,Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,Bind.bind,Except.bind,Pure.pure,Except.pure]
  let q := {p with state := p.state.setCell b.cell (u64 0),todo := .branch Eof.test Eof.success .skip :: suffix}
  have next : step lexerS3 p = .next q := by
    simp only [step,perform,pTodo,performStmt,eval,write,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rfl
  have effect : CoreRules.LocalEffect p.frame Eof.keep p.state q.state :=
    CoreRules.localEffect_setCell pReady.live.distinct binding (by simp [Eof.keep,LexState.names])
  have agree : CoreRules.Symbolic.Agrees q.frame q.state (Eof.preparedEnv a s count consumed) :=
    CoreRules.Symbolic.agrees_cons pAgree pReady.live.distinct binding
  have qReads : Inputs q (Eof.inputs a s count consumed) := inputs_of_agrees agree
    (by simp [Eof.preparedEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have qReady : Eof.Ready a q s count consumed count :=
    pReady.local rfl rfl effect rfl rfl pReady.bounded pReady.credit qReads
  have reached := prefixPath.trans (entryPrep.trans first.segment.path)
  have frame : p.frame = entry.frame := pEffect.1.trans prefix_.effect.1
  refine ⟨⟨p,q,s,count,consumed,_,reached,frame,pReady.current.2.2.1,pTodo,next,rfl,frame,qReady,line,?_⟩⟩
  exact Eof.conditional_test a q s count consumed agree qReady.bounded.2.1

#print axioms root_eof_gate
end S4Shape.Callee
