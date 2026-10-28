import S6.ScanLine.ClassifySource
import Validator.Showcase.LexerCore.ScanCommit.Step

/-!
[inferred] One commit join serves every successful token arm. Arithmetic is
supplied by the existing Candidate invariant; source writes and the actual
emit_fields call establish the next full joint loop header.
-- @ref LLP 0002.003.001#8-the-s6-pilot — classification, emission and common loop back edge.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem commit_joint (callees : Callees) (a : EntryInput) (origin c : Config) (s : Scope)
    (initial current : LexState) (start finish cursor next available kind depth : Nat) (rest : List Task)
    (candidate : ScanSplit.Candidate a origin c initial current start finish cursor next available kind depth)
    (todo : c.todo = ScanSplit.commitTasks (ScanSplit.marker finish cursor rest))
    (header : CursorScope a s next finish) (fields : FieldsAgree s.context {current with depth})
    (beginRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size cursor))
    (kindRead : machineRead s.context s.loans "kind" = .ok (Val.nat .u32 kind))
    (badRead : s.context.read "bad_col" = .ok (Val.nat .u32 (cursor-initial.base+1)))
    (tokensRead : machineRead s.context s.loans "toks" = .ok (.buffer (Simple.tokenBuffer a)))
    (free : s.context.reservations.any (fun r => r.1 == "toks") = false)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context) :
    ∃ t final,
      SafePath a c t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      t.todo = ScanSplit.headTasks (some [finish-cursor]) rest ∧
      Prefix fullLayouts fullProgram commit s .normal final ∧
      ScanInvariant a t initial (completedToken current kind depth) start finish next available ∧
      ScanHeaderFlags initial (completedToken current kind depth) start next ∧
      CursorScope a final next finish ∧ FieldsAgree final.context (completedToken current kind depth) ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧
      final.context.read "bad_col" = .ok (Val.nat .u32 (cursor-initial.base+1)) ∧
      machineRead final.context final.loans "toks" = .ok (.buffer (Simple.tokenBuffer a)) ∧
      final.context.reservations.any (fun r => r.1 == "toks") = false ∧
      Inputs t [("end@1289",u64 finish)] ∧ LiveFrame scanLineFn t := by
  obtain ⟨inv,flags,initialBounds,live,src,tokens,pool,tokPrefix,advance,nextBound,kindBound,depthBound,inputs⟩ := candidate
  have fullInv := inv
  obtain ⟨_,_,_,bounded,startBound,cursorBound,finishBound,nref,line,base,
    seen,depthCharge,count,oldInputs,oldBad,oldPrefix,credit,room,tail⟩ := inv
  have hn : a.n ≤ 16777214 := src.1.1.1
  obtain ⟨p,prepared,pLive,pFrame,pEffect,pInputs,pTodo⟩ :=
    ScanSplit.Commit.prepare a c initial current start finish cursor next kind depth (ScanSplit.marker finish cursor rest)
      live inputs (by omega) (by change current.seen+1 ≤ 9007199254740991; omega) (by omega) (by omega) todo
  let state := ScanSplit.Commit.preEmit current kind depth
  have stateEq : ScanSplit.Commit.preEmit {current with depth} kind depth = state := rfl
  have afterBounded := (completed_token_bounded a initial current start finish cursor next kind depth bounded nref
    initialBounds.1 startBound advance nextBound finishBound seen depthCharge depthBound kindBound credit room).1
  have stateBounded : state.Bounded a :=
    ⟨bounded.1,afterBounded.2⟩
  obtain ⟨sourcePrefix,classifiedFields,classifiedHeader,sourceEffect⟩ :=
    classification_source header fields kindRead (by change current.seen+1 ≤ 9007199254740991; omega)
  let classified := classifyFinal s {current with depth} kind
  have classifiedFields : FieldsAgree classified.context state := by simpa only [stateEq] using classifiedFields
  have classifiedBegin := (sourceEffect.machineRead (by simp : "begin" ∉ ["s"])).trans beginRead
  have classifiedKind := (sourceEffect.machineRead (by simp : "kind" ∉ ["s"])).trans kindRead
  have classifiedBad := (sourceEffect.reads "bad_col" (by simp)).trans badRead
  have classifiedTokens := (sourceEffect.machineRead (by simp : "toks" ∉ ["s"])).trans tokensRead
  have stateInputs : Inputs p (state.values "s@1319") := pInputs.append.1.append.1
  have badInput : Inputs p [("bad_col@1360",u32 (cursor-initial.base+1))] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact pInputs _ (by simp [ScanSplit.Commit.extras])
  have pShared : SharedStateAgree scanLineFn p.frame p.state classified.context :=
    ⟨pEffect.2.1.trans (shared.1.trans (congrArg State.mem sourceEffect.heap.symm)),
      pEffect.2.2.1.trans (shared.2.1.trans (congrArg State.initialized sourceEffect.heap.symm)),
      state_inouts classifiedFields classifiedBad (stateInputs.join badInput)⟩
  have pSource := source_of_same_bytes src pFrame pEffect.2.1 pEffect.2.2.1
  have pTokens := tokens_of_same_bytes tokens pFrame pEffect.2.1 pEffect.2.2.1
  have pPool := pool_of_same_bytes pool pFrame pEffect.2.1 pEffect.2.2.1
  have pPrefix := tokenPrefix_of_same_bytes tokPrefix pEffect.2.1 pEffect.2.2.1
  let callBase := {p with todo := ScanSplit.marker finish cursor rest}
  have column := emit_column_source classifiedFields (Bool.or_eq_false_iff.mp classifiedHeader.caller.state).2
    classifiedBegin (by change current.base ≤ cursor; omega) (by change cursor+1 ≤ 9007199254740991; omega)
  obtain ⟨t,final,call,callEffect,sourceCall,finalFields,finalHeader,callShared,afterInputs,afterPrefix,iRead,afterBad,
    sourceBad,sourceTokens,sourceFree,tLive,tSource,tTokens⟩ :=
    emit_call_joint callees a callBase classified state kind cursor next (cursor-current.base+1)
      (available-(current.ntok-initial.ntok)) (cursor-initial.base+1) (Split.live_todo pLive _) pSource pTokens stateBounded
      pPrefix credit kindBound (by omega) (by omega) (by omega) (by omega) (fun _ => by omega)
      stateInputs pInputs.append.2 classifiedHeader classifiedFields classifiedKind classifiedBegin column
      classifiedTokens classifiedBad badInput (by change ((classifyFinal s {current with depth} kind).context.reservations.any _) = false; rw [sourceEffect.reservations]; exact free) pShared rfl
  have tTodo : t.todo = ScanSplit.marker finish cursor rest := by cases call.segment <;> assumption
  have endInput : Inputs t [("end@1289",u64 finish)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact (callEffect.2.2.2.2.2.2.2.1 "end@1289" (by rw [Scan.scan_readonly]; simp [Scan.scanReadonly]) (by simp)).trans
      (pInputs ("end@1289",u64 finish) (by simp [ScanSplit.Commit.extras]))
  have cursorInput : Inputs t [("i@1393",u64 next)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact iRead.trans (pInputs ("i@1393",u64 next) (by simp [ScanSplit.Commit.extras]))
  have tPool : Pool a t := pool_of_immutable pPool callEffect.1 callEffect.2.2.2.2.2.1 call.immutable
  have stateAfter : ({state with ntok := state.ntok+(if state.nref=0 then 1 else 0)} : LexState) = completedToken current kind depth := rfl
  have tState : Inputs t ((completedToken current kind depth).values "s@1319") := by simpa only [stateAfter] using afterInputs
  obtain ⟨tInv,tFlags⟩ := scan_invariant_after_token a origin t initial current start finish cursor next available kind depth
    (cursor-initial.base+1) fullInv flags initialBounds.1 advance nextBound depthBound kindBound tSource tTokens tPool
      (tState.join cursorInput) afterBad (by omega) (by omega) afterPrefix
  let u := {t with todo := ScanSplit.headTasks (some [finish-cursor]) rest}
  have back : step lexerS3 t = .next u := by
    have result := CoreRules.step_loopNext lexerS3 {t with todo := rest}
      (prep := Scan.prep) (cond := Scan.condition) (ann := Scan.annotation) (body := Scan.body) (rank := [finish-cursor])
    change step lexerS3 {t with todo := ScanSplit.marker finish cursor rest} = .next u at result
    rwa [Split.restore_todo tTodo] at result
  have preparedSafe : SafePath a c p := ⟨prepared.count,prepared.steps,prepared.safe,prepared.immutable⟩
  have callSafe : SafePath a p t := by
    have path := SafePath.of_checked call
    change SafePath a {p with todo := .stmt Scan.emissionStatement::ScanSplit.marker finish cursor rest} t at path
    rwa [Split.restore_todo pTodo] at path
  have backSafe : SafePath a t u := ⟨1,.single back,by simp only [AccessSafe,back]; exact ⟨Or.inl rfl,trivial⟩,immutable_refl _ _ _⟩
  have source : Prefix fullLayouts fullProgram commit s .normal final := by
    have suffix : commit = commit.take 3 ++ [.invoke "emit" emitArgs] := rfl
    rw [suffix]
    exact Prefix.append sourcePrefix (Prefix.invoke sourceCall Prefix.nil)
  refine ⟨u,final,preparedSafe.trans (callSafe.trans backSafe),callEffect.1.trans pFrame,
    callEffect.2.1.trans prepared.effect.2.1,rfl,source,tInv,⟨tFlags,?_⟩,finalHeader,?_,?_,sourceBad,sourceTokens,sourceFree,endInput,
    Split.live_todo tLive _⟩
  · intro impossible
    change current.seen+1=0 at impossible
    omega
  · simpa only [stateAfter] using finalFields
  · simpa only [callBase,pFrame] using callShared

#print axioms commit_joint
end S6.ScanLine
