import S6.LexSpans.ScanCall
import Validator.Showcase.LexerCore.RootIndentScan.ScanTail

/-!
[inferred] The selected scan arm calls the closed joint, copies its mutable
roots and refusal result, then establishes the existing continuation ledgers.
-- @ref LLP 0002.003.001#8-the-s6-pilot — full paired root scan tail.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def scanSourceAssignment : Surface.Stmt := .set (.local "refusal") (.call "scan_line" rootScanArgs)

theorem scan_tail_joint (a : EntryInput) (normal : Joint.Normal scanLineFn scanLine ScanLineEntry) (c : Config) (l : Line)
    (s : LexState) (count savedDepth : Nat) (site : Site)
    (boundary : ScanBoundary a c l s count savedDepth)
    (view : RootView a c source s count)
    (line : LineLocals source l.pos l.finish l.next l.tab (l.pos-s.base))
    (savedCountSource : machineRead source.context source.loans "saved_count" = .ok (Val.nat .size l.header.count))
    (savedDepthSource : machineRead source.context source.loans "saved_depth" = .ok (Val.nat .size savedDepth))
    (badSource : machineRead source.context source.loans "bad_col" = .ok (Val.nat .u32 1))
    (refusalWritable : (source.readonly.contains "refusal" || source.loans.contains "refusal") = false)
    (badWritable : (source.readonly.contains "bad_col" || source.loans.contains "bad_col") = false)
    (todo : c.todo = recoveryTasks l.header.s.base a.n) :
    ∃ u after code badCol final,
      Hoare.CoreRules.Checked lexerS3 a (scanTail site) c .normal [] u ∧
      Path a {c with todo := .stmt (scanTail site) :: c.todo} u ∧
      ScannedReady a u l after count savedDepth code badCol ∧
      RootView a u final after count ∧
      ScanLine.Prefix fullLayouts fullProgram [scanSourceAssignment] source .normal final ∧
      LineLocals final l.pos l.finish l.next l.tab (l.pos-s.base) ∧
      machineRead final.context final.loans "saved_count" = .ok (Val.nat .size l.header.count) ∧
      machineRead final.context final.loans "saved_depth" = .ok (Val.nat .size savedDepth) ∧
      machineRead final.context final.loans "refusal" = .ok (Val.nat .u32 code) ∧
      machineRead final.context final.loans "bad_col" = .ok (Val.nat .u32 badCol) ∧
      ((final.readonly.contains "refusal" || final.loans.contains "refusal") = false) ∧
      ((final.readonly.contains "bad_col" || final.loans.contains "bad_col") = false) := by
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
  obtain ⟨middle,after,cursor,badCol,code,stopped,target,called,afterLive,callFrame,callers,callInputs,data,callPrefix,returned,targetBinding,callState,sourcePost⟩ :=
    scan_call_joint a normal caller slots bad s l.pos l.finish (l.finish-l.pos) site
      (view.with_todo (todo := caller.todo)) line.endRead line.posRead badSource (Bool.or_eq_false_iff.mp badWritable).1 bundle before.2.2.2.2.1.append.1 ready badBinding badDecl
      (boundary.arguments ("bad_col@6782",u32 1) (by simp))
      (boundary.arguments ("$callArgument265",u64 l.finish) (by simp))
      (boundary.arguments ("$callArgument266",u64 l.pos) (by simp))
  rcases data with ⟨codeBounds,bounded,nrefAfter,lineAfter,baseAfter,cursorLo,cursorHi,seen,depth,ntok,
    emptyFlags,singleFlag,success,badLo,badHi⟩
  have callEffect : Effect LaserFragment.fn_934 (scanEntry a caller slots bad l.pos l.finish) stopped
      (scanWrites a s l.pos l.finish) scanMutable := by
    rcases returned with ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,effect⟩
    exact effect
  have middleTodo : middle.todo = .stmt refusalCopy :: c.todo := by cases called.segment; assumption
  let copyBase := {middle with todo := c.todo}
  have resultInputs : Inputs copyBase [("$callResult267",u32 code)] := by
    intro nv member
    simp only [List.mem_singleton] at member
    subst nv
    exact callInputs ("$callResult267",u32 code) (by simp)
  obtain ⟨u,copied,copyFrame,copyEffect,copyAgree⟩ := Symbolic.exec_sound lexerS3 a refusalCopy copyBase
    afterLive.shape afterLive.distinct (agrees_of_inputs resultInputs) (Symbolic.noLengths_sound _ _)
    (refusal_copy_exec code)
  have copyCallers : u.callers = middle.callers := by cases copied.segment; assumption
  have frame : u.frame = c.frame := copyFrame.trans callFrame
  have copyEmpty : Effect LaserFragment.fn_935 middle u (fun _ => False) :=
    effect_of_local afterLive copyFrame copyCallers (copyEffect.restrict (by simp [LaserFragment.fn_935,paramNames,copyProtected,fixedNames]))
  have scanEffect := scan_effect_restored a caller middle stopped slots bad target s l.pos l.finish code
    (Split.live_todo live _) bundle badBinding targetBinding callFrame callers callState callEffect
  have effect : Effect LaserFragment.fn_935 c u (TokenRange a s.ntok (l.finish-l.pos)) :=
    scanEffect.trans (copyEmpty.weaken (fun _ h => False.elim h))
  have complete : Hoare.CoreRules.Checked lexerS3 a (scanTail site) c .normal [] u := checked_seq called copied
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
    · exact copyAgree _ _ (by simp [Symbolic.read,Option.toExcept])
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
    refine ⟨newBuffers,nextLive,copyCallers.trans (callers.trans before.2.2.1),bounded,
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
  obtain ⟨calledScope,sourceCall,sourceCaller,callHeap⟩ := sourcePost
  have heapU : Joint.Entry.heap u calledScope :=
    ⟨copyEffect.2.1.trans callHeap.1,copyEffect.2.2.1.trans callHeap.2⟩
  have consumedU : Inputs u [("consumed@5293",u64 a.n)] :=
    fixedInputs _ view.irConsumed (by simp [fixedNames])
  have beforeSource := sourceCaller.view view newCurrent consumedU heapU
  let final := put calledScope "refusal" (Val.nat .u32 code)
  have changed : S6.ScanLine.LocalEffect ["refusal"] calledScope final := S6.ScanLine.LocalEffect.put (by simp)
  have finalView := beforeSource.local changed (by decide) (by decide) (by decide) (by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  have roots : RootRest source final := sourceCaller.root.trans (RootRest.local changed (by simp [rootWorkingNames]))
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [scanSourceAssignment] source .normal final :=
    ScanLine.Prefix.setLocal refusalWritable sourceCall ScanLine.Prefix.nil
  have finalCount := (changed.machineRead (by decide : "saved_count" ∉ ["refusal"])).trans
    ((sourceCaller.other "saved_count" (by decide) (by decide)).trans savedCountSource)
  have finalDepth := (changed.machineRead (by decide : "saved_depth" ∉ ["refusal"])).trans
    ((sourceCaller.other "saved_depth" (by decide) (by decide)).trans savedDepthSource)
  have finalBad := (changed.machineRead (by decide : "bad_col" ∉ ["refusal"])).trans sourceCaller.badRead
  have finalRefusal : machineRead final.context final.loans "refusal" = .ok (Val.nat .u32 code) :=
    read_put_scalar (by simpa only [sourceCaller.loans] using (Bool.or_eq_false_iff.mp refusalWritable).2)
  have finalRefusalWritable : (final.readonly.contains "refusal" || final.loans.contains "refusal") = false := by
    simpa only [final,put,sourceCaller.readonly,sourceCaller.loans] using refusalWritable
  have finalBadWritable : (final.readonly.contains "bad_col" || final.loans.contains "bad_col") = false := by
    simpa only [final,put,sourceCaller.readonly,sourceCaller.loans] using badWritable
  refine ⟨u,after,code,badCol,final,complete,?_,⟨newFacts,newCurrent,nrefAfter.trans boundary.nref,
    lineAfter.trans boundary.line,baseAfter.trans boundary.base,stack,saved,by have := boundary.depthBound; omega,
    by omega,badLo,by omega,seenBound,?_,?_,?_,?_,newline,scalarInputs,endTodo⟩,finalView,sourcePath,line.after roots,
    finalCount,finalDepth,finalRefusal,finalBad,finalRefusalWritable,finalBadWritable⟩
  · exact checked_path a {c with todo := .stmt (scanTail site) :: c.todo} u (scanTail site) c.todo rfl complete
      (effect.weaken (token_range_root a s.ntok (l.finish-l.pos)
        (by have paid := boundary.balance.live; omega)))
  · have := boundary.depth
    omega
  · intro zero
    rcases emptyFlags zero with ⟨hd,hfirst,hsecond⟩
    exact ⟨hd.trans boundary.depth,hfirst,hsecond⟩
  · intro zero; exact ⟨success zero,ledgers.1⟩
  · intro _; exact ledgers.2.1


#print axioms scan_tail_joint
end S6.LexSpans
