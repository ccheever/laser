import S6.ScanLine.ArmLocals
import S6.ScanLine.PunctHeadJoint
import S6.ScanLine.PunctLastJoint
import S6.ScanLine.Execution

/-!
[inferred] The complete selected punctuation arm composes one common ingress,
refusal 7, and the cursor/depth tail. All State fields and bad_col are observed.
-- @ref LLP 0002.003.001#8-the-s6-pilot — full selected punctuation correspondence.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem punct_arm_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (state : LexState)
    (bad cursor finish : Nat) (byte : BitVec 8) (live : LiveFrame scanLineFn c) (src : Source a c)
    (inputs : Inputs c [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("end@1289",u64 finish)])
    (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state)
    (badRead : s.context.read "bad_col" = .ok (Val.nat .u32 bad))
    (byteRead : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (stateInput : Inputs c (state.values "s@1319" ++ [("bad_col@1360",u32 bad)]))
    (inside : cursor < finish) (bound : finish ≤ a.n) (room : state.depth+1 ≤ 16777214) :
    ∃ (refuse : Bool) (next : Nat) (t : Config) (final : Scope) (afterState : LexState),
      Checked lexerS3 a punctSyntax c (if refuse then .returned else .normal) (if refuse then [u32 7] else []) t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      Prefix fullLayouts fullProgram punctuation s (if refuse then .returned (Val.nat .u32 7) else .normal) final ∧
      FieldsAgree final.context afterState ∧ CursorScope a final next finish ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧ LiveFrame scanLineFn t ∧ Source a t ∧
      Inputs t (afterState.values "s@1319" ++ [("bad_col@1360",u32 bad)]) ∧
      (refuse = false → cursor < next ∧ next ≤ finish ∧
        ∃ kind, kind ≤ 41 ∧ t.frame.read t.state "kind@1773" = .ok (u32 kind) ∧
          machineRead final.context final.loans "kind" = .ok (Val.nat .u32 kind)) ∧
      ArmLocals s final ∧ t.frame.read t.state "begin@1610" = c.frame.read c.state "begin@1610" ∧
      (refuse = false → ∃ depth, afterState = {state with depth} ∧ depth ≤ state.depth+1) ∧
      final.context.heap = s.context.heap ∧
      (refuse = false → t.frame.read t.state "i@1393" = .ok (u64 next)) ∧
      t.frame.read t.state "end@1289" = c.frame.read c.state "end@1289" := by
  let right := punctNext a c.state.mem cursor finish
  let code := punctCode byte.toNat right.toNat
  obtain ⟨h,headPath,hTodo,sourceHead,hShared,hLive,hSrc,kindRead,codeBound,twoByte⟩ :=
    punct_head_joint callees a c s cursor finish byte live src inputs header byteRead shared (by omega) bound
  change h.todo = .stmt (if code = 0 then punctRefuse else punctOk)::.stmt punctLast::c.todo at hTodo
  change Prefix fullLayouts fullProgram punctHeadSource s (punctHeadFlow code) (punctKindScope s code) at sourceHead
  have data := headPath
  obtain ⟨_,_,_,_,hFrame,hCallers,hEffect⟩ := data
  have hState := alloc_effect_protect hEffect (fun name member => hEffect.params name (vendor_keep_scan name member))
  have hInput : Inputs h (state.values "s@1319" ++ [("bad_col@1360",u32 bad)]) := by
    intro nv member
    rw [hFrame]
    exact (hEffect.params nv.1 (vendor_keep_scan _ (state_bundle_kept nv member))).trans (stateInput nv member)
  have kindSource : machineRead (punctKindScope s code).context (punctKindScope s code).loans "kind" = .ok (Val.nat .u32 code) :=
    read_put_scalar (Bool.or_eq_false_iff.mp header.caller.kind).2
  have kindFields := fields_local fields (punct_kind_effect (code := code)) (by simp)
  have kindHeader := punct_kind_header (code := code) header
  by_cases zero : code = 0
  · have pending : h.todo = .stmt (.ret [.lit (u32 7)])::.stmt punctLast::c.todo := by
      simpa only [zero,ite_true,punctRefuse_shape,show u32 7 = .bits .w32 7 from rfl] using hTodo
    have checked : Checked lexerS3 a punctSyntax c .returned [u32 7] h := alloc_checked_return headPath pending rfl
    have source : Prefix fullLayouts fullProgram punctuation s (.returned (Val.nat .u32 7)) (punctKindScope s code) := by
      have joined := Prefix.append_exit (suffix := punctuation.drop 2)
        (show Prefix fullLayouts fullProgram punctHeadSource s (.returned (Val.nat .u32 7)) (punctKindScope s code) from by
          simpa only [punctHeadFlow,zero,ite_true] using sourceHead) (by intro bad; cases bad)
      simpa only [punctHeadSource,List.take_append_drop] using joined
    exact ⟨true,cursor,h,punctKindScope s code,state,checked,hFrame,hCallers,source,kindFields,kindHeader,hShared,hLive,hSrc,hInput,
      (by intro bad; cases bad),
      ArmLocals.of_effect (punct_kind_effect (code := code)) (by simp) (by simp) (by simp),
      (by rw [hFrame]; exact hEffect.params "begin@1610" (by simp [vendorKeep,extra])),(by intro bad; cases bad),rfl,(by intro bad; cases bad),
      (by rw [hFrame]; exact hEffect.params "end@1289" (by simp [vendorKeep,Scan.scanKeep,Scan.scanReadonly]))⟩
  · let lastStart := {h with todo := .stmt punctLast::c.todo}
    have skip : step lexerS3 h = .next lastStart := by
      rw [←Split.restore_todo hTodo]
      simp only [zero,ite_false,punctOk_shape]
      rfl
    have skipPath := AllocReadPath.todoStep lexerS3 a vendorKeep h skip
    let lastBase := {h with todo := c.todo}
    have progress := Scan.punctuation_cursor_progress a c.state.mem cursor finish byte right inside bound src.1.1.1 rfl zero twoByte
    have lastInput : Inputs lastBase [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("kind@1773",u32 code)] := by
      intro nv member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl
      · rw [hFrame]
        exact (hEffect.params "c@1484" (by simp [vendorKeep,extra])).trans (inputs ("c@1484",.bits .w8 byte) (by simp))
      · rw [hFrame]
        exact (hEffect.params "i@1393" (by simp [vendorKeep,Scan.scanKeep])).trans (inputs ("i@1393",u64 cursor) (by simp))
      · exact kindRead
    have lastShared : SharedStateAgree scanLineFn lastBase.frame lastBase.state (punctKindScope s code).context := by rw [hFrame]; exact hShared
    have lastBad := (punct_kind_effect (s := s) (code := code)).reads "bad_col" (by simp)
    have lastByte := (punct_kind_effect (s := s) (code := code)).machineRead (by simp : "c" ∉ ["kind"])
    obtain ⟨t,tail,tFrame,tCallers,sourceTail,tFields,tHeader,tShared,tEffect,tLive,tSrc,tInput,tReads,tBegin,tEnd⟩ :=
      punct_last_joint a lastBase (punctKindScope s code) state bad cursor finish code byte
        (Split.live_todo hLive _) hSrc kindHeader kindFields (lastBad.trans badRead) (lastByte.trans byteRead)
        kindSource lastShared hInput lastInput bound progress.2.1 codeBound room
    have tailPath : SafePath a lastStart t := SafePath.of_checked tail
    have whole := (SafePath.of_alloc headPath).trans ((SafePath.of_alloc skipPath).trans tailPath)
    have tTodo : t.todo = c.todo := by cases tail.segment <;> assumption
    have callers : t.callers = c.callers := tCallers.trans hCallers
    have source : Prefix fullLayouts fullProgram punctuation s .normal
        (punctDepthFinal (punctAdvanceFinal (punctKindScope s code) cursor code) byte state.depth) := by
      have joined := (show Prefix fullLayouts fullProgram punctHeadSource s .normal (punctKindScope s code) from by
        simpa only [punctHeadFlow,zero,ite_false] using sourceHead).append sourceTail
      simpa only [punctHeadSource,List.take_append_drop] using joined
    have sourceKind : machineRead (punctDepthFinal (punctAdvanceFinal (punctKindScope s code) cursor code) byte state.depth).context
        (punctDepthFinal (punctAdvanceFinal (punctKindScope s code) cursor code) byte state.depth).loans "kind" = .ok (Val.nat .u32 code) :=
      (tEffect.machineRead (by simp)).trans kindSource
    refine ⟨false,cursor+punctStep code,t,_,{state with depth := closed byte (opened byte state.depth)},
      SafePath.normal whole tTodo callers,tFrame.trans hFrame,callers,source,tFields,tHeader,?_,tLive,tSrc,tInput,?_,?_,?_,?_,?_,?_,?_⟩
    · simpa only [lastBase,hFrame] using tShared
    · intro _
      exact ⟨progress.1,progress.2.1,code,codeBound,tReads ("kind@1773",u32 code) (by simp),sourceKind⟩

    · exact (ArmLocals.of_effect (punct_kind_effect (code := code)) (by simp) (by simp) (by simp)).trans
        (ArmLocals.of_effect tEffect (by simp) (by simp) (by simp))
    · exact tBegin.trans (by rw [hFrame]; exact hEffect.params "begin@1610" (by simp [vendorKeep,extra]))
    · intro _
      refine ⟨closed byte (opened byte state.depth),rfl,?_⟩
      unfold closed opened
      split <;> split <;> omega

    · exact tEffect.heap.trans (punct_kind_effect (s := s) (code := code)).heap
    · intro _
      exact tReads ("i@1393",u64 (cursor+punctStep code)) (by simp)

    · exact tEnd.trans (by rw [hFrame]; exact hEffect.params "end@1289" (by simp [vendorKeep,Scan.scanKeep,Scan.scanReadonly]))

#print axioms punct_arm_joint
end S6.ScanLine
