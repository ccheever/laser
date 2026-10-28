import S6.ScanLine.QuoteJoint
import S6.ScanLine.LoopValues
import S6.ScanLine.LoopPrefix
import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteLoop

/-!
[inferred] One rank induction pairs both machines throughout the quoted loop.
It checks invariants on normal/break exits and carries returns past the loop.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared nested-loop assembly, with no branch histories.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open Hoare.CoreRules Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {c : Config} {s : Scope} {pos finish : Nat}
variable {previous : Option (List Nat)} {tail : List Task}

def PendingReturn (values : List Value) (c : Config) : Prop :=
  ∃ es rest, c.todo = .stmt (.ret es) :: rest ∧ evalList c.frame c.state es = .ok values

def QuoteLoopResult (a : EntryInput) (c : Config) (s : Scope) (pos finish : Nat)
    (tail : List Task) (previous : Option (List Nat)) : Prop :=
  ∃ (t : Config) (final : Scope) (next : Nat) (flag : Bool)
      (irFlow : CoreRules.Symbolic.Flow) (sourceFlow : Surface.Flow),
    CoreRules.ReadPath lexerS3 a quoteKeep c t ∧
    SharedStateAgree scanLineFn c.frame t.state final.context ∧
    QuoteScope a final next finish flag ∧
    t.frame.read t.state "i@1393" = .ok (u64 next) ∧
    t.frame.read t.state "end@1289" = .ok (u64 finish) ∧
    t.frame.read t.state "closed@2835" = .ok (.bool flag) ∧
    pos ≤ next ∧ next ≤ finish ∧
    ((irFlow = .normal ∧ t.todo = tail) ∨ (irFlow = .returned [u32 4] ∧ PendingReturn [u32 4] t)) ∧
    Flows irFlow sourceFlow ∧
    LoopPrefix fullLayouts fullProgram S6.ScanLine.condition S6.ScanLine.invariants S6.ScanLine.rank
      S6.ScanLine.quoteBody (sourcePrevious previous) s sourceFlow final ∧ LocalEffect quotePrivate s final

