import S6.ScanLine.StateInputs
import S6.ScanLine.AllocIR
import S6.ScanLine.PunctDepthSource

/-!
[inferred] Opening and closing stages compose with their source prefixes and
reconstruct every State field and bad_col at the join, including real depth.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete bracket-depth correspondence.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def depthKeep : List Name := postRO++["i@1393","kind@1773"]
def punctDepthFinal (s : Scope) (byte : BitVec 8) (depth : Nat) : Scope :=
  punctClosed (punctOpened s byte depth) byte (opened byte depth)

theorem depth_keep_scan : ∀ name ∈ Scan.scanReadonly, name ≠ "s@1319.depth" → name ∈ depthKeep := by
  intro name member different
  exact List.mem_append_left _ (List.mem_append_left _ (List.mem_filter.mpr ⟨member,by simpa using different⟩))

theorem punct_depth_joint (a : EntryInput) (c : Config) (s : Scope) (state : LexState) (bad cursor finish : Nat) (byte : BitVec 8)
    (live : LiveFrame scanLineFn c) (src : Source a c)
    (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state)
    (byteRead : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat))
    (badRead : s.context.read "bad_col" = .ok (Val.nat .u32 bad))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (input : Inputs c (state.values "s@1319" ++ [("bad_col@1360",u32 bad)]))
    (byteInput : Inputs c [("c@1484",.bits .w8 byte)]) (room : state.depth+1 ≤ 16777214) :
    ∃ t, Checked lexerS3 a punctDepth c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      CoreRules.ReadEffect depthKeep c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram punctDepthSource s .normal (punctDepthFinal s byte state.depth) ∧
      FieldsAgree (punctDepthFinal s byte state.depth).context {state with depth := closed byte (opened byte state.depth)} ∧
      CursorScope a (punctDepthFinal s byte state.depth) cursor finish ∧
      SharedStateAgree scanLineFn c.frame t.state (punctDepthFinal s byte state.depth).context ∧
      LocalEffect ["s"] s (punctDepthFinal s byte state.depth) ∧
      LiveFrame scanLineFn t ∧ Source a t ∧
      Inputs t (({state with depth := closed byte (opened byte state.depth)}).values "s@1319" ++ [("bad_col@1360",u32 bad)]) := by
  let initial := {c with todo := .stmt punctDepth::c.todo}
  let openStart := {c with todo := .stmt punctOpen::.stmt punctClose::c.todo}
  have splitDepth : step lexerS3 initial = .next openStart := rfl
  have admin := CoreRules.ReadPath.todoStep lexerS3 a depthKeep initial splitDepth
  have openInput : Inputs openStart [("c@1484",.bits .w8 byte),("s@1319.depth",u64 state.depth)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact byteInput _ (by simp)
    · cases List.mem_singleton.mp member
      exact input _ (by simp [LexState.values])
  obtain ⟨openEnv,openRun,openHas⟩ := open_exec byte state.depth room
  have openRun := (exec_protect ["i@1393","kind@1773"] postRO scanLineFn.locals CoreRules.Symbolic.noLengths punctOpen
    (by simp [Avoids,punctOpen_shape,punctOpenPrep_shape,punctOpenYes_shape,punctOk_shape]) _).trans openRun
  obtain ⟨m,openPath,mLive,mTodo,mAgree⟩ := finite_scalar_stage (c := openStart) (Split.live_todo live _) rfl openInput openRun
  have openDepth : m.frame.read m.state "s@1319.depth" = .ok (u64 (opened byte state.depth)) :=
    mAgree _ _ (openHas ("s@1319.depth",u64 (opened byte state.depth)) (by simp))
  have closeInput : Inputs m [("c@1484",.bits .w8 byte),("s@1319.depth",u64 (opened byte state.depth))] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · have read := read_path_inputs openPath (show Inputs openStart [("c@1484",.bits .w8 byte)] from byteInput)
        (by simp [postRO,extra])
      exact read _ (by simp)
    · cases List.mem_singleton.mp member
      exact openDepth
  obtain ⟨closeEnv,closeRun,closeHas⟩ := close_exec byte (opened byte state.depth)
    (by have := (depth_bounds byte state.depth).1; omega)
  have closeRun := (exec_protect ["i@1393","kind@1773"] postRO scanLineFn.locals CoreRules.Symbolic.noLengths punctClose
    (by simp [Avoids,punctClose_shape,punctClosePrep_shape,punctCloseYes_shape,punctOk_shape]) _).trans closeRun
  obtain ⟨t,closePath,tLive,tTodo,tAgree⟩ := finite_scalar_stage mLive mTodo closeInput closeRun
  have whole := admin.trans (openPath.trans closePath)
  have data := whole
  obtain ⟨_,_,_,_,frame,callers,effect⟩ := data
  have afterInputs := depth_inputs_update (c := initial) input whole depth_keep_scan
    (tAgree _ _ (closeHas ("s@1319.depth",u64 (closed byte (opened byte state.depth))) (by simp)))
  have openSource := punct_open_source header fields byteRead (by change state.depth+1 ≤ 9007199254740991; omega)
  have openHeader := punct_open_header (byte := byte) header fields
  have openFields := punct_open_fields (byte := byte) fields
  have openEffect := punct_open_effect (byte := byte) fields
  have openByteRead := (openEffect.machineRead (by simp : "c" ∉ ["s"])).trans byteRead
  have closeSource := punct_close_source openHeader openFields openByteRead
    (by change opened byte state.depth ≤ 9007199254740991; have := (depth_bounds byte state.depth).1; omega)
  have finalFields := punct_close_fields (byte := byte) openFields
  have finalHeader := punct_close_header (byte := byte) openHeader openFields
  have finalEffect := openEffect.trans (punct_close_effect (byte := byte) openFields)
  have source : Prefix fullLayouts fullProgram punctDepthSource s .normal (punctDepthFinal s byte state.depth) :=
    openSource.append closeSource
  have finalBad := (finalEffect.reads "bad_col" (by simp)).trans badRead
  have checked : Checked lexerS3 a punctDepth c .normal [] t :=
    alloc_checked_normal (read_path_alloc whole (fun _ member => member)) tTodo
  refine ⟨t,checked,frame,callers,effect,source,finalFields,finalHeader,?_,finalEffect,tLive,read_path_source whole src,afterInputs⟩
  rw [←frame]
  apply shared_fields finalFields finalBad afterInputs
  · exact effect.1.2.1.trans (shared.1.trans (congrArg State.mem finalEffect.heap.symm))
  · exact effect.1.2.2.1.trans (shared.2.1.trans (congrArg State.initialized finalEffect.heap.symm))

#print axioms punct_depth_joint
end S6.ScanLine
