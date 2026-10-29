import S6.LexSpans.Entry
import S6.ScanLine.NumericCallee
import Validator.Showcase.LexerLeaf.Scanners.Common

/-!
[inferred] A read-only lookahead source call is obtained from the assumed joint
at an existing S3 prepared frame. The frame is internal to this proof; the
source caller and scan_line's IR callers remain arbitrary.
-- @ref LLP 0002.003.001#8-the-s6-pilot — local adapter for lookahead expressions.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def atEntry (s : Scope) (a : EntryInput) (index : Nat) : Scope :=
  calleeScope atFn s.context [("b",.buffer (sourceBuffer a)),("i",Val.nat .size index)]

theorem at_inline_call (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (index : Nat)
    (live : LiveFrame lexSpansFn c) (src : Source a c)
    (heap : Joint.Entry.heap c s)
    (buffer : machineRead s.context s.loans "b" = .ok (.buffer (sourceBuffer a)))
    (indexSmall : index < 2^64)
    (arg : ExprPath fullLayouts fullProgram actual (readBorrow s "b") (Val.nat .size index) (readBorrow s "b")) :
    ExprPath fullLayouts fullProgram (.call "at" [.var "b",actual]) s
      (Val.nat .u8 (if index < a.n+64 then byteAt a s.context.heap.mem index else 0)) s := by
  have currentRank : 0 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have bound := live.callers caller member
    change 4 < callRank caller.frame.function at bound
    omega
  let callee := Scanners.atCallee a c "$S6_inline_at" (BitVec.ofNat 64 index)
  have ready : FrameReady LaserFragment.fn_944 callee := Scanners.at_ready live.fresh currentRank ranks
  have calleeSource : Source a callee := Scanners.at_source src
  have calleeInputs : Inputs callee [("i@698",u64 index)] := by
    intro nv member
    simp only [List.mem_singleton] at member
    subst nv
    simp [callee,Scanners.atCallee,Scanners.atFrame,Frame.read,Frame.binding,State.setCell,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64]
  let entry := atEntry s a index
  have plain : Plain.ContextOK entry.context := by
    intro pair member
    simp only [entry,atEntry,calleeScope,callEntry,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · trivial
    · exact ⟨rfl,rfl⟩
  have nativeIndex : (BitVec.ofNat 64 index).toNat = index := by simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt indexSmall]
  have contract : Joint.Entry.at a {callee with callers := stoppedCallers callee.callers} entry :=
    by
    have readable := buffer_readable (context_read_of_machine_read buffer)
    change s.context.reservations.any (fun r => r.1 == "b" && r.2) = false at readable
    refine ⟨BitVec.ofNat 64 index,calleeSource,calleeInputs,?_,by rw [nativeIndex]; rfl,heap⟩
    simp [Joint.Entry.source,entry,atEntry,calleeScope,callEntry,machineRead,Surface.Context.read,
      List.find?,readable,Bind.bind,Except.bind,Pure.pure,Except.pure]
    intro member
    have bad := List.any_eq_false.mp readable ((sourceBuffer a).region,true) member
    exact bad rfl
  let n := if index < a.n+64 then byteAt a c.state.mem index else 0
  have specification : ∃ values t,
      Checked lexerS3 a LaserFragment.fn_944.body {callee with callers := stoppedCallers callee.callers} .returned values t ∧
      ∃ value, values = [u8 value] ∧ value = n ∧
        Effect LaserFragment.fn_944 {callee with callers := stoppedCallers callee.callers} t (fun _ => False) := by
    let guarded := {callee with callers := stoppedCallers callee.callers}
    obtain ⟨mode,values,t,count,segment,post,safe,immutable⟩ :=
      (helper_summaries a).at guarded (BitVec.ofNat 64 index) LaserFragment.fn_944 (by rfl) guarded
        ⟨ready.1,⟨rfl,frame_ready_stopped ready⟩,calleeSource,calleeInputs⟩
    cases mode <;> simp only [Posts.at,returns] at post
    obtain ⟨valuesEq,effect⟩ := post
    refine ⟨values,t,⟨count,segment,safe,immutable⟩,n,?_,rfl,effect⟩
    simpa only [nativeIndex,guarded,callee,Scanners.atCallee,State.setCell,n] using valuesEq
  obtain ⟨value,_,final,_,_,same,_,body,heapFinal⟩ :=
    numeric_callee_spec callees.at_joint.1 a callee entry ready contract rfl rfl plain (by cbv) heap specification
  subst value
  have args : ArgumentsPath fullLayouts fullProgram atFn atFn.params [.var "b",actual]
      [] [] s.context.reservations s.loans s entry s.context [] :=
    ArgumentsPath.cons (ExprPath.var buffer) rfl rfl (ArgumentsPath.cons arg rfl rfl ArgumentsPath.nil)
  have copy : copyOut s.context final.context [] = .ok s.context := by
    simp only [copyOut,callExit,heapFinal,entry,atEntry,calleeScope,callEntry,List.foldlM,Pure.pure,Except.pure]
  have sourceCall := ExprPath.call (fn := atFn) (layouts := fullLayouts) (p := fullProgram) rfl args body copy
  simpa only [n,heap.1,show atFn.name = "at" from rfl] using sourceCall

#print axioms at_inline_call
end S6.LexSpans
