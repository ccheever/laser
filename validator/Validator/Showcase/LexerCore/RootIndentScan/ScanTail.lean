import Validator.Showcase.LexerCore.RootIndentScan.ScanEffect
import Validator.Showcase.LexerCore.RootIndentScan.MemoryTransport

/-!
[inferred] The common post-indentation continuation executes the real scan
call and the frozen refusal-result copies, then discharges both ledgers.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — scan outcomes pay success, recovery and newline continuations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def fixedNames : List Name :=
  ["n@4773","tok_cap@4807","pos@5780","end@5725","next@5638","tab@5805",
   "consumed@5293","count@5214","saved_count@6571","saved_depth@6599"]
def copyProtected : List Name := fixedNames ++ LexState.names "s@5117" ++ ["bad_col@6782","$callResult267"]
def refusalCopy : Stmt := .seq (.assign "$assignmentRhs268" (.local "$callResult267"))
  (.assign "refusal@6753" (.local "$assignmentRhs268"))
def scanTail (site : Site) : Stmt := .seq (scanStatement site) refusalCopy

theorem fixed_safe : ∀ name ∈ fixedNames, name ∉ LexState.names "s@5117" ∧
    name ≠ "bad_col@6782" ∧ name ≠ "$callResult267" := by
  simp [fixedNames,LexState.names]

theorem refusal_copy_exec (code : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals copyProtected Symbolic.noLengths [("$callResult267",u32 code)]
      refusalCopy = .ok ([("refusal@6753",u32 code),("$assignmentRhs268",u32 code),("$callResult267",u32 code)],none) := by
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,refusalCopy,copyProtected,fixedNames,LexState.names,
    LaserFragment.fn_935,u32,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

structure ScanBoundary (a : EntryInput) (c : Config) (l : Line) (s : LexState) (count savedDepth : Nat) : Prop where
  facts : LineFacts a c l
  current : Current a c s count
  nref : s.nref = l.header.s.nref
  line : s.line = l.header.s.line+1
  base : s.base = l.header.s.base
  depth : s.depth = savedDepth
  depthBound : savedDepth ≤ s.base
  stack : IndentStack a c a.scratch count l.pos
  saved : SavedSnapshot a c l.header.count savedDepth s.base
  balance : Balances s l.header.count count l.pos
  seen : s.seen = 0
  first : s.first = 0
  second : s.second = 0
  arguments : Inputs c [("$callArgument265",u64 l.finish),("$callArgument266",u64 l.pos),("bad_col@6782",u32 1)]

theorem scan_tail_checked (a : EntryInput) (scan : scan_line_contract a) (c : Config) (l : Line)
    (s : LexState) (count savedDepth : Nat) (site : Site)
    (boundary : ScanBoundary a c l s count savedDepth)
    (todo : c.todo = recoveryTasks l.header.s.base a.n) :
    ∃ u after code badCol,
      Hoare.CoreRules.Checked lexerS3 a (scanTail site) c .normal [] u ∧
      Path a {c with todo := .stmt (scanTail site) :: c.todo} u ∧
      ScannedReady a u l after count savedDepth code badCol := by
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
  obtain ⟨middle,after,cursor,badCol,code,stopped,target,called,afterLive,callFrame,callers,callInputs,data,callPrefix,returned,targetBinding,callState⟩ :=
    scan_call_checked a scan caller slots bad s l.pos l.finish (l.finish-l.pos) site
      (Split.live_todo live _) before.2.2.1 bundle before.2.2.2.2.1.append.1 ready badBinding badDecl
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
  refine ⟨u,after,code,badCol,complete,?_,newFacts,newCurrent,nrefAfter.trans boundary.nref,
    lineAfter.trans boundary.line,baseAfter.trans boundary.base,stack,saved,by have := boundary.depthBound; omega,
    by omega,badLo,by omega,seenBound,?_,?_,?_,?_,newline,scalarInputs,endTodo⟩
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

#print axioms scan_tail_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
