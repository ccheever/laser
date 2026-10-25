import Validator.Showcase.LexerCore.ScanCommit.Cursor

/-!
[inferred] Commit builds emit's precondition from Candidate and retains the
actual cursor across the inout call before restoring the next loop header.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — classification and emission credit.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit

open Hoare Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem classification_emit_step (a : EntryInput) (helpers : HelperSummaries a) :
    CommitCorrect a := by
  intro origin c initial current start finish cursor next available kind depth rest candidate todo
  rcases candidate with ⟨inv,flags,initialBounds,live,src,tokens,pool,tokPrefix,advance,nextBound,kindBound,depthBound,inputs⟩
  have fullInv := inv
  obtain ⟨oldSrc,oldTokens,oldPool,bounded,startBound,cursorBound,finishBound,nref,line,base,
    seen,depthCharge,count,oldInputs,oldBad,oldPrefix,credit,room,tail⟩ := inv
  have maxInput : a.n ≤ 16777214 := src.1.1.1
  have initialDepth := initialBounds.1
  have initialBase := initialBounds.2
  have baseBound : current.base ≤ cursor := by omega
  have cursorInside : cursor < finish := by omega
  obtain ⟨p,prepared,pLive,pFrame,pEffect,pInputs,pTodo⟩ :=
    Commit.prepare a c initial current start finish cursor next kind depth (marker finish cursor rest)
      live inputs (by omega) (by omega) baseBound (by omega) todo
  let s := Commit.preEmit current kind depth
  have sInputs : Inputs p (s.values "s@1319") := pInputs.append.1.append.1
  have arguments : Inputs p (Commit.args kind cursor next current.base) := pInputs.append.2
  have pSource : Source a p := source_of_same_bytes src pFrame pEffect.2.1 pEffect.2.2.1
  have pTokens : Tokens a p := tokens_of_same_bytes tokens pFrame pEffect.2.1 pEffect.2.2.1
  have pPool : Pool a p := pool_of_same_bytes pool pFrame pEffect.2.1 pEffect.2.2.1
  have pPrefix : TokenPrefix a p current.ntok := tokenPrefix_of_same_bytes tokPrefix pEffect.2.1 pEffect.2.2.1
  obtain ⟨completedBounded,afterSeen,afterDepth⟩ := completed_token_bounded a initial current
    start finish cursor next kind depth bounded nref initialDepth startBound advance nextBound finishBound
    seen depthCharge depthBound kindBound credit room
  have sBounded : s.Bounded a := by
    rcases completedBounded with ⟨ntokBound,nrefBound,depthLimit,lineLimit,baseLimit,seenLimit,firstLimit,secondLimit⟩
    exact ⟨bounded.1,nrefBound,depthLimit,lineLimit,baseLimit,seenLimit,firstLimit,secondLimit⟩
  let callBase := { p with todo := marker finish cursor rest }
  have callLive : LiveFrame LaserFragment.fn_934 callBase := Split.live_todo pLive _
  obtain ⟨slots,bundle⟩ := scan_state_bundle callLive
  obtain ⟨t,checked,tLive,frame,callers,afterInputs,afterPrefix,afterCredit,record,stopped,state,calleeEffect⟩ :=
    emit_call_checked a helpers callBase slots s "$callArgument422" "$callArgument423"
      "$callArgument424" "$callArgument429" ⟨"lexer.lsr",185,5,[]⟩
      kind cursor next (cursor-current.base+1) (available-(current.ntok-initial.ntok)) callLive bundle sInputs arguments
      pTokens sBounded pPrefix credit kindBound (by omega) (by omega) (by omega) (by omega) (fun _ => by omega)
  have callEffect := emit_effect_restored a callBase t stopped slots s kind cursor next
    (cursor-current.base+1) (if s.nref = 0 then 1 else 0) callLive bundle sInputs afterInputs frame callers state calleeEffect
  have iPreserved := Commit.cursor_preserved a callBase t stopped slots kind cursor next
    (cursor-current.base+1) (if s.nref = 0 then 1 else 0) current.ntok callLive bundle frame state calleeEffect
  have writes : ∀ addr, TokenRange a current.ntok (if current.nref = 0 then 1 else 0) addr →
      scanWrites a initial start finish addr := by
    intro addr wrote
    by_cases enabled : current.nref = 0
    · have initialEnabled : initial.nref = 0 := by omega
      have charge : current.ntok-initial.ntok ≤ cursor-start := by simp [initialEnabled] at count; omega
      exact scan_emit_subrange a initial.ntok start cursor finish current.ntok startBound cursorInside
        charge (by omega) addr (by simpa [enabled] using wrote)
    · simp [enabled,TokenRange,ByteRange] at wrote
      omega
  have allowedEffect : Effect LaserFragment.fn_934 p t (scanWrites a initial start finish) scanMutable :=
    (callEffect.weaken writes).allow_mutable (by simp [scanMutable])
  have callPath : Path a initial start finish p t := by
    refine ⟨checked.count,?_,?_,checked.immutable,allowedEffect⟩
    · have h := checked.segment.path
      change Steps lexerS3 checked.count { p with todo := .stmt emissionStatement :: marker finish cursor rest } t at h
      rwa [Split.restore_todo pTodo] at h
    · have h := checked.safe
      change AccessSafe lexerS3 a checked.count { p with todo := .stmt emissionStatement :: marker finish cursor rest } at h
      rwa [Split.restore_todo pTodo] at h
  have tTodo : t.todo = marker finish cursor rest := by cases checked.segment <;> assumption
  have tSource : Source a t := source_of_immutable pSource frame callEffect.2.2.2.2.2.1 checked.immutable
  have tTokens : Tokens a t := tokens_of_immutable pTokens frame callEffect.2.2.2.2.2.1 checked.immutable
  have tPool : Pool a t := pool_of_immutable pPool frame callEffect.2.2.2.2.2.1 checked.immutable
  have pExtra : Inputs p (Commit.extras next cursor finish kind (cursor-initial.base+1)) := pInputs.append.1.append.2
  have iRead : Inputs t [("i@1393",u64 next)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    rw [iPreserved]
    exact pExtra ("i@1393",u64 next) (by simp [Commit.extras])
  have tEnd : Inputs t [("end@1289",u64 finish)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    rw [callEffect.2.2.2.2.2.2.2.1 "end@1289" (by rw [scan_readonly]; simp [scanReadonly]) (by simp)]
    exact pExtra ("end@1289",u64 finish) (by simp [Commit.extras])
  have tBad : Inputs t [("bad_col@1360",u32 (cursor-initial.base+1))] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    rw [callEffect.2.2.2.2.2.2.2.1 "bad_col@1360" (by rw [scan_readonly]; simp [scanReadonly]) (by simp)]
    exact pExtra ("bad_col@1360",u32 (cursor-initial.base+1)) (by simp [Commit.extras])
  have stateEq : ({ s with ntok := s.ntok+(if s.nref = 0 then 1 else 0) } : LexState) =
      completedToken current kind depth := by rfl
  have tState : Inputs t ((completedToken current kind depth).values "s@1319") := by
    simpa only [stateEq] using afterInputs
  have tPrefix : TokenPrefix a t (completedToken current kind depth).ntok := afterPrefix
  obtain ⟨tInv,tFlags⟩ := scan_invariant_after_token a origin t initial current start finish cursor next
    available kind depth (cursor-initial.base+1) fullInv flags initialDepth advance nextBound depthBound kindBound
      tSource tTokens tPool (tState.join iRead) tBad (by omega) (by omega) tPrefix
  let u := { t with todo := headTasks (some [finish-cursor]) rest }
  have back : Path a initial start finish t u := by
    apply Split.Path.todoStep a tLive
    have h := step_loopNext lexerS3 { t with todo := rest }
      (prep := prep) (cond := condition) (ann := annotation) (body := body) (rank := [finish-cursor])
    change step lexerS3 { t with todo := marker finish cursor rest } = .next u at h
    rwa [Split.restore_todo tTodo] at h
  refine ⟨u,prepared.trans (callPath.trans back),tInv,⟨tFlags,?_⟩,tEnd,rfl⟩
  intro impossible
  change current.seen+1 = 0 at impossible
  omega

#print axioms classification_emit_step

end Validator.Showcase.FragmentV1.Lexer.ScanSplit
