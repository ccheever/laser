import S4Shape.V2.Prep.ScanAdmissions
import S4Shape.V2.Prep.ScanCheckedCoverage
import Validator.Showcase.LexerCore.ScanCommit.Step

-- @ref LLP 0002.003#118-s4-the-route — retain every emit admission on S3's actual classification/argument/call/back-edge execution.
namespace S4Shape.Callee.ScanCoverage.Commit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {accept : Config → Prop}

def CommitCovered (accept : Config → Prop) (a : EntryInput) (initial : LexState)
    (start finish available : Nat) : Prop :=
  ∀ origin c current cursor next kind depth rest,
    Candidate a origin c initial current start finish cursor next available kind depth →
    c.todo = commitTasks (marker finish cursor rest) →
    ∃ t, Path accept a initial start finish c t ∧
      ScanInvariant a t initial (completedToken current kind depth) start finish next available ∧
      ScanHeaderFlags initial (completedToken current kind depth) start next ∧
      Inputs t [("end@1289",u64 finish)] ∧ t.todo = headTasks (some [finish-cursor]) rest

theorem covered (a : EntryInput) (helpers : HelperSummaries a)
    (initial : LexState) (start finish available : Nat)
    (ordinary : ∀ point, ¬ Relevant point → accept point)
    (emitAdmit : EmitAdmission accept a initial start finish) :
    CommitCovered accept a initial start finish available := by
  intro origin c current cursor next kind depth rest candidate todo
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
  have rawFacts : EmitArguments a initial start finish p := by
    refine ⟨s,kind,cursor,next,cursor-current.base+1,available-(current.ntok-initial.ntok),
      "$callArgument422","$callArgument423","$callArgument424","$callArgument429",sBounded,pPrefix,credit,kindBound,
      by omega,by omega,by omega,by omega,(fun _ => by omega),sInputs,?_,?_,?_,?_,?_,writes⟩
    · exact arguments ("$callArgument422",u32 kind) (by simp [Commit.args])
    · exact arguments ("$callArgument423",u64 cursor) (by simp [Commit.args])
    · exact arguments ("$callArgument424",u64 next) (by simp [Commit.args])
    · exact arguments ("$callArgument429",u64 (cursor-current.base+1)) (by simp [Commit.args])
    · exact ⟨⟨"lexer.lsr",185,5,[]⟩,marker finish cursor rest,marker finish cursor rest,pTodo,by simp,by simp [marker]⟩
  let callBase := {p with todo := []}
  have callLive : LiveFrame LaserFragment.fn_934 callBase := Split.live_todo pLive _
  obtain ⟨slots,bundle⟩ := scan_state_bundle callLive
  obtain ⟨raw,checked,rawLive,frame,callers,afterInputs,afterPrefix,afterCredit,record,stopped,state,calleeEffect⟩ :=
    emit_call_checked a helpers callBase slots s "$callArgument422" "$callArgument423"
      "$callArgument424" "$callArgument429" ⟨"lexer.lsr",185,5,[]⟩
      kind cursor next (cursor-current.base+1) (available-(current.ntok-initial.ntok)) callLive bundle sInputs arguments
      pTokens sBounded pPrefix credit kindBound (by omega) (by omega) (by omega) (by omega) (fun _ => by omega)
  let t := {raw with todo := marker finish cursor rest}
  have tLive : LiveFrame LaserFragment.fn_934 t := Split.live_todo rawLive _
  have rawTodo : raw.todo = [] := by cases checked.segment <;> assumption
  have callEffect := emit_effect_restored a callBase raw stopped slots s kind cursor next
    (cursor-current.base+1) (if s.nref = 0 then 1 else 0) callLive bundle sInputs afterInputs frame callers state calleeEffect
  have iPreserved := Commit.cursor_preserved a callBase raw stopped slots kind cursor next
    (cursor-current.base+1) (if s.nref = 0 then 1 else 0) current.ntok callLive bundle frame state calleeEffect
  have allowedEffect : Effect LaserFragment.fn_934 p t (scanWrites a initial start finish) scanMutable :=
    (callEffect.weaken writes).allow_mutable (by simp [scanMutable])
  have callPath : Path accept a initial start finish p t := by
    let actualBase := {p with todo := marker finish cursor rest}
    have path := checked_call_path (c := actualBase) (Split.live_todo callLive actualBase.todo) ordinary checked allowedEffect
      (by
        change accept {p with todo := .stmt emissionStatement :: marker finish cursor rest}
        rw [Split.restore_todo pTodo]
        exact emitAdmit p rawFacts)
    change Path accept a initial start finish {p with todo := .stmt emissionStatement :: marker finish cursor rest}
      {raw with todo := raw.todo ++ marker finish cursor rest} at path
    rw [Split.restore_todo pTodo,rawTodo,List.nil_append] at path
    exact path
  have tTodo : t.todo = marker finish cursor rest := rfl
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
    intro nv member
    exact afterInputs nv (by simpa only [stateEq] using member)
  have tPrefix : TokenPrefix a t (completedToken current kind depth).ntok := afterPrefix
  obtain ⟨tInv,tFlags⟩ := scan_invariant_after_token a origin t initial current start finish cursor next
    available kind depth (cursor-initial.base+1) fullInv flags initialDepth advance nextBound depthBound kindBound
      tSource tTokens tPool (tState.join iRead) tBad (by omega) (by omega) tPrefix
  let u := { t with todo := headTasks (some [finish-cursor]) rest }
  have back : Path accept a initial start finish t u := by
    apply Path.todoStep ordinary a tLive
    have h := CoreRules.step_loopNext lexerS3 { t with todo := rest }
      (prep := prep) (cond := condition) (ann := annotation) (body := body) (rank := [finish-cursor])
    change step lexerS3 { t with todo := marker finish cursor rest } = .next u at h
    rwa [Split.restore_todo tTodo] at h
  refine ⟨u,(Path.of_noAllocation ordinary prepared pEffect.1).trans (callPath.trans back),tInv,⟨tFlags,?_⟩,tEnd,rfl⟩
  intro impossible
  change current.seen+1 = 0 at impossible
  omega


#print axioms covered
end S4Shape.Callee.ScanCoverage.Commit
