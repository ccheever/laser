import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteFrame

/-!
[inferred] Well-founded execution of the quote loop, including its real break and refusal exits.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite checked inner-loop paths.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false

def quoteCurrent (c : Config) : Nat :=
  match c.frame.read c.state "i@1393" with | .ok (.bits .w64 value) => value.toNat | _ => 0

theorem quote_current (read : c.frame.read c.state "i@1393" = .ok (u64 pos)) (bound : pos < 2^64) :
    quoteCurrent c = pos := by
  simp only [quoteCurrent,read,u64]
  exact Nat.mod_eq_of_lt bound

def QuoteHeader (a : EntryInput) (first finish : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ pos previous, QuoteFrame a finish c pos ∧ first ≤ pos ∧ pos ≤ finish ∧
    c.todo = .loopHead quotePrep quoteCondition quoteAnnotation quoteBody previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ finish-pos < old)

def QuoteDone (a : EntryInput) (first finish : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ pos, first ≤ pos ∧ pos ≤ finish ∧ Source a c ∧ LiveFrame LaserFragment.fn_934 c ∧
    Inputs c [("i@1393",u64 pos),("end@1289",u64 finish)] ∧
    ((∃ closed, Inputs c [("closed@2835",.bool closed)] ∧ c.todo = tail) ∨
      ∃ es rest, c.todo = .stmt (.ret es) :: rest ∧ evalList c.frame c.state es = .ok [u32 4])

theorem quote_header_progress (a : EntryInput) (first finish : Nat) (tail : List Task)
    (bound : finish ≤ a.n) (c : Config) (header : QuoteHeader a first finish tail c) :
    (∃ t, ReadPath lexerS3 a quoteKeep c t ∧ QuoteDone a first finish tail t) ∨
    ∃ t, ReadPath lexerS3 a quoteKeep c t ∧ QuoteHeader a first finish tail t ∧
      finish-quoteCurrent t < finish-quoteCurrent c := by
  obtain ⟨pos,previous,facts,lower,upper,todo,decrease⟩ := header
  have hn : a.n ≤ 16777214 := facts.source.1.1.1
  have checks := quote_checks facts.source pos finish upper bound (quote_frame_reads facts)
  let prepBase := {c with todo := .loopTest quotePrep quoteCondition quoteAnnotation quoteBody previous :: tail}
  have headStep := step_loopHead (prep := quotePrep) (cond := quoteCondition) (ann := quoteAnnotation)
    (body := quoteBody) (previous := previous) lexerS3 {c with todo := tail} checks.1
  change step lexerS3 {c with todo := .loopHead quotePrep quoteCondition quoteAnnotation quoteBody previous :: tail} =
    .next {prepBase with todo := .stmt quotePrep :: prepBase.todo} at headStep
  rw [Split.restore_todo todo] at headStep
  have headPath := ReadPath.todoStep lexerS3 a quoteKeep c headStep
  obtain ⟨middle,prepared,frame,effect,mFacts,test⟩ := quote_prepare (c := prepBase) (facts.todo _) upper bound
  have prefixPath := headPath.trans (prepared.readPath frame effect)
  have mtodo : middle.todo = .loopTest quotePrep quoteCondition quoteAnnotation quoteBody previous :: tail := by
    cases prepared.segment <;> assumption
  by_cases inside : pos < finish
  · have truth : evalBool middle.frame middle.state quoteCondition = .ok true := by simpa only [inside,decide_true] using test
    let measure := finish-pos
    let bodyBase := {middle with todo := .loopNext quotePrep quoteCondition quoteAnnotation quoteBody [measure] :: tail}
    have middleChecks := quote_checks mFacts.source pos finish upper bound (quote_frame_reads mFacts)
    have testStep := step_loopTest_true (prep := quotePrep) (cond := quoteCondition) (ann := quoteAnnotation)
      (body := quoteBody) (previous := previous) lexerS3 {middle with todo := tail} measure truth
      (by rfl) middleChecks.2.1 (by rfl) (by rfl) middleChecks.2.2 (by dsimp [measure]; omega) decrease
    change step lexerS3 {middle with todo := .loopTest quotePrep quoteCondition quoteAnnotation quoteBody previous :: tail} =
      .next {bodyBase with todo := .stmt quoteBody :: bodyBase.todo} at testStep
    rw [Split.restore_todo mtodo] at testStep
    have testPath := ReadPath.todoStep lexerS3 a quoteKeep middle testStep
    obtain ⟨out,flow,executed,next,advance,nextBound,cursorRead,flowPost⟩ :=
      quote_body_total a middle.state.mem pos finish inside bound hn
    obtain ⟨last,bodyPath,lastFrame,lastEffect,agree,stack⟩ :=
      quote_exec (c := bodyBase) (mFacts.todo _) mFacts.inputs executed
    have prefixBody := prefixPath.trans (testPath.trans (bodyPath.readPath lastFrame lastEffect))
    have nextRead : last.frame.read last.state "i@1393" = .ok (u64 next) := agree _ _ cursorRead
    have endRead : last.frame.read last.state "end@1289" = .ok (u64 finish) := by
      have preserved := lastEffect.1.2.2.2.2.2 "end@1289" (by simp [quoteKeep,scanReadonly])
      change bodyBase.frame.read last.state "end@1289" = bodyBase.frame.read bodyBase.state "end@1289" at preserved
      rw [lastFrame,preserved]
      exact mFacts.inputs ("end@1289",u64 finish) (by simp [quoteEnv])
    have lastReads : Inputs last [("i@1393",u64 next),("end@1289",u64 finish)] := by
      intro nv hm
      simp only [List.mem_cons,List.mem_nil_iff,or_false] at hm
      rcases hm with rfl | rfl <;> assumption
    have callers : last.callers = bodyBase.callers := quote_scope bodyPath
    have ghostLive : LiveFrame LaserFragment.fn_934 {last with state := {last.state with accesses := bodyBase.state.accesses}} :=
      mFacts.live.local lastFrame callers lastEffect.1
    have lastLive : LiveFrame LaserFragment.fn_934 last :=
      mFacts.live.after lastFrame callers (Nat.le_of_eq (show last.state.nextCell = middle.state.nextCell from lastEffect.1.1).symm) ghostLive.fresh
    have lastSource : Source a last := source_of_read mFacts.source lastFrame lastEffect
    rcases flowPost with ⟨normal,closedRead⟩ | ⟨breaking,closedRead⟩ | returned
    · subst flow
      have nextFacts := quote_frame_read (mFacts.todo bodyBase.todo) lastFrame callers lastEffect nextRead (agree _ _ closedRead)
      have pending : last.todo = .loopNext quotePrep quoteCondition quoteAnnotation quoteBody [measure] :: tail := by
        cases bodyPath.segment <;> assumption
      let nextConfig := {last with todo := .loopHead quotePrep quoteCondition quoteAnnotation quoteBody (some [measure]) :: tail}
      have stepNext := step_loopNext (prep := quotePrep) (cond := quoteCondition) (ann := quoteAnnotation)
        (body := quoteBody) (rank := [measure]) lexerS3 {last with todo := tail}
      change step lexerS3 {last with todo := .loopNext quotePrep quoteCondition quoteAnnotation quoteBody [measure] :: tail} =
        .next nextConfig at stepNext
      rw [Split.restore_todo pending] at stepNext
      have nextPath := ReadPath.todoStep lexerS3 a quoteKeep last stepNext
      refine Or.inr ⟨nextConfig,prefixBody.trans nextPath,?_,?_⟩
      · exact ⟨next,some [measure],nextFacts.todo _,by omega,nextBound,rfl,Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩⟩
      · change finish-quoteCurrent last < finish-quoteCurrent c
        rw [quote_current nextRead (by omega),quote_current (facts.inputs ("i@1393",u64 pos) (by simp [quoteEnv])) (by omega)]
        omega
    · subst flow
      obtain ⟨remaining,pending⟩ : ∃ remaining, last.todo = .stmt .breakLoop :: remaining := by
        cases bodyPath.segment <;> exact ⟨_,by assumption⟩
      have nearest : loopExit false remaining = .ok (.loopBreak quoteAnnotation :: tail) := by
        simpa only [pending,bodyBase,loopExit,Bool.false_eq_true,↓reduceIte,Pure.pure,Except.pure] using stack false
      let atBreak := {last with todo := .loopBreak quoteAnnotation :: tail}
      have breakStep : step lexerS3 last = .next atBreak := by
        have h := step_breakLoop lexerS3 {last with todo := []} nearest
        simpa only [←pending] using h
      have breakPath := ReadPath.todoStep lexerS3 a quoteKeep last breakStep
      have invariant := (quote_checks lastSource next finish nextBound bound lastReads).1
      have leave := step_loopBreak (ann := quoteAnnotation) lexerS3 {last with todo := tail} invariant
      have leavePath := ReadPath.todoStep lexerS3 a quoteKeep atBreak leave
      refine Or.inl ⟨{last with todo := tail},prefixBody.trans (breakPath.trans leavePath),next,
        by omega,nextBound,lastSource,Split.live_todo lastLive _,lastReads,Or.inl ⟨true,?_,rfl⟩⟩
      intro nv hn
      simp only [List.mem_singleton] at hn
      subst nv
      exact agree _ _ closedRead
    · subst flow
      obtain ⟨es,remaining,pending,value⟩ : ∃ es remaining,
          last.todo = .stmt (.ret es) :: remaining ∧ evalList last.frame last.state es = .ok [u32 4] := by
        cases bodyPath.segment <;> exact ⟨_,_,by assumption,by assumption⟩
      exact Or.inl ⟨last,prefixBody,next,by omega,nextBound,lastSource,lastLive,lastReads,
        Or.inr ⟨es,remaining,pending,value⟩⟩
  · have falseTest : evalBool middle.frame middle.state quoteCondition = .ok false := by simpa only [inside,decide_false] using test
    have falseStep := step_loopTest_false (prep := quotePrep) (cond := quoteCondition) (ann := quoteAnnotation)
      (body := quoteBody) (previous := previous) lexerS3 {middle with todo := tail} falseTest
    change step lexerS3 {middle with todo := .loopTest quotePrep quoteCondition quoteAnnotation quoteBody previous :: tail} =
      .next {middle with todo := tail} at falseStep
    rw [Split.restore_todo mtodo] at falseStep
    have falsePath := ReadPath.todoStep lexerS3 a quoteKeep middle falseStep
    refine Or.inl ⟨{middle with todo := tail},prefixPath.trans falsePath,pos,lower,upper,
      mFacts.source,Split.live_todo mFacts.live _,quote_frame_reads (c := middle) mFacts,Or.inl ⟨false,?_,rfl⟩⟩
    intro nv hn
    simp only [List.mem_singleton] at hn
    subst nv
    exact mFacts.inputs ("closed@2835",.bool false) (by simp [quoteEnv])

def QuoteLoopOutcome (a : EntryInput) (first finish : Nat) (tail : List Task)
    (exit : ControlExit) (values : List Value) (c : Config) : Prop :=
  ∃ pos, first ≤ pos ∧ pos ≤ finish ∧ Source a c ∧ LiveFrame LaserFragment.fn_934 c ∧
    Inputs c [("i@1393",u64 pos),("end@1289",u64 finish)] ∧
    ((exit = .normal ∧ values = [] ∧ c.todo = tail ∧ ∃ closed, Inputs c [("closed@2835",.bool closed)]) ∨
      (exit = .returned ∧ values = [u32 4]))

theorem quote_loop (a : EntryInput) (c : Config) (pos finish : Nat)
    (facts : QuoteFrame a finish c pos) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ t exit values, Checked lexerS3 a quoteLoop c exit values t ∧ t.frame = c.frame ∧
      ReadEffect quoteKeep c.frame c.state t.state ∧ QuoteLoopOutcome a pos finish c.todo exit values t := by
  let initial := {c with todo := .loopHead quotePrep quoteCondition quoteAnnotation quoteBody none :: c.todo}
  have header : QuoteHeader a pos finish c.todo initial := ⟨pos,none,facts.todo _,Nat.le_refl _,ordered,rfl,Or.inl rfl⟩
  obtain ⟨t,path,done⟩ := ReadPath.by_rank lexerS3 a quoteKeep
    (QuoteHeader a pos finish c.todo) (fun t => finish-quoteCurrent t) (QuoteDone a pos finish c.todo)
    (quote_header_progress a pos finish c.todo bound) initial header
  obtain ⟨n,steps,safe,immutable,frame,callers,effect⟩ := path
  have opening := step_while lexerS3 c quotePrep quoteBody quoteCondition quoteAnnotation
  have allSteps : Steps lexerS3 (n+1) {c with todo := .stmt quoteLoop :: c.todo} t := by
    rw [quote_loop_shape]
    exact .cons opening steps
  have allSafe : AccessSafe lexerS3 a (n+1) {c with todo := .stmt quoteLoop :: c.todo} := by
    rw [quote_loop_shape,AccessSafe,opening]
    exact ⟨Or.inl rfl,safe⟩
  rcases done with ⟨last,lower,upper,src,live,reads,normal | returned⟩
  · obtain ⟨closed,closedRead,rest⟩ := normal
    exact ⟨t,.normal,[],⟨n+1,.normal allSteps rest callers,allSafe,immutable⟩,frame,effect,
      last,lower,upper,src,live,reads,Or.inl ⟨rfl,rfl,rest,closed,closedRead⟩⟩
  · obtain ⟨es,rest,pending,value⟩ := returned
    exact ⟨t,.returned,[u32 4],⟨n+1,.returned allSteps pending callers value,allSafe,immutable⟩,frame,effect,
      last,lower,upper,src,live,reads,Or.inr ⟨rfl,rfl⟩⟩

#print axioms quote_loop
#print axioms quote_header_progress
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
