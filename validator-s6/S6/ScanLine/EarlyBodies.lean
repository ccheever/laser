import S6.ScanLine.BodyResult
import S6.ScanLine.FrontSource
import S6.ScanLine.Whitespace

/-!
[inferred] Whitespace and comments exit before token classification. Their
actual continue/break transitions share the ordinary loop annotations.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete outer early-exit arms.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 10000000
variable {a : EntryInput} {initial current : LexState} {start finish available cursor bad : Nat} {c : Config} {s : Scope} {rest : List Task}

theorem whitespace_body (callees : Callees) (header : LoopHeader a initial start finish available c s current cursor bad)
    (todo : c.todo=ScanSplit.marker finish cursor rest) (inside : cursor < finish)
    (space : spaceByte (byteAt a c.state.mem cursor)=true) :
    BodyResult a initial start finish available c s current cursor bad rest := by
  have bound : finish ≤ a.n := header.inv.2.2.2.2.2.2.1
  have hn := header.source.view.maxInput
  obtain ⟨t,path,frame,inv,endInput,tTodo,decrease⟩ := Scan.whitespace_back_edge a c initial current start finish cursor available rest
    header.live.shape header.live.distinct header.inv header.endInput inside space todo
  have live := read_path_live path (Split.live_todo header.live _)
  let byte := c.state.mem (a.source+BitVec.ofNat 64 cursor)
  let loaded := byteScope s byte
  let final := put loaded "i" (Val.nat .size (cursor+1))
  have loadedHeader : LoopScope a loaded cursor finish := header.source.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide)
  have loadPath : ExprPath fullLayouts fullProgram (.index "b" (.var "i")) s (Val.nat .u8 byte.toNat) s := by
    simpa only [byte,header.shared.1,byteAt] using header.source.view.index (.var "i") (ExprPath.var header.source.cursor) (by omega)
  have loadedRead : machineRead loaded.context loaded.loans "c" = .ok (Val.nat .u8 byte.toNat) := read_bind_scalar (header.source.locals "c" (by decide))
  have test := scalar_predicate_call callees a .space byte loaded (ExprPath.var loadedRead)
  have first : Prefix fullLayouts fullProgram (loopBody.take 2) s .continueLoop final := by
    change Prefix fullLayouts fullProgram [.binding false "c" none (.index "b" (.var "i")),.branch (.call "space" [.var "c"]) whitespace []] s .continueLoop final
    apply Prefix.binding loadPath
    apply Prefix.branch test
    simp only [ScalarPredicate.meaning,show spaceByte byte.toNat=true from space,ite_true,List.append_nil]
    rw [whitespace_shape]
    exact whitespace_source loadedHeader.cursor loadedHeader.writeCursor (by change cursor+1 ≤ 9007199254740991; omega)
  have source : Prefix fullLayouts fullProgram loopBody s .continueLoop final := by
    have joined := Prefix.append_exit (suffix := loopBody.drop 2) first (by intro impossible; cases impossible)
    simpa only [List.take_append_drop] using joined
  have localEffect : LocalEffect ["c","i"] s final := (LocalEffect.bind (by simp)).trans (LocalEffect.put (by simp))
  have fields := fields_local header.fields localEffect (by simp)
  have afterScope := loadedHeader.put_cursor (next := cursor+1)
  have effect := path
  obtain ⟨_,_,_,_,_,callers,readEffect⟩ := effect
  have shared : SharedStateAgree scanLineFn c.frame t.state final.context :=
    shared_read_effect (localEffect.shared_scan (by simp) (by simp) header.shared) readEffect
  have afterHeader : LoopHeader a initial start finish available t final current (cursor+1) bad :=
    ⟨live,inv,header.flags,header.initialBounds,endInput,afterScope,fields,(localEffect.reads "bad_col" (by simp)).trans header.badRead,
      (localEffect.machineRead (by simp : "toks" ∉ ["c","i"])).trans header.tokensRead,
      (by simpa only [localEffect.reservations] using header.free),(by simpa only [frame] using shared)⟩
  exact .advance t final current (cursor+1) bad .continueLoop (SafePath.of_alloc (read_path_alloc path (fun _ member => member)))
    frame callers tTodo source (Or.inr rfl) afterHeader decrease

