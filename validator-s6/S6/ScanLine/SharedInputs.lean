import S6.ScanLine.StateInputs

/-!
[inferred] Complete shared observations recover all scalarized IR inputs from
named source State fields, independently of record order.
-- @ref LLP 0002.003.001#8-the-s6-pilot — reconstruct candidate inputs from the full joint.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem shared_state_inputs (shared : SharedStateAgree scanLineFn t.frame t.state ctx)
    (fields : FieldsAgree ctx state) (badRead : ctx.read "bad_col" = .ok (Val.nat .u32 bad)) :
    Inputs t (state.values "s@1319" ++ [("bad_col@1360",u32 bad)]) := by
  have stateRead (name : String) (value : Value) (member : name ∈ LexState.names "s@1319")
      (source : scalarizedValue ctx name = .ok value) : t.frame.read t.state name = .ok value := by
    obtain ⟨v,read,ir⟩ := shared.2.2 (.inout (LexState.names "s@1319"))
      (by simp [scanLineFn,LaserFragment.fn_934,LexState.names]) _ rfl name member
    have eq := Except.ok.inj (read.symm.trans source)
    simpa only [eq] using ir
  intro pair member
  simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | rfl
  · apply stateRead "s@1319.ntok" (u64 state.ntok) (by simp [LexState.names])
    have source := scalarized_state fields "ntok" (Val.nat .size state.ntok) (by simp [stateFields])
      "s@1319.ntok" (by cbv) (by cbv) (by cbv)
    simpa only [scalarValue,Val.nat,u64,IntTy.width,Width.bits] using source
  · apply stateRead "s@1319.nref" (u64 state.nref) (by simp [LexState.names])
    have source := scalarized_state fields "nref" (Val.nat .size state.nref) (by simp [stateFields])
      "s@1319.nref" (by cbv) (by cbv) (by cbv)
    simpa only [scalarValue,Val.nat,u64,IntTy.width,Width.bits] using source
  · apply stateRead "s@1319.depth" (u64 state.depth) (by simp [LexState.names])
    have source := scalarized_state fields "depth" (Val.nat .size state.depth) (by simp [stateFields])
      "s@1319.depth" (by cbv) (by cbv) (by cbv)
    simpa only [scalarValue,Val.nat,u64,IntTy.width,Width.bits] using source
  · apply stateRead "s@1319.line" (u32 state.line) (by simp [LexState.names])
    have source := scalarized_state fields "line" (Val.nat .u32 state.line) (by simp [stateFields])
      "s@1319.line" (by cbv) (by cbv) (by cbv)
    simpa only [scalarValue,Val.nat,u32,IntTy.width,Width.bits] using source
  · apply stateRead "s@1319.base" (u64 state.base) (by simp [LexState.names])
    have source := scalarized_state fields "base" (Val.nat .size state.base) (by simp [stateFields])
      "s@1319.base" (by cbv) (by cbv) (by cbv)
    simpa only [scalarValue,Val.nat,u64,IntTy.width,Width.bits] using source
  · apply stateRead "s@1319.seen" (u64 state.seen) (by simp [LexState.names])
    have source := scalarized_state fields "seen" (Val.nat .size state.seen) (by simp [stateFields])
      "s@1319.seen" (by cbv) (by cbv) (by cbv)
    simpa only [scalarValue,Val.nat,u64,IntTy.width,Width.bits] using source
  · apply stateRead "s@1319.first" (u32 state.first) (by simp [LexState.names])
    have source := scalarized_state fields "first" (Val.nat .u32 state.first) (by simp [stateFields])
      "s@1319.first" (by cbv) (by cbv) (by cbv)
    simpa only [scalarValue,Val.nat,u32,IntTy.width,Width.bits] using source
  · apply stateRead "s@1319.second" (u32 state.second) (by simp [LexState.names])
    have source := scalarized_state fields "second" (Val.nat .u32 state.second) (by simp [stateFields])
      "s@1319.second" (by cbv) (by cbv) (by cbv)
    simpa only [scalarValue,Val.nat,u32,IntTy.width,Width.bits] using source
  · obtain ⟨value,source,ir⟩ := shared.2.2 (.inout ["bad_col@1360"])
      (by simp [scanLineFn,LaserFragment.fn_934,LexState.names]) _ rfl "bad_col@1360" (by simp)
    have expected : scalarizedValue ctx "bad_col@1360" = .ok (u32 bad) := by
      simp only [scalarizedValue,
        show (("bad_col@1360".splitOn "@").head?).getD "bad_col@1360" = "bad_col" from by cbv,
        show "bad_col@1360".splitOn "." = ["bad_col@1360"] from by cbv,
        badRead,List.length_singleton,show ¬(1 > 1) from by decide,↓reduceIte,
        Bind.bind,Except.bind,Pure.pure,Except.pure,scalarValue,Val.nat,u32]
      rfl
    have eq := Except.ok.inj (source.symm.trans expected)
    simpa only [eq] using ir

#print axioms shared_state_inputs
end S6.ScanLine
