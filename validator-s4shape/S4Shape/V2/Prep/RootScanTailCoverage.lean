import S4Shape.V2.Prep.RootEmitCallCoverage
import S4Shape.V2.Prep.RootScanBoundary

-- @ref LLP 0002.003#118-s4-the-route — cover the actual root scan call and refusal-result copy from S3's post-indentation boundary.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false

theorem root_scan_tail_covered (a : EntryInput) (scan : scan_line_contract a) (c : Config) (l : Line)
    (s : LexState) (site : Site) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt (scanTail site) :: c.todo})
    (count savedDepth : Nat)
    (boundary : ScanBoundary a c l s count savedDepth)
    (todo : c.todo = recoveryTasks l.header.s.base a.n) :
    ∃ u after code badCol,
      Hoare.CoreRules.Checked lexerS3 a (scanTail site) c .normal [] u ∧
      Path a {c with todo := .stmt (scanTail site) :: c.todo} u ∧
      ScannedReady a u l after count savedDepth code badCol ∧
      RootCoveredPath a entry {c with todo := .stmt (scanTail site) :: c.todo} u := by
  have before := boundary.current
  have live := before.2.1
  have buffers := before.1
  have ready := scan_ready a c l s l.header.count count boundary.facts before boundary.base
    (by have := boundary.depth; have := boundary.depthBound; omega) boundary.line boundary.nref
    boundary.seen boundary.first boundary.second boundary.balance
  obtain ⟨slots,bundle⟩ := root_state_bundle live
  obtain ⟨bad,badBinding,badDecl⟩ := Hoare.CoreRules.binding_of_decl live.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "bad_col@6782") =
      some ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩ from rfl)
  let caller := {c with todo := .stmt refusalCopy :: c.todo}
  obtain ⟨rawMiddle,after,cursor,badCol,code,rawStopped,target,rawCalled,rawAfterLive,callFrame,callers,callInputs,data,callPrefix,returned,targetBinding,callState⟩ :=
    scan_call_checked a scan {caller with todo := []} slots bad s l.pos l.finish (l.finish-l.pos) site
      (Split.live_todo live _) before.2.2.1 bundle before.2.2.2.2.1.append.1 ready badBinding badDecl
      (boundary.arguments ("bad_col@6782",u32 1) (by simp))
      (boundary.arguments ("$callArgument265",u64 l.finish) (by simp))
      (boundary.arguments ("$callArgument266",u64 l.pos) (by simp))
  have callerEmpty : c.callers = [] := before.2.2.1
  have rawEmpty : rawMiddle.callers = [] := by
    have same : rawMiddle.callers = c.callers := by cases rawCalled.segment <;> assumption
    exact same.trans callerEmpty
  let middle := outerSuffix caller.todo rawMiddle
  have initialEq : outerSuffix caller.todo {caller with todo := []} = caller := by
    cases c
    simp_all [caller,outerSuffix,outerCallers]
  have called := root_checked_outerSuffix (suffix := caller.todo) rawCalled
  rw [initialEq] at called
  have afterLive : LiveFrame LaserFragment.fn_935 middle := by
    simpa only [middle,outerSuffix,rawEmpty,outerCallers,List.isEmpty_nil,ite_true] using
      Split.live_todo rawAfterLive (rawMiddle.todo ++ caller.todo)
  rcases data with ⟨codeBounds,bounded,nrefAfter,lineAfter,baseAfter,cursorLo,cursorHi,seen,depth,ntok,
    emptyFlags,singleFlag,success,badLo,badHi⟩
  let stopped := outerSuffix caller.todo rawStopped
  have callEffect : Effect LaserFragment.fn_934 (scanEntry a caller slots bad l.pos l.finish) stopped
      (scanWrites a s l.pos l.finish) scanMutable := by
    rcases returned with ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,effect⟩
    have moved := root_effect_outerSuffix (suffix := caller.todo) effect
    have startEq : outerSuffix caller.todo (scanEntry a {caller with todo := []} slots bad l.pos l.finish) =
        scanEntry a caller slots bad l.pos l.finish := by
      simp [scanEntry,scanCallee,scanState,scanFrame,templateBuffers,outerSuffix,outerCallers,caller,callerEmpty]
    rwa [startEq] at moved
  have callersActual : middle.callers = c.callers := by
    simp only [middle,outerSuffix,rawEmpty,outerCallers]
    exact callerEmpty.symm
  have middleTodo : middle.todo = .stmt refusalCopy :: c.todo := by cases called.segment; assumption
  let copyBase := {middle with todo := c.todo}
  have resultInputs : Inputs copyBase [("$callResult267",u32 code)] := by
    intro nv member
    simp only [List.mem_singleton] at member
    subst nv
    exact callInputs ("$callResult267",u32 code) (by simp)
  obtain ⟨u,copied,copyFrame,copyEffect,copyAgree⟩ := CoreRules.Symbolic.exec_sound lexerS3 a refusalCopy copyBase
    afterLive.shape afterLive.distinct (agrees_of_inputs resultInputs) (Hoare.CoreRules.Symbolic.noLengths_sound _ _)
    (refusal_copy_exec code)
  have copyCallers : u.callers = middle.callers := by cases copied.segment; assumption
  have frame : u.frame = c.frame := copyFrame.trans callFrame
  have copyEmpty : Effect LaserFragment.fn_935 middle u (fun _ => False) :=
    effect_of_local afterLive copyFrame copyCallers (copyEffect.restrict (by simp [LaserFragment.fn_935,paramNames,copyProtected,fixedNames]))
  have scanEffect := scan_effect_restored a caller middle stopped slots bad target s l.pos l.finish code
    (Split.live_todo live _) bundle badBinding targetBinding callFrame callersActual callState callEffect
  have effect : Effect LaserFragment.fn_935 c u (TokenRange a s.ntok (l.finish-l.pos)) :=
    scanEffect.trans (copyEmpty.weaken (fun _ h => False.elim h))
  have complete : Hoare.CoreRules.Checked lexerS3 a (scanTail site) c .normal [] u := Hoare.CoreRules.checked_seq called copied
  have immutable := complete.immutable
  have credit : s.ntok+(l.finish-l.pos) ≤ a.tokenCapacity := by
    have paid := boundary.balance.live
    have capacity := buffers.1.1.2.1
    rcases boundary.facts with ⟨_,_,_,_,hfn,hn,_,_,_,_⟩
    omega
  have fixedRead (name : Name) (member : name ∈ fixedNames) :
      u.frame.read u.state name = c.frame.read c.state name := by
    have safe := fixed_safe name member
    rw [copyFrame,copyEffect.2.2.2.2.2 name (by simp [copyProtected,member])]
    exact scan_read_preserved a caller middle stopped slots bad target s l.pos l.finish code
      (Split.live_todo live _) bundle badBinding targetBinding callFrame callState callEffect name safe.1 safe.2.1 safe.2.2
  have fixedInputs (xs : List (Name × Value)) (inputs : Inputs c xs)
      (names : ∀ nv ∈ xs, nv.1 ∈ fixedNames) : Inputs u xs :=
    inputs.congr frame (fun name value member => fixedRead name (names (name,value) member))
  have afterInputs : Inputs u (after.values "s@5117") :=
    local_inputs copyEffect copyFrame callInputs.append.1 (by simp [LexState.values,LexState.names,copyProtected])
  have scalarInputs : Inputs u [("refusal@6753",u32 code),("bad_col@6782",u32 badCol)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact copyAgree _ _ (by simp [CoreRules.Symbolic.read,Option.toExcept])
    · rw [copyFrame,copyEffect.2.2.2.2.2 "bad_col@6782" (by simp [copyProtected])]
      exact callInputs ("bad_col@6782",u32 badCol) (by simp)
  rcases boundary.facts with ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,nonspace,noncomment,lineInputs⟩
  have nextLive := afterLive.local copyFrame copyCallers copyEffect
  have newBuffers : RootBuffers a u :=
    ⟨context_of_immutable buffers.1 frame effect.2.2.2.2.2.1 immutable,
      by simpa only [frame] using buffers.2⟩
  have afterPrefix : TokenPrefix a u after.ntok :=
    tokenPrefix_of_same_bytes callPrefix copyEffect.2.1 copyEffect.2.2.1
  have afterRefusals : RefusalPrefix a u after.nref := by
    simpa only [nrefAfter] using token_effect_refusals a c u s.ntok (l.finish-l.pos) s.nref
      buffers credit effect before.2.2.2.2.2.2
  have newCurrent : Current a u after count := by
    refine ⟨newBuffers,nextLive,copyCallers.trans (callersActual.trans before.2.2.1),bounded,
      afterInputs.join (fixedInputs _ before.2.2.2.2.1.append.2 (by simp [fixedNames])),afterPrefix,afterRefusals⟩
  let sourceRegion : Region := ⟨"b",.source,a.source,a.n+64,1,false⟩
  have sourceMember : sourceRegion ∈ entryRegions lexerS3 a := List.mem_cons_self
  have bytes (i : Nat) (bound : i < a.n+64) : byteAt a u.state.mem i = byteAt a c.state.mem i := by
    apply congrArg BitVec.toNat
    exact (token_effect_region a c u s.ntok (l.finish-l.pos) buffers credit effect sourceRegion sourceMember
      (by intro eq; cases eq) _ (region_contains_byte sourceRegion (region_nowrap buffers _ sourceMember) i bound)).1
  have newFacts : LineFacts a u l :=
    ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,
      by simpa only [bytes l.pos (by omega)] using nonspace,
      by simpa only [bytes l.pos (by omega),bytes (l.pos+1) (by omega)] using noncomment,
      fixedInputs _ lineInputs (by simp [fixedNames])⟩
  have stack := token_effect_stack a c u s.ntok (l.finish-l.pos) buffers credit effect (levelsRegion a)
    (levels_region_member a) (by intro eq; cases eq) rfl count l.pos boundary.stack
  rcases boundary.saved with ⟨savedStack,savedBound,savedInputs⟩
  have saved : SavedSnapshot a u l.header.count savedDepth after.base := by
    refine ⟨?_,by omega,fixedInputs _ savedInputs (by simp [fixedNames])⟩
    simpa only [savedRegion,baseAfter] using token_effect_stack a c u s.ntok (l.finish-l.pos) buffers credit effect
      (savedRegion a) (saved_region_member a) (by intro eq; cases eq) rfl l.header.count s.base savedStack
  have seenBound : after.seen ≤ l.finish-l.pos := by omega
  have ledgers := continuation_ledgers a l s after l.header.count count savedDepth boundary.balance boundary.base
    finishNext nextBound posFinish nrefAfter baseAfter ntok seenBound
    (by intro zero; exact (emptyFlags zero).1.trans boundary.depth) boundary.depth buffers.1.1.2.1
  have newline : Credit a after.ntok (if code = 0 ∧ after.nref = 0 ∧ after.depth = 0 then 1 else 0) := by
    by_cases zero : code = 0
    · simpa only [zero,true_and] using ledgers.2.2
    · simp only [zero,false_and,↓reduceIte]
      exact ⟨by have := ledgers.2.2.1; omega,ledgers.2.2.2⟩
  have endTodo : u.todo = recoveryTasks l.header.s.base a.n := by
    have rest : u.todo = c.todo := by cases complete.segment; assumption
    exact rest.trans todo
  have coveredFirst : RootCoveredPath a entry {c with todo := .stmt (scanTail site) :: c.todo}
      {caller with todo := .stmt (scanStatement site) :: caller.todo} :=
    root_covered_todo_step (Split.live_todo live _) (by rfl)
  have callSource := source.after coveredFirst
  let actualPoint := outerSuffix entry.todo {caller with todo := .stmt (scanStatement site) :: caller.todo}
  obtain ⟨globalCount,reached⟩ := callSource.extended pre (Steps.refl _)
  have pointCurrent : Current a actualPoint s count := by
    have empty : caller.callers = [] := callerEmpty
    simpa only [actualPoint,outerSuffix,empty,callerEmpty,outerCallers,List.isEmpty_nil,ite_true] using
      RootSplit.Structural.current_todo before ((.stmt (scanStatement site) :: caller.todo) ++ entry.todo)
  have pointBoundary : ScanBoundary a actualPoint l s count savedDepth :=
    ⟨boundary.facts,pointCurrent,boundary.nref,boundary.line,boundary.base,boundary.depth,
      boundary.depthBound,boundary.stack,boundary.saved,boundary.balance,boundary.seen,
      boundary.first,boundary.second,boundary.arguments⟩
  have pending : actualPoint.todo = .stmt (scanStatement site) :: (caller.todo ++ entry.todo) := by
    have empty : caller.callers = [] := callerEmpty
    simp only [actualPoint,outerSuffix,empty,List.isEmpty_nil,ite_true,List.cons_append]
  have facts := scan_site_facts_of_boundary pre reached callSource.choose_spec.2 pointBoundary pending
  have admissions : RootCallAdmissions a entry actualPoint := by
    constructor
    · intro dst args site rest call
      have names := root_pending_name_eq pending call
      simp [scanStatement] at names
    · intro dst args site rest call
      have names := root_pending_name_eq pending call
      simp [scanStatement] at names
    · intros
      exact facts
    · intro dst args site rest call
      have names := root_pending_name_eq pending call
      simp [scanStatement] at names
  have rawScanEffect : Effect LaserFragment.fn_935 {caller with todo := []} rawMiddle (TokenRange a s.ntok (l.finish-l.pos)) :=
    ⟨scanEffect.1,callers,scanEffect.2.2⟩
  have callCov := root_atomic_call_covered pre callSource callerEmpty rawCalled
    (rawScanEffect.weaken (token_range_root a s.ntok (l.finish-l.pos)
      (by have paid := boundary.balance.live; omega))) admissions
  have copiedPath : Path a middle u := by
    have startEq : {copyBase with todo := .stmt refusalCopy :: copyBase.todo} = middle := Split.restore_todo middleTodo
    have path : Path a {copyBase with todo := .stmt refusalCopy :: copyBase.todo} u :=
      ⟨copied.count,copied.segment.path,copied.safe,copied.immutable,copyEmpty.weaken (fun _ h => False.elim h)⟩
    rwa [startEq] at path
  have covered := coveredFirst.trans (callCov.trans (root_covered_of_no_allocation copiedPath copyEffect.1))
  have scannedReady : ScannedReady a u l after count savedDepth code badCol := by
    refine ⟨newFacts,newCurrent,nrefAfter.trans boundary.nref,
      lineAfter.trans boundary.line,baseAfter.trans boundary.base,stack,saved,by have := boundary.depthBound; omega,
      by omega,badLo,by omega,seenBound,?_,?_,?_,?_,newline,scalarInputs,endTodo⟩
    · have := boundary.depth
      omega
    · intro zero
      rcases emptyFlags zero with ⟨hd,hfirst,hsecond⟩
      exact ⟨hd.trans boundary.depth,hfirst,hsecond⟩
    · intro zero; exact ⟨success zero,ledgers.1⟩
    · intro _; exact ledgers.2.1

  exact ⟨u,after,code,badCol,complete,covered.path,scannedReady,covered⟩

#print axioms root_scan_tail_covered
end S4Shape.Callee
