import S6.ScanLine.BodyResult
import S6.ScanLine.VendorContext

/-!
[inferred] One common prefix and post-dispatch commit serve all token arms.
Refusals bypass commit; successful arms enter emit_fields at their actual Scope.
-- @ref LLP 0002.003.001#8-the-s6-pilot — full nonspace/noncomment outer body.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 14000000
variable {a : EntryInput} {initial current : LexState} {start finish available cursor bad : Nat} {c : Config} {s : Scope} {rest : List Task}

theorem body_source_join : loopBody = (frontSource++vendorPrelude) ++ ([dispatch]++commit) := rfl

theorem token_body (callees : Callees) (header : LoopHeader a initial start finish available c s current cursor bad)
    (todo : c.todo=ScanSplit.marker finish cursor rest) (inside : cursor < finish)
    (nonspace : spaceByte (byteAt a c.state.mem cursor)=false) (noncomment : commentFlag a c.state.mem cursor=false) :
    BodyResult a initial start finish available c s current cursor bad rest := by
  let byte := c.state.mem (a.source+BitVec.ofNat 64 cursor)
  let startIR := {c with todo := .stmt Scan.body::c.todo}
  let frontBase := {c with todo := .stmt Scan.bodyRightTail::c.todo}
  let frontIR := {frontBase with todo := .stmt (.seq Scan.front Scan.bodyLeftTail)::frontBase.todo}
  have firstStep : step lexerS3 startIR = .next frontIR := by change step lexerS3 {c with todo := .stmt Scan.body::c.todo} = _; rw [Scan.body_front_code]; rfl
  obtain ⟨p,front,frameP,callersP,liveP,invP,inputP,sourceFront,sharedP⟩ :=
    token_front_joint callees a frontBase s initial current start finish cursor available (Split.live_todo header.live _) header.inv header.endInput
      header.source header.fields header.shared inside header.initialBounds.2 nonspace noncomment
  have prefixPath := (SafePath.todoStep firstStep).trans (SafePath.of_checked front)
  have pTodo : p.todo = .stmt Scan.bodyRightTail::c.todo := by cases front.segment <;> assumption
  let frontScope := tokenFront (byteScope s byte) cursor current.base
  have frontEffect : LocalEffect ["c","begin","bad_col"] s frontScope := token_front_effect
  have sourceHeader : LoopScope a frontScope cursor finish :=
    ((header.source.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide)).bind_aux
      (by decide) (by decide) (by decide) (by decide) (by decide)).put_aux (by decide) (by decide) (by decide)
  have sourceFields := fields_local header.fields frontEffect (by simp)
  have base : current.base=initial.base := header.inv.2.2.2.2.2.2.2.2.2.1
  have sourceBad : frontScope.context.read "bad_col" = .ok (Val.nat .u32 (cursor-initial.base+1)) := by
    rw [←base]
    exact read_set_scalar _ _ _ _
  have sourceBegin : machineRead frontScope.context frontScope.loans "begin" = .ok (Val.nat .size cursor) :=
    (read_put_other (by decide : "begin" ≠ "bad_col")).trans (read_bind_scalar (header.source.locals "begin" (by decide)))
  have sourceByte : machineRead frontScope.context frontScope.loans "c" = .ok (Val.nat .u8 byte.toNat) :=
    (read_put_other (by decide : "c" ≠ "bad_col")).trans ((read_bind_other (by decide : "c" ≠ "begin")).trans
      (read_bind_scalar (header.source.locals "c" (by decide))))
  have sourceTokens := (frontEffect.machineRead (by simp : "toks" ∉ ["c","begin","bad_col"])).trans header.tokensRead
  let routedTail : Validator.Showcase.FragmentV1.Stmt := .seq (.seq ScanSplit.route ScanSplit.classification) ScanSplit.increment
  let leftTail : Validator.Showcase.FragmentV1.Stmt := .seq ScanSplit.vendorSetup routedTail
  let leftIR := {p with todo := .stmt leftTail::.stmt ScanSplit.emission::c.todo}
  have splitRight : step lexerS3 p = .next leftIR := by
    rw [←Split.restore_todo pTodo]
    rfl
  let vendorBase := {p with todo := .stmt routedTail::.stmt ScanSplit.emission::c.todo}
  let vendorIR := {vendorBase with todo := .stmt vendorCode::vendorBase.todo}
  have splitLeft : step lexerS3 leftIR = .next vendorIR := rfl
  have prefixPath := prefixPath.trans ((SafePath.todoStep splitRight).trans (SafePath.todoStep splitLeft))
  have vendorInput : Inputs vendorBase [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),("i@1393",u64 cursor),("end@1289",u64 finish),
      ("bad_col@1360",u32 (cursor-initial.base+1))] := by simpa only [Inputs,base,frontBase,vendorBase,byte] using inputP
  have vendorShared : SharedStateAgree scanLineFn vendorBase.frame vendorBase.state frontScope.context := by simpa only [vendorBase,frameP,frontBase] using sharedP
  have byteValue : byteAt a vendorBase.state.mem cursor=byte.toNat := by
    have memory : vendorBase.state.mem=c.state.mem := sharedP.1.trans header.shared.1.symm
    simp only [byteAt,memory,byte]
  obtain ⟨vendor,q,vendorChecked,frameQ,callersQ,sourceVendor,routeReady⟩ :=
    vendor_context callees a c vendorBase frontScope initial current start finish cursor available byte
      (Split.live_todo liveP _) invP header.inv header.flags header.initialBounds inside vendorInput sourceHeader sourceFields sourceBad sourceBegin sourceByte
      sourceTokens header.free vendorShared byteValue
  have prefixPath := prefixPath.trans (SafePath.of_checked vendorChecked)
  have qTodo : q.todo=.stmt routedTail::.stmt ScanSplit.emission::c.todo := by cases vendorChecked.segment <;> assumption
  let routeClassIR := {q with todo := .stmt (.seq ScanSplit.route ScanSplit.classification)::.stmt ScanSplit.increment::.stmt ScanSplit.emission::c.todo}
  have splitRoute : step lexerS3 q = .next routeClassIR := by rw [←Split.restore_todo qTodo]; rfl
  let routeBase := {q with todo := ScanSplit.commitTasks (ScanSplit.marker finish cursor rest)}
  let routeIR := {routeBase with todo := .stmt ScanSplit.route::routeBase.todo}
  have splitClass : step lexerS3 routeClassIR = .next routeIR := by simp only [routeClassIR,routeIR,routeBase,ScanSplit.commitTasks,←todo]; rfl
  have prefixPath := prefixPath.trans ((SafePath.todoStep splitRoute).trans (SafePath.todoStep splitClass))
  have ready : RouteReady a c routeBase (vendorFinal frontScope vendor) initial current start finish cursor available vendor byte := routeReady.with_todo _
  have commonSource : Prefix fullLayouts fullProgram (frontSource++vendorPrelude) s .normal (vendorFinal frontScope vendor) :=
    Prefix.append sourceFront sourceVendor
  cases dispatch_joint callees ready with
  | refused t final code checked frame callers body shared =>
    have path := prefixPath.trans (SafePath.of_checked checked)
    have source : Prefix fullLayouts fullProgram loopBody s (.returned (Val.nat .u32 code)) final := by
      rw [body_source_join]
      exact commonSource.append (Prefix.append_exit (suffix := commit) body (by intro impossible; cases impossible))
    have pending : PendingReturn [u32 code] t := by
      cases checked.segment with | returned _ pending _ values => exact ⟨_,_,pending,values⟩
    exact .returned t final code path (frame.trans (frameQ.trans frameP)) (callers.trans (callersQ.trans callersP)) pending source
      (by simpa only [routeBase,frameQ,vendorBase,frameP,frontBase] using shared)
  | normal t classified next kind depth checked frame callers body shared candidate afterHeader fields locals kindRead =>
    have path := prefixPath.trans (SafePath.of_checked checked)
    have pending : t.todo=ScanSplit.commitTasks (ScanSplit.marker finish cursor rest) := by cases checked.segment <;> assumption
    have currentShared : SharedStateAgree scanLineFn t.frame t.state classified.context := by simpa only [frame] using shared
    obtain ⟨u,final,commitPath,frameU,callersU,todoU,sourceCommit,invU,flagsU,headerU,fieldsU,sharedU,badU,tokensU,freeU,endU,liveU⟩ :=
      commit_joint callees a c t classified initial current start finish cursor next available kind depth rest candidate pending
        afterHeader fields (locals.beginRead.trans ready.beginRead) kindRead (locals.badRead.trans ready.badRead)
        (locals.tokens.trans ready.tokensRead) (by rw [locals.reservations]; exact ready.free) currentShared
    have source : Prefix fullLayouts fullProgram loopBody s .normal final := by
      rw [body_source_join]
      exact commonSource.append (body.append sourceCommit)
    have newHeader : LoopHeader a initial start finish available u final (completedToken current kind depth) next (cursor-initial.base+1) :=
      ⟨liveU,invU,flagsU.1,header.initialBounds,endU,LoopScope.of_cursor headerU,fieldsU,badU,tokensU,freeU,
        (by simpa only [frameU,frame,routeBase,frameQ,vendorBase,frameP,frontBase] using sharedU)⟩
    have progress : cursor < next ∧ next ≤ finish := by
      obtain ⟨_,_,_,_,_,_,_,_,advance,upper,_⟩ := candidate
      exact ⟨advance,upper⟩
    exact .advance u final (completedToken current kind depth) next (cursor-initial.base+1) .normal (path.trans commitPath)
      (frameU.trans (frame.trans (frameQ.trans frameP))) (callersU.trans (callers.trans (callersQ.trans callersP))) todoU source (Or.inl rfl) newHeader (by omega)

#print axioms token_body
end S6.ScanLine