theorem comment_body (callees : Callees) (header : LoopHeader a initial start finish available c s current cursor bad)
    (todo : c.todo=ScanSplit.marker finish cursor rest) (inside : cursor < finish)
    (nonspace : spaceByte (byteAt a c.state.mem cursor)=false) (comment : commentFlag a c.state.mem cursor=true) :
    BodyResult a initial start finish available c s current cursor bad rest := by
  have bound : finish ≤ a.n := header.inv.2.2.2.2.2.2.1
  have hn : a.n ≤ 16777214 := header.inv.1.1.1.1
  have input : Inputs c (frontInput cursor current.base) := by
    intro pair member
    simp only [frontInput,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact invariant_inputs header.inv _ (by simp [LexState.values])
  obtain ⟨env,run,byteRead,captures⟩ := front_certificate a c.state.mem cursor finish current.base hn inside bound nonspace
  have run : CoreRules.Symbolic.execControl (readAtAtom a c.state.mem Scan.scanKeep) scanLineFn.locals Scan.scanKeep (Scan.sourceLengths a)
      (frontInput cursor current.base) Scan.front = .ok (env,.breakLoop) := by simpa only [comment,ite_true] using run
  let startIR := {c with todo := .stmt Scan.body::c.todo}
  let firstIR := {c with todo := .stmt (.seq Scan.front Scan.bodyLeftTail)::.stmt Scan.bodyRightTail::c.todo}
  let frontBase := {c with todo := .stmt Scan.bodyLeftTail::.stmt Scan.bodyRightTail::c.todo}
  let frontIR := {frontBase with todo := .stmt Scan.front::frontBase.todo}
  have step0 : step lexerS3 startIR = .next firstIR := by change step lexerS3 {c with todo := .stmt Scan.body::c.todo} = _; rw [Scan.body_front_code]; rfl
  have step1 : step lexerS3 firstIR = .next frontIR := rfl
  obtain ⟨r,front,frame,readEffect,agree,stack⟩ := read_at_exec a frontBase Scan.scanKeep (Split.live_todo header.live _) header.inv.1 (by decide) input run
  have callers : r.callers=c.callers := by cases front.segment <;> assumption
  have rInv := invariant_of_alloc header.inv frame readEffect (fun _ member => member)
  have rEnd : Inputs r [("end@1289",u64 finish)] := by
    intro pair member
    cases List.mem_singleton.mp member
    rw [frame,readEffect.params "end@1289" (by simp [Scan.scanKeep,Scan.scanReadonly])]
    exact header.endInput ("end@1289",u64 finish) (by simp)
  obtain ⟨remaining,pending⟩ : ∃ remaining, r.todo=.stmt .breakLoop::remaining := by
    cases front.segment with | breakLoop path pending scope => exact ⟨_,pending⟩
  have nearest : loopExit false remaining = .ok (.loopBreak Scan.annotation::rest) := by
    have same := stack false
    simpa only [pending,frontBase,todo,ScanSplit.marker,loopExit,Bool.false_eq_true,ite_false,Pure.pure,Except.pure] using same
  let breakIR := {r with todo := .loopBreak Scan.annotation::rest}
  let finalIR := {r with todo := rest}
  have breakStep : step lexerS3 r = .next breakIR := by
    have step := CoreRules.step_breakLoop lexerS3 {r with todo := []} nearest
    simpa only [←pending] using step
  have reads : Inputs r [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact invariant_inputs rInv _ (by simp)
    · exact rEnd _ (by simp)
  have check := Scan.invariant_checks rInv.1 cursor finish (by have := rInv.2.2.2.2.2.1; omega) bound reads
  have checkStep : step lexerS3 breakIR = .next finalIR := CoreRules.step_loopBreak lexerS3 finalIR check
  have path : SafePath a startIR finalIR :=
    (SafePath.todoStep step0).trans ((SafePath.todoStep step1).trans ((SafePath.of_checked front).trans
      ((SafePath.todoStep breakStep).trans (SafePath.todoStep checkStep))))
  let final := byteScope s (c.state.mem (a.source+BitVec.ofNat 64 cursor))
  have localEffect : LocalEffect ["c"] s final := LocalEffect.bind (by simp)
  have source := front_source callees a c s current cursor finish header.live header.inv.1 header.source header.fields header.shared
    inside bound (by have base := header.inv.2.2.2.2.2.2.2.2.2.1; have startBound := header.inv.2.2.2.2.1; have initialBase := header.initialBounds.2; omega) nonspace
  have source : Prefix fullLayouts fullProgram frontSource s .breakLoop final := by simpa only [comment,ite_true] using source
  have body : Prefix fullLayouts fullProgram loopBody s .breakLoop final := by
    have joined := Prefix.append_exit (suffix := loopBody.drop 5) source (by intro impossible; cases impossible)
    simpa only [frontSource,List.take_append_drop] using joined
  have shared : SharedStateAgree scanLineFn c.frame r.state final.context :=
    shared_alloc_read_effect (localEffect.shared_scan (by simp) (by simp) header.shared)
      (alloc_effect_protect readEffect (fun name member => readEffect.params name (List.mem_append_left _ member)))
  have rLive := header.live.after frame callers readEffect.grows
    (readEffect.fresh (fun b hb => (header.live.bounds b hb).1) header.live.fresh)
  have afterHeader : LoopHeader a initial start finish available finalIR final current cursor bad :=
    ⟨Split.live_todo rLive _,rInv,header.flags,header.initialBounds,rEnd,
      header.source.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide),fields_local header.fields localEffect (by simp),
      (localEffect.reads "bad_col" (by simp)).trans header.badRead,
      (localEffect.machineRead (by simp : "toks" ∉ ["c"])).trans header.tokensRead,
      (by simpa only [localEffect.reservations] using header.free),(by simpa only [finalIR,frame] using shared)⟩
  exact .break_ finalIR final path frame callers rfl body afterHeader

#print axioms whitespace_body
#print axioms comment_body
end S6.ScanLine
