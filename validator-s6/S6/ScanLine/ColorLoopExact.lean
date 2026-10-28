import S6.ScanLine.ColorPrepExact
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorLoop

/-!
[inferred] Strengthen the existing finite hex walk with its unique predicate
endpoint. The proof reuses S3 checks and read paths, without branch histories.
-- @ref LLP 0002.003.001#8-the-s6-pilot — exact loop composition for the color arm.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open Hoare.CoreRules Scan ScanSplit.Quoted
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def ColorExactHeader (a : EntryInput) (first finish : Nat) (endpoint : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ pos previous, ColorFrame a finish c pos ∧ first ≤ pos ∧ pos ≤ finish ∧
    c.todo = .loopHead colorPrep colorCondition colorAnnotation colorBody previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ finish-pos < old) ∧
    cursorEnd (fun i => hexByte (byteAt a c.state.mem i)) pos finish = endpoint
def ColorExactDone (a : EntryInput) (first finish : Nat) (endpoint : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ pos, ColorFrame a finish c pos ∧ first ≤ pos ∧ pos ≤ finish ∧ c.todo = tail ∧ pos = endpoint

theorem color_exact_header_progress (a : EntryInput) (first finish : Nat) (endpoint : Nat) (tail : List Task)
    (bound : finish ≤ a.n) (c : Config) (header : ColorExactHeader a first finish endpoint tail c) :
    (∃ t, CoreRules.ReadPath lexerS3 a quoteKeep c t ∧ ColorExactDone a first finish endpoint tail t) ∨
    ∃ t, CoreRules.ReadPath lexerS3 a quoteKeep c t ∧ ColorExactHeader a first finish endpoint tail t ∧
      finish-quoteCurrent t < finish-quoteCurrent c := by
  obtain ⟨pos,previous,facts,lower,upper,todo,decrease,endpointEq⟩ := header
  have hn : a.n ≤ 16777214 := facts.source.1.1.1
  have checks := color_checks facts upper bound
  let prepBase := {c with todo := .loopTest colorPrep colorCondition colorAnnotation colorBody previous :: tail}
  have headStep := CoreRules.step_loopHead (prep := colorPrep) (cond := colorCondition) (ann := colorAnnotation)
    (body := colorBody) (previous := previous) lexerS3 {c with todo := tail} checks.1
  change step lexerS3 {c with todo := .loopHead colorPrep colorCondition colorAnnotation colorBody previous :: tail} =
    .next {prepBase with todo := .stmt colorPrep :: prepBase.todo} at headStep
  rw [Split.restore_todo todo] at headStep
  have headPath := CoreRules.ReadPath.todoStep lexerS3 a quoteKeep c headStep
  obtain ⟨out,flag,executed,cursorRead,flagRead,guardEq⟩ := color_prep_exact a c.state.mem pos finish upper bound hn
  obtain ⟨middle,prep,frame,effect,agree⟩ := read_exec (c := prepBase) facts.source (Split.live_todo facts.live _)
    facts.inputs executed
  have mf := color_frame_read (facts.todo prepBase.todo) frame (quote_scope prep) effect (agree _ _ cursorRead)
  have prefixPath := headPath.trans (prep.readPath frame effect)
  have mtodo : middle.todo = .loopTest colorPrep colorCondition colorAnnotation colorBody previous :: tail := by
    cases prep.segment <;> assumption
  have test : evalBool middle.frame middle.state colorCondition = .ok flag := by
    rw [color_condition_shape]
    change (middle.frame.read middle.state "$shortCircuitResult278" >>= Value.asBool) = _
    rw [agree _ _ flagRead]
    rfl
  cases flag with
  | true =>
    have admitted : decide (pos < finish) = true ∧ hexByte (byteAt a c.state.mem pos) = true := by
      simpa only [Bool.and_eq_true] using guardEq.symm
    have inside := of_decide_eq_true admitted.1
    let measure := finish-pos
    let bodyBase := {middle with todo := .loopNext colorPrep colorCondition colorAnnotation colorBody [measure] :: tail}
    have mc := color_checks mf upper bound
    have testStep := CoreRules.step_loopTest_true (prep := colorPrep) (cond := colorCondition) (ann := colorAnnotation)
      (body := colorBody) (previous := previous) lexerS3 {middle with todo := tail} measure test
      (by rfl) mc.2.1 (by rfl) (by rfl) mc.2.2 (by dsimp [measure]; omega) decrease
    change step lexerS3 {middle with todo := .loopTest colorPrep colorCondition colorAnnotation colorBody previous :: tail} =
      .next {bodyBase with todo := .stmt colorBody :: bodyBase.todo} at testStep
    rw [Split.restore_todo mtodo] at testStep
    have testPath := CoreRules.ReadPath.todoStep lexerS3 a quoteKeep middle testStep
    obtain ⟨last,body,frameL,effectL,agreeL⟩ := read_exec (c := bodyBase) mf.source (Split.live_todo mf.live _)
      mf.inputs (color_body_run (by omega))
    have nextRead : last.frame.read last.state "i@1393" = .ok (u64 (pos+1)) := agreeL _ _ rfl
    have lf := color_frame_read (mf.todo bodyBase.todo) frameL (quote_scope body) effectL nextRead
    have pending : last.todo = .loopNext colorPrep colorCondition colorAnnotation colorBody [measure] :: tail := by
      cases body.segment <;> assumption
    let nextConfig := {last with todo := .loopHead colorPrep colorCondition colorAnnotation colorBody (some [measure]) :: tail}
    have nextStep := CoreRules.step_loopNext (prep := colorPrep) (cond := colorCondition) (ann := colorAnnotation)
      (body := colorBody) (rank := [measure]) lexerS3 {last with todo := tail}
    change step lexerS3 {last with todo := .loopNext colorPrep colorCondition colorAnnotation colorBody [measure] :: tail} = .next nextConfig at nextStep
    rw [Split.restore_todo pending] at nextStep
    have nextPath := CoreRules.ReadPath.todoStep lexerS3 a quoteKeep last nextStep
    refine Or.inr ⟨nextConfig,prefixPath.trans (testPath.trans ((body.readPath frameL effectL).trans nextPath)),?_,?_⟩
    · refine ⟨pos+1,some [measure],lf.todo _,by omega,by omega,rfl,Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩,?_⟩
      have same : nextConfig.state.mem = c.state.mem := effectL.1.2.1.trans effect.1.2.1
      rw [same,←cursor_end_next inside admitted.2]
      exact endpointEq
    · change finish-quoteCurrent last < finish-quoteCurrent c
      rw [quote_current nextRead (by omega),quote_current (facts.inputs ("i@1393",u64 pos) (by simp [colorEnv])) (by omega)]
      omega
  | false =>
    have stepFalse := CoreRules.step_loopTest_false (prep := colorPrep) (cond := colorCondition) (ann := colorAnnotation)
      (body := colorBody) (previous := previous) lexerS3 {middle with todo := tail} test
    change step lexerS3 {middle with todo := .loopTest colorPrep colorCondition colorAnnotation colorBody previous :: tail} =
      .next {middle with todo := tail} at stepFalse
    rw [Split.restore_todo mtodo] at stepFalse
    refine Or.inl ⟨{middle with todo := tail},prefixPath.trans (CoreRules.ReadPath.todoStep lexerS3 a quoteKeep middle stepFalse),
      pos,mf.todo _,lower,upper,rfl,?_⟩
    have stop : (decide (pos < finish) && hexByte (byteAt a c.state.mem pos)) = false := guardEq.symm
    exact (cursor_end_stop stop upper).symm.trans endpointEq

theorem color_loop_exact (a : EntryInput) (c : Config) (pos finish : Nat)
    (facts : ColorFrame a finish c pos) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ t, CoreRules.Checked lexerS3 a colorLoop c .normal [] t ∧ t.frame = c.frame ∧
      CoreRules.ReadEffect quoteKeep c.frame c.state t.state ∧ ColorFrame a finish t (cursorEnd (fun i => hexByte (byteAt a c.state.mem i)) pos finish) := by
  let initial := {c with todo := .loopHead colorPrep colorCondition colorAnnotation colorBody none :: c.todo}
  have header : ColorExactHeader a pos finish (cursorEnd (fun i => hexByte (byteAt a c.state.mem i)) pos finish) c.todo initial := ⟨pos,none,facts.todo _,Nat.le_refl _,ordered,rfl,Or.inl rfl,rfl⟩
  obtain ⟨t,path,next,nextFacts,lower,upper,rest,equal⟩ := CoreRules.ReadPath.by_rank lexerS3 a quoteKeep
    (ColorExactHeader a pos finish (cursorEnd (fun i => hexByte (byteAt a c.state.mem i)) pos finish) c.todo) (fun t => finish-quoteCurrent t) (ColorExactDone a pos finish (cursorEnd (fun i => hexByte (byteAt a c.state.mem i)) pos finish) c.todo)
    (color_exact_header_progress a pos finish _ c.todo bound) initial header
  obtain ⟨n,steps,safe,immutable,frame,callers,effect⟩ := path
  subst next
  exact ⟨t,CoreRules.checked_while_from_path lexerS3 a c colorCondition ⟨n,steps,safe,immutable,frame,callers,effect⟩ rest,
    frame,effect,nextFacts⟩


#print axioms color_loop_exact
end S6.ScanLine
