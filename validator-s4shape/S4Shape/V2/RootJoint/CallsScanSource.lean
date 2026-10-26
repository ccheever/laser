import S4Shape.V2.RootJoint.ScanResources
import Validator.Showcase.LexerCore.Composition

-- @ref LLP 0002.003#118-s4-the-route — close the original scan call and its recovery resources before pairing any target execution.
namespace S4Shape.V2.RootJoint.Indentation.Scan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory RootSplit RootSplit.IndentScan RootSplit.Structural RootSplit.Snapshot
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem source_call (a : EntryInput) (c : Config) (l : Line) (s : LexState) (count savedDepth : Nat)
    (boundary : ScanBoundary a c l s count savedDepth) :
    ∃ t after code badCol, Hoare.CoreRules.Checked lexerS3 a (scanStatement scanSite) c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) [] ∧ Resources a t l after count savedDepth code badCol ∧
      Inputs t [("$callResult267",u32 code),("bad_col@6782",u32 badCol)] ∧ Keeps fixedNames c t := by
  have scan := scan_line_summary a (helper_summaries a)
  let site := scanSite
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
  let caller := c
  obtain ⟨u,after,cursor,badCol,code,stopped,target,called,afterLive,callFrame,callers,callInputs,data,callPrefix,returned,targetBinding,callState⟩ :=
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
  have effect := scan_effect_restored a caller u stopped slots bad target s l.pos l.finish code
    live bundle badBinding targetBinding callFrame callers callState callEffect
  have complete := called
  have immutable := called.immutable
  have credit : s.ntok+(l.finish-l.pos) ≤ a.tokenCapacity := by
    have paid := boundary.balance.live
    have capacity := buffers.1.1.2.1
    rcases boundary.facts with ⟨_,_,_,_,hfn,hn,_,_,_,_⟩
    omega
  have fixedRead (name : Name) (member : name ∈ fixedNames) :
      u.frame.read u.state name = c.frame.read c.state name := by
    have safe := fixed_safe name member
    exact scan_read_preserved a caller u stopped slots bad target s l.pos l.finish code live bundle badBinding
      targetBinding callFrame callState callEffect name safe.1 safe.2.1 safe.2.2
  have frame := callFrame
  have fixedInputs (xs : List (Name × Value)) (inputs : Inputs c xs)
      (names : ∀ nv ∈ xs, nv.1 ∈ fixedNames) : Inputs u xs :=
    inputs.congr frame (fun name value member => fixedRead name (names (name,value) member))
  have afterInputs : Inputs u (after.values "s@5117") := callInputs.append.1
  have scalarInputs : Inputs u [("$callResult267",u32 code),("bad_col@6782",u32 badCol)] := callInputs.append.2
  rcases boundary.facts with ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,nonspace,noncomment,lineInputs⟩
  have nextLive := afterLive
  have newBuffers : RootBuffers a u :=
    ⟨context_of_immutable buffers.1 frame effect.2.2.2.2.2.1 immutable,
      by simpa only [frame] using buffers.2⟩
  have afterPrefix : TokenPrefix a u after.ntok :=
    callPrefix
  have afterRefusals : RefusalPrefix a u after.nref := by
    simpa only [nrefAfter] using token_effect_refusals a c u s.ntok (l.finish-l.pos) s.nref
      buffers credit effect before.2.2.2.2.2.2
  have newCurrent : Current a u after count := by
    refine ⟨newBuffers,nextLive,callers.trans before.2.2.1,bounded,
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
  refine ⟨u,after,code,badCol,complete,?_,?_,?_,?_⟩
  · exact effect.weaken (token_range_root a s.ntok (l.finish-l.pos)
      (by have paid := boundary.balance.live; omega))
  · refine ⟨newFacts,newCurrent,nrefAfter.trans boundary.nref,lineAfter.trans boundary.line,
      baseAfter.trans boundary.base,stack,saved,by have := boundary.depthBound; omega,
      by omega,badLo,by omega,seenBound,?_,?_,?_,?_,newline,scalarInputs⟩
    · have := boundary.depth; omega
    · intro zero
      rcases emptyFlags zero with ⟨hd,hfirst,hsecond⟩
      exact ⟨hd.trans boundary.depth,hfirst,hsecond⟩
    · intro zero; exact ⟨success zero,ledgers.1⟩
    · intro _; exact ledgers.2.1
  · exact scalarInputs
  · exact fixedRead

#print axioms source_call
end S4Shape.V2.RootJoint.Indentation.Scan
