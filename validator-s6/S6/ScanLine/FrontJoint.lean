import S6.ScanLine.FrontSource
import S6.ScanLine.Invariant
import Validator.Showcase.LexerCore.ScanIdentPunct.Column

/-!
[inferred] The common nonspace front composes one initialized-read/at prefix
with the existing diagnostic-column certificate. Comment exits bypass that
write exactly as the source and IR do.
-- @ref LLP 0002.003.001#8-the-s6-pilot — common body ingress with complete observations.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem token_front_effect : LocalEffect ["c","begin","bad_col"] s (tokenFront (byteScope s byte) cursor base) :=
  (LocalEffect.bind (by simp : "c" ∈ ["c","begin","bad_col"])).trans
    ((LocalEffect.bind (by simp : "begin" ∈ ["c","begin","bad_col"])).trans (LocalEffect.put (by simp)))

theorem token_front_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame scanLineFn c) (inv : ScanInvariant a c initial current start finish cursor available)
    (endInput : Inputs c [("end@1289",u64 finish)])
    (header : LoopScope a s cursor finish) (fields : FieldsAgree s.context current)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (inside : cursor < finish) (initialBase : initial.base ≤ start)
    (nonspace : spaceByte (byteAt a c.state.mem cursor)=false) (noncomment : commentFlag a c.state.mem cursor=false) :
    ∃ t,
      Checked lexerS3 a (.seq Scan.front Scan.bodyLeftTail) c .normal [] t ∧
      t.frame=c.frame ∧ t.callers=c.callers ∧ LiveFrame scanLineFn t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t [("c@1484",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 cursor))),
        ("begin@1610",u64 cursor),("i@1393",u64 cursor),("end@1289",u64 finish),
        ("bad_col@1360",u32 (cursor-current.base+1))] ∧
      Prefix fullLayouts fullProgram frontSource s .normal (tokenFront (byteScope s (c.state.mem (a.source+BitVec.ofNat 64 cursor))) cursor current.base) ∧
      SharedStateAgree scanLineFn c.frame t.state (tokenFront (byteScope s (c.state.mem (a.source+BitVec.ofNat 64 cursor))) cursor current.base).context := by
  have src := inv.1
  have hn : a.n ≤ 16777214 := src.1.1.1
  have startBound : start ≤ cursor := inv.2.2.2.2.1
  have bound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have base : current.base=initial.base := inv.2.2.2.2.2.2.2.2.2.1
  have input : Inputs c (frontInput cursor current.base) := by
    intro pair member
    simp only [frontInput,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact invariant_inputs inv _ (by simp)
    · exact invariant_inputs inv _ (by simp [LexState.values])
  obtain ⟨env,run,byteRead,captures⟩ := front_certificate a c.state.mem cursor finish current.base hn inside bound nonspace
  have run : CoreRules.Symbolic.execControl (readAtAtom a c.state.mem Scan.scanKeep) scanLineFn.locals Scan.scanKeep (Scan.sourceLengths a)
      (frontInput cursor current.base) Scan.front = .ok (env,.normal) := by simpa only [noncomment,Bool.false_eq_true,ite_false] using run
  let frontBase := {c with todo := .stmt Scan.bodyLeftTail::c.todo}
  obtain ⟨r,front,frameR,readR,agreeR,stackR⟩ := read_at_exec a frontBase Scan.scanKeep (Split.live_todo live _) src (by decide) input run
  have callersR : r.callers=c.callers := by cases front.segment <;> assumption
  have rLive := live.after frameR callersR readR.grows (readR.fresh (fun b hb => (live.bounds b hb).1) live.fresh)
  have rInv := invariant_of_alloc inv frameR readR (fun _ member => member)
  let columnBase := {r with todo := c.todo}
  let ro := Scan.Column.keep++["c@1484","begin@1610"]
  have arguments : Inputs columnBase (Scan.Column.inputEnv cursor current.base) := by
    intro pair member
    simp only [Scan.Column.inputEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact agreeR _ _ (captures noncomment).2.1
    · exact agreeR _ _ (captures noncomment).2.2
  have columnRun := (exec_protect ["c@1484","begin@1610"] Scan.Column.keep scanLineFn.locals
    CoreRules.Symbolic.noLengths Scan.bodyLeftTail
      (by simp [Avoids,Scan.Column.body_shape,Scan.Column.arithmetic_shape,Scan.Column.conversion_shape,Scan.Column.write_shape])
      (Scan.Column.inputEnv cursor current.base)).trans (Scan.Column.column_exec _ Scan.Column.declarations cursor current.base (by omega) (by omega))
  obtain ⟨t,column,frameT,readT,agreeT⟩ := CoreRules.Symbolic.exec_sound lexerS3 a Scan.bodyLeftTail columnBase rLive.shape rLive.distinct
    (agrees_of_inputs arguments) (CoreRules.Symbolic.noLengths_sound _ _) columnRun
  have callersT : t.callers=r.callers := by cases column.segment <;> assumption
  have tLive := rLive.local frameT callersT readT
  have badInput : Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] := by
    apply inputs_of_agrees agreeT
    simp [Scan.Column.outputEnv,CoreRules.Symbolic.read,List.find?,Option.toExcept]
  have kept : ∀ name ∈ Scan.scanKeep, name ≠ "bad_col@1360" → name ∈ ro := by
    intro name member different
    exact List.mem_append_left _ (List.mem_filter.mpr ⟨member,by simpa using different⟩)
  have tInv := invariant_new_bad rInv frameT readT kept badInput (by omega) (by omega)
  have frontRest : r.todo = .stmt Scan.bodyLeftTail::c.todo := by cases front.segment <;> assumption
  have whole : Checked lexerS3 a (.seq Scan.front Scan.bodyLeftTail) c .normal [] t := CoreRules.checked_seq front column
  let final := tokenFront (byteScope s (c.state.mem (a.source+BitVec.ofNat 64 cursor))) cursor current.base
  have sourceEffect : LocalEffect ["c","begin","bad_col"] s final := token_front_effect
  have finalFields := fields_local fields sourceEffect (by simp)
  have finalBad : final.context.read "bad_col" = .ok (Val.nat .u32 (cursor-current.base+1)) := read_set_scalar _ _ _ _
  have afterState : Inputs t (current.values "s@1319") := by
    intro pair member
    exact invariant_inputs tInv pair (List.mem_append_left _ member)
  have memory : t.state.mem = final.context.heap.mem := readT.2.1.trans (readR.memory.trans shared.1)
  have initialized : t.state.initialized = final.context.heap.initialized := readT.2.2.1.trans (readR.initialized.trans shared.2.1)
  have finalShared : SharedStateAgree scanLineFn c.frame t.state final.context := by
    have currentShared : SharedStateAgree scanLineFn t.frame t.state final.context :=
      ⟨memory,initialized,state_inouts finalFields finalBad (afterState.join badInput)⟩
    simpa only [frameT,frameR,columnBase,frontBase] using currentShared
  have carry : Inputs t [("c@1484",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 cursor))),
      ("begin@1610",u64 cursor),("i@1393",u64 cursor),("end@1289",u64 finish),("bad_col@1360",u32 (cursor-current.base+1))] := by
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl
    · rw [frameT,readT.2.2.2.2.2 "c@1484" (by simp [ro])]
      exact agreeR _ _ byteRead
    · rw [frameT,readT.2.2.2.2.2 "begin@1610" (by simp [ro])]
      exact agreeR _ _ (captures noncomment).1
    · exact invariant_inputs tInv _ (by simp)
    · rw [frameT,readT.2.2.2.2.2 "end@1289" (kept _ (by simp [Scan.scanKeep,Scan.scanReadonly]) (by decide)),frameR,
        readR.params "end@1289" (by simp [Scan.scanKeep,Scan.scanReadonly])]
      exact endInput ("end@1289",u64 finish) (by simp)
    · exact badInput _ (by simp)
  have source := front_source callees a c s current cursor finish live src header fields shared inside bound (by omega) nonspace
  refine ⟨t,whole,frameT.trans frameR,callersT.trans callersR,tLive,tInv,carry,?_,finalShared⟩
  simpa only [noncomment,Bool.false_eq_true,ite_false] using source

#print axioms token_front_joint
end S6.ScanLine