theorem quote_header_joint (facts : QuoteFrame a finish c pos) (header : QuoteScope a s pos finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n)
    (todo : c.todo = .loopHead quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody previous :: tail)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ finish-pos < old) :
    QuoteLoopResult a c s pos finish tail previous := by
  suffices ∀ n (c : Config) (s : Scope) (pos : Nat) (previous : Option (List Nat)),
      finish-pos = n → QuoteFrame a finish c pos → QuoteScope a s pos finish →
      SharedStateAgree scanLineFn c.frame c.state s.context → pos ≤ finish →
      c.todo = .loopHead quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody previous :: tail →
      (previous = none ∨ ∃ old, previous = some [old] ∧ finish-pos < old) →
      QuoteLoopResult a c s pos finish tail previous by
    exact this _ c s pos previous rfl facts header shared ordered todo decrease
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro c s pos previous rankEq facts header shared ordered todo decrease
    have maxInput := header.view.maxInput
    have checks := quote_checks facts.source pos finish ordered bound (quote_frame_reads facts)
    let prepBase := {c with todo := .loopTest quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody previous :: tail}
    have headStep := CoreRules.step_loopHead (prep := quotePrep) (cond := quoteCondition) (ann := quoteAnnotation)
      (body := ScanSplit.Quoted.quoteBody) (previous := previous) lexerS3 {c with todo := tail} checks.1
    change step lexerS3 {c with todo := .loopHead quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody previous :: tail} =
      .next {prepBase with todo := .stmt quotePrep :: prepBase.todo} at headStep
    rw [Split.restore_todo todo] at headStep
    have headPath := CoreRules.ReadPath.todoStep lexerS3 a quoteKeep c headStep
    obtain ⟨middle,prepared,frame,effect,mFacts,test⟩ := quote_prepare (c := prepBase) (facts.todo _) ordered bound
    have prefixPath := headPath.trans (prepared.readPath frame effect)
    have mtodo : middle.todo = .loopTest quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody previous :: tail := by
      cases prepared.segment <;> assumption
    have middleShared : SharedStateAgree scanLineFn middle.frame middle.state s.context := by
      rw [frame]
      exact shared_read_effect shared (restrict_read effect (fun _ member => List.mem_append_left _ member))
    have stest := loop_test header ordered bound
    have srank := loop_rank header ordered bound
    have integer := Surface.size_asInt (finish-pos) (by have := header.view.maxInput; omega)
    have sdecrease := source_previous_valid decrease
    by_cases inside : pos < finish
    · have truth : evalBool middle.frame middle.state quoteCondition = .ok true := by simpa only [inside,decide_true] using test
      have sourceTest : ExprPath fullLayouts fullProgram S6.ScanLine.condition s (.bool true) s :=
        expr_result stest (by simp [inside])
      let measure := finish-pos
      let bodyBase := {middle with todo := .loopNext quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody [measure] :: tail}
      have middleChecks := quote_checks mFacts.source pos finish ordered bound (quote_frame_reads mFacts)
      have testStep := CoreRules.step_loopTest_true (prep := quotePrep) (cond := quoteCondition) (ann := quoteAnnotation)
        (body := ScanSplit.Quoted.quoteBody) (previous := previous) lexerS3 {middle with todo := tail} measure truth
        (by rfl) middleChecks.2.1 (by rfl) (by rfl) middleChecks.2.2 (by dsimp [measure]; omega) decrease
      change step lexerS3 {middle with todo := .loopTest quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody previous :: tail} =
        .next {bodyBase with todo := .stmt ScanSplit.Quoted.quoteBody :: bodyBase.todo} at testStep
      rw [Split.restore_todo mtodo] at testStep
      have testPath := CoreRules.ReadPath.todoStep lexerS3 a quoteKeep middle testStep
      obtain ⟨last,after_,next,mode,sourceMode,flag,bodyChecked,lastFrame,lastCallers,lastEffect,stack,sourceBody,
        flows,bodyShared,progress,nextBound,cursorRead,closedRead,afterHeader,flags,bodyScopeEffect⟩ :=
        quote_body_joint (c := bodyBase) (mFacts.todo _) header middleShared inside bound
      have prefixBody := prefixPath.trans (testPath.trans (bodyChecked.readPath lastFrame lastEffect))
      have endRead : last.frame.read last.state "end@1289" = .ok (u64 finish) := by
        have same : bodyBase.frame.read last.state "end@1289" = bodyBase.frame.read bodyBase.state "end@1289" :=
          lastEffect.1.2.2.2.2.2 "end@1289" (by simp [quoteKeep,Scan.scanReadonly])
        rw [lastFrame,same]
        exact mFacts.inputs ("end@1289",u64 finish) (by simp [quoteEnv])
      cases flows with
      | normal =>
        have flagEq : flag = false := by simpa using flags
        subst flag
        have lastFacts := quote_frame_read (mFacts.todo bodyBase.todo) lastFrame lastCallers lastEffect cursorRead closedRead
        have pending : last.todo = .loopNext quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody [measure] :: tail := by
          cases bodyChecked.segment <;> assumption
        let nextConfig := {last with todo := .loopHead quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody (some [measure]) :: tail}
        have stepNext := CoreRules.step_loopNext (prep := quotePrep) (cond := quoteCondition) (ann := quoteAnnotation)
          (body := ScanSplit.Quoted.quoteBody) (rank := [measure]) lexerS3 {last with todo := tail}
        change step lexerS3 {last with todo := .loopNext quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody [measure] :: tail} = .next nextConfig at stepNext
        rw [Split.restore_todo pending] at stepNext
        have nextPath := prefixBody.trans (CoreRules.ReadPath.todoStep lexerS3 a quoteKeep last stepNext)
        have nextShared : SharedStateAgree scanLineFn nextConfig.frame nextConfig.state after_.context := by
          change SharedStateAgree scanLineFn last.frame last.state after_.context
          rw [lastFrame]
          exact bodyShared
        obtain ⟨t,final,end_,flag,mode,sourceMode,path,finalShared,finalHeader,iRead,eRead,cRead,lower,upper,outcome,flowEq,sourceLoop,loopScopeEffect⟩ :=
          ih (finish-next) (by omega) nextConfig after_ next (some [measure]) rfl (lastFacts.todo _) afterHeader nextShared nextBound rfl
            (Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩)
        refine ⟨t,final,end_,flag,mode,sourceMode,nextPath.trans path,?_,finalHeader,iRead,eRead,cRead,by omega,upper,outcome,flowEq,?_,bodyScopeEffect.trans loopScopeEffect⟩
        · have same : nextConfig.frame = c.frame := lastFrame.trans frame
          simpa only [same] using finalShared
        · exact LoopPrefix.next sourceTest srank integer sdecrease sourceBody (Or.inl rfl)
            (loop_invariants afterHeader nextBound bound) sourceLoop
      | breakLoop =>
        have flagEq : flag = true := by simpa using flags
        subst flag
        obtain ⟨remaining,pending⟩ : ∃ remaining, last.todo = .stmt .breakLoop :: remaining := by
          cases bodyChecked.segment <;> exact ⟨_,by assumption⟩
        have nearest : loopExit false remaining = .ok (.loopBreak quoteAnnotation :: tail) := by
          simpa only [pending,bodyBase,loopExit,Bool.false_eq_true,↓reduceIte,Pure.pure,Except.pure] using stack false
        let atBreak := {last with todo := .loopBreak quoteAnnotation :: tail}
        have breakStep : step lexerS3 last = .next atBreak := by
          have h := CoreRules.step_breakLoop lexerS3 {last with todo := []} nearest
          simpa only [←pending] using h
        have breakPath := CoreRules.ReadPath.todoStep lexerS3 a quoteKeep last breakStep
        have lastSource := Scan.source_of_read (mFacts.todo bodyBase.todo).source lastFrame lastEffect
        have reads : Inputs last [("i@1393",u64 next),("end@1289",u64 finish)] := by
          intro nv member
          simp only [List.mem_cons,List.not_mem_nil,or_false] at member
          rcases member with rfl | rfl <;> assumption
        have invariant := (quote_checks lastSource next finish nextBound bound reads).1
        have leave := CoreRules.step_loopBreak (ann := quoteAnnotation) lexerS3 {last with todo := tail} invariant
        have leavePath := CoreRules.ReadPath.todoStep lexerS3 a quoteKeep atBreak leave
        refine ⟨{last with todo := tail},after_,next,true,.normal,.normal,prefixBody.trans (breakPath.trans leavePath),
          ?_,afterHeader,cursorRead,endRead,closedRead,by omega,nextBound,Or.inl ⟨rfl,rfl⟩,.normal,?_,bodyScopeEffect⟩
        · have same : bodyBase.frame = c.frame := frame
          simpa only [same] using bodyShared
        · exact LoopPrefix.break_ sourceTest srank integer sdecrease sourceBody (loop_invariants afterHeader nextBound bound)
      | continueLoop =>
        rcases flags with ⟨bad,_⟩ | ⟨bad,_⟩ | bad <;> cases bad
      | @returned result values sameValues =>
        have valuesEq : values = [u32 4] := by
          rcases flags with ⟨bad,_⟩ | ⟨bad,_⟩ | equal
          · cases bad
          · cases bad
          · exact CoreRules.Symbolic.Flow.returned.inj equal
        subst values
        obtain ⟨es,remaining,pending,eval⟩ : ∃ es remaining,
            last.todo = .stmt (.ret es) :: remaining ∧ evalList last.frame last.state es = .ok [u32 4] := by
          cases bodyChecked.segment <;> exact ⟨_,_,by assumption,by assumption⟩
        refine ⟨last,after_,next,flag,.returned [u32 4],.returned result,prefixBody,?_,afterHeader,
          cursorRead,endRead,closedRead,by omega,nextBound,Or.inr ⟨rfl,es,remaining,pending,eval⟩,
          .returned sameValues,LoopPrefix.return_ sourceTest srank integer sdecrease sourceBody,bodyScopeEffect⟩
        have frameSame : bodyBase.frame = c.frame := frame
        simpa only [frameSame] using bodyShared
    · have falseTest : evalBool middle.frame middle.state quoteCondition = .ok false := by simpa only [inside,decide_false] using test
      have falseStep := CoreRules.step_loopTest_false (prep := quotePrep) (cond := quoteCondition) (ann := quoteAnnotation)
        (body := ScanSplit.Quoted.quoteBody) (previous := previous) lexerS3 {middle with todo := tail} falseTest
      change step lexerS3 {middle with todo := .loopTest quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody previous :: tail} =
        .next {middle with todo := tail} at falseStep
      rw [Split.restore_todo mtodo] at falseStep
      have path := prefixPath.trans (CoreRules.ReadPath.todoStep lexerS3 a quoteKeep middle falseStep)
      have iRead := mFacts.inputs ("i@1393",u64 pos) (by simp [quoteEnv])
      have eRead := mFacts.inputs ("end@1289",u64 finish) (by simp [quoteEnv])
      have cRead := mFacts.inputs ("closed@2835",.bool false) (by simp [quoteEnv])
      refine ⟨{middle with todo := tail},s,pos,false,.normal,.normal,path,?_,header,
        iRead,eRead,cRead,Nat.le_refl _,ordered,Or.inl ⟨rfl,rfl⟩,.normal,?_,LocalEffect.refl⟩
      · simpa only [frame] using middleShared
      · exact LoopPrefix.stop (expr_result stest (by simp [inside]))

