import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPrep
import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteArm

/-!
[inferred] Finite hex scanning preserves the outer state and spends only cursor rank.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked color-loop termination.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure ColorFrame (a : EntryInput) (finish : Nat) (c : Config) (pos : Nat) : Prop where
  source : Source a c
  live : LiveFrame LaserFragment.fn_934 c
  inputs : Inputs c (colorEnv pos finish)

theorem ColorFrame.todo (facts : ColorFrame a finish c pos) (todo : List Task) :
    ColorFrame a finish {c with todo := todo} pos := ⟨facts.source,Split.live_todo facts.live todo,facts.inputs⟩

theorem color_frame_read (facts : ColorFrame a finish c pos)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : ReadEffect quoteKeep c.frame c.state t.state)
    (cursorRead : t.frame.read t.state "i@1393" = .ok (u64 next)) : ColorFrame a finish t next := by
  refine ⟨source_of_read facts.source frame effect,read_live facts.live frame callers effect,?_⟩
  intro nv hn
  simp only [colorEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
  rcases hn with rfl | rfl
  · exact cursorRead
  · have same := effect.1.2.2.2.2.2 "end@1289" (by simp [quoteKeep,scanReadonly])
    change c.frame.read t.state "end@1289" = c.frame.read c.state "end@1289" at same
    rw [frame,same]
    exact facts.inputs ("end@1289",u64 finish) (by simp [colorEnv])

theorem color_checks (facts : ColorFrame a finish c pos) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    checkClauses c.frame c.state colorAnnotation.invariants = .ok none ∧
    checkClauses c.frame c.state colorAnnotation.rankChecks = .ok none ∧
    eval c.frame c.state colorAnnotation.rank = .ok (u64 (finish-pos)) := by
  have reads : Inputs c [("i@1393",u64 pos),("end@1289",u64 finish)] := facts.inputs
  refine ⟨clauses_transfer (by rfl) (invariant_checks facts.source pos finish ordered bound reads),
    clauses_transfer (by rfl) (rank_checks facts.source pos finish ordered bound reads),?_⟩
  have shape : colorAnnotation.rank = annotation.rank := rfl
  rw [shape]
  exact rank_value facts.source pos finish ordered bound reads

def ColorHeader (a : EntryInput) (first finish : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ pos previous, ColorFrame a finish c pos ∧ first ≤ pos ∧ pos ≤ finish ∧
    c.todo = .loopHead colorPrep colorCondition colorAnnotation colorBody previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ finish-pos < old)
def ColorDone (a : EntryInput) (first finish : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ pos, ColorFrame a finish c pos ∧ first ≤ pos ∧ pos ≤ finish ∧ c.todo = tail

theorem color_header_progress (a : EntryInput) (first finish : Nat) (tail : List Task)
    (bound : finish ≤ a.n) (c : Config) (header : ColorHeader a first finish tail c) :
    (∃ t, ReadPath lexerS3 a quoteKeep c t ∧ ColorDone a first finish tail t) ∨
    ∃ t, ReadPath lexerS3 a quoteKeep c t ∧ ColorHeader a first finish tail t ∧
      finish-quoteCurrent t < finish-quoteCurrent c := by
  obtain ⟨pos,previous,facts,lower,upper,todo,decrease⟩ := header
  have hn : a.n ≤ 16777214 := facts.source.1.1.1
  have checks := color_checks facts upper bound
  let prepBase := {c with todo := .loopTest colorPrep colorCondition colorAnnotation colorBody previous :: tail}
  have headStep := step_loopHead (prep := colorPrep) (cond := colorCondition) (ann := colorAnnotation)
    (body := colorBody) (previous := previous) lexerS3 {c with todo := tail} checks.1
  change step lexerS3 {c with todo := .loopHead colorPrep colorCondition colorAnnotation colorBody previous :: tail} =
    .next {prepBase with todo := .stmt colorPrep :: prepBase.todo} at headStep
  rw [Split.restore_todo todo] at headStep
  have headPath := ReadPath.todoStep lexerS3 a quoteKeep c headStep
  obtain ⟨out,flag,executed,cursorRead,flagRead,admit⟩ := color_prep_total a c.state.mem pos finish upper bound hn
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
    have inside := admit rfl
    let measure := finish-pos
    let bodyBase := {middle with todo := .loopNext colorPrep colorCondition colorAnnotation colorBody [measure] :: tail}
    have mc := color_checks mf upper bound
    have testStep := step_loopTest_true (prep := colorPrep) (cond := colorCondition) (ann := colorAnnotation)
      (body := colorBody) (previous := previous) lexerS3 {middle with todo := tail} measure test
      (by rfl) mc.2.1 (by rfl) (by rfl) mc.2.2 (by dsimp [measure]; omega) decrease
    change step lexerS3 {middle with todo := .loopTest colorPrep colorCondition colorAnnotation colorBody previous :: tail} =
      .next {bodyBase with todo := .stmt colorBody :: bodyBase.todo} at testStep
    rw [Split.restore_todo mtodo] at testStep
    have testPath := ReadPath.todoStep lexerS3 a quoteKeep middle testStep
    obtain ⟨last,body,frameL,effectL,agreeL⟩ := read_exec (c := bodyBase) mf.source (Split.live_todo mf.live _)
      mf.inputs (color_body_run (by omega))
    have nextRead : last.frame.read last.state "i@1393" = .ok (u64 (pos+1)) := agreeL _ _ rfl
    have lf := color_frame_read (mf.todo bodyBase.todo) frameL (quote_scope body) effectL nextRead
    have pending : last.todo = .loopNext colorPrep colorCondition colorAnnotation colorBody [measure] :: tail := by
      cases body.segment <;> assumption
    let nextConfig := {last with todo := .loopHead colorPrep colorCondition colorAnnotation colorBody (some [measure]) :: tail}
    have nextStep := step_loopNext (prep := colorPrep) (cond := colorCondition) (ann := colorAnnotation)
      (body := colorBody) (rank := [measure]) lexerS3 {last with todo := tail}
    change step lexerS3 {last with todo := .loopNext colorPrep colorCondition colorAnnotation colorBody [measure] :: tail} = .next nextConfig at nextStep
    rw [Split.restore_todo pending] at nextStep
    have nextPath := ReadPath.todoStep lexerS3 a quoteKeep last nextStep
    refine Or.inr ⟨nextConfig,prefixPath.trans (testPath.trans ((body.readPath frameL effectL).trans nextPath)),?_,?_⟩
    · exact ⟨pos+1,some [measure],lf.todo _,by omega,by omega,rfl,Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩⟩
    · change finish-quoteCurrent last < finish-quoteCurrent c
      rw [quote_current nextRead (by omega),quote_current (facts.inputs ("i@1393",u64 pos) (by simp [colorEnv])) (by omega)]
      omega
  | false =>
    have stepFalse := step_loopTest_false (prep := colorPrep) (cond := colorCondition) (ann := colorAnnotation)
      (body := colorBody) (previous := previous) lexerS3 {middle with todo := tail} test
    change step lexerS3 {middle with todo := .loopTest colorPrep colorCondition colorAnnotation colorBody previous :: tail} =
      .next {middle with todo := tail} at stepFalse
    rw [Split.restore_todo mtodo] at stepFalse
    exact Or.inl ⟨{middle with todo := tail},prefixPath.trans (ReadPath.todoStep lexerS3 a quoteKeep middle stepFalse),
      pos,mf.todo _,lower,upper,rfl⟩

theorem color_loop (a : EntryInput) (c : Config) (pos finish : Nat)
    (facts : ColorFrame a finish c pos) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ t next, Checked lexerS3 a colorLoop c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect quoteKeep c.frame c.state t.state ∧ ColorFrame a finish t next ∧ pos ≤ next ∧ next ≤ finish := by
  let initial := {c with todo := .loopHead colorPrep colorCondition colorAnnotation colorBody none :: c.todo}
  have header : ColorHeader a pos finish c.todo initial := ⟨pos,none,facts.todo _,Nat.le_refl _,ordered,rfl,Or.inl rfl⟩
  obtain ⟨t,path,next,nextFacts,lower,upper,rest⟩ := ReadPath.by_rank lexerS3 a quoteKeep
    (ColorHeader a pos finish c.todo) (fun t => finish-quoteCurrent t) (ColorDone a pos finish c.todo)
    (color_header_progress a pos finish c.todo bound) initial header
  obtain ⟨n,steps,safe,immutable,frame,callers,effect⟩ := path
  exact ⟨t,next,checked_while_from_path lexerS3 a c colorCondition ⟨n,steps,safe,immutable,frame,callers,effect⟩ rest,
    frame,effect,nextFacts,lower,upper⟩

#print axioms color_loop
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