theorem quote_loop_joint (facts : QuoteFrame a finish c pos) (header : QuoteScope a s pos finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ (t : Config) (final : Scope) (next : Nat) (flag : Bool)
        (mode : CoreRules.Symbolic.Flow) (sourceMode : Surface.Flow),
      CoreRules.Checked lexerS3 a quoteLoop c mode.exit mode.values t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      CoreRules.ReadEffect quoteKeep c.frame c.state t.state ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧
      QuoteScope a final next finish flag ∧
      t.frame.read t.state "i@1393" = .ok (u64 next) ∧
      t.frame.read t.state "end@1289" = .ok (u64 finish) ∧
      t.frame.read t.state "closed@2835" = .ok (.bool flag) ∧
      pos ≤ next ∧ next ≤ finish ∧
      ((mode = .normal ∧ t.todo = c.todo) ∨ mode = .returned [u32 4]) ∧
      Flows mode sourceMode ∧
      Prefix fullLayouts fullProgram [quoteLoopStmt] s sourceMode final ∧ LocalEffect quotePrivate s final := by
  let initial := {c with todo := .loopHead quotePrep quoteCondition quoteAnnotation ScanSplit.Quoted.quoteBody none :: c.todo}
  obtain ⟨t,final,next,flag,mode,sourceMode,path,finalShared,finalHeader,iRead,eRead,cRead,lower,upper,outcome,flows,sourceLoop,scopeEffect⟩ :=
    quote_header_joint (c := initial) (facts.todo _) header shared ordered bound rfl (Or.inl rfl)
  obtain ⟨n,steps,safe,immutable,frame,callers,effect⟩ := path
  have opening := step_while lexerS3 c quotePrep ScanSplit.Quoted.quoteBody quoteCondition quoteAnnotation
  have allSteps : Steps lexerS3 (n+1) {c with todo := .stmt quoteLoop :: c.todo} t := by
    rw [ScanSplit.Quoted.quote_loop_shape]
    exact .cons opening steps
  have allSafe : AccessSafe lexerS3 a (n+1) {c with todo := .stmt quoteLoop :: c.todo} := by
    rw [ScanSplit.Quoted.quote_loop_shape,AccessSafe,opening]
    exact ⟨Or.inl rfl,safe⟩
  have source : Prefix fullLayouts fullProgram [quoteLoopStmt] s sourceMode final := by
    rw [S6.ScanLine.quote_loop_shape]
    exact Prefix.annotatedLoop (loop_invariants header ordered bound) sourceLoop
  rcases outcome with ⟨rfl,rest⟩ | ⟨rfl,es,remaining,pending,values⟩
  · exact ⟨t,final,next,flag,.normal,sourceMode,
      ⟨n+1,.normal allSteps rest callers,allSafe,immutable⟩,frame,callers,effect,finalShared,finalHeader,
      iRead,eRead,cRead,lower,upper,Or.inl ⟨rfl,rest⟩,flows,source,scopeEffect⟩
  · exact ⟨t,final,next,flag,.returned [u32 4],sourceMode,
      ⟨n+1,.returned allSteps pending callers values,allSafe,immutable⟩,frame,callers,effect,finalShared,finalHeader,
      iRead,eRead,cRead,lower,upper,Or.inr rfl,flows,source,scopeEffect⟩

#print axioms quote_header_joint
#print axioms quote_loop_joint
end S6.ScanLine
