import S6.SurfaceEmitRun
import S6.SurfaceFlow
import Validator.Showcase.LexerLeaf.Simple.FrameExec

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact four-store source callee, reused at all frame call sites.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def frameContext (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32) : Surface.Context :=
  ⟨[("toks",.buffer (tokenBuffer a)),("at",Val.nat .size index),
    ("depth",.scalar .u32 (.bits .w32 depth))],[],heapView heap,[]⟩

theorem frame_store_step (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32)
    (field : String) (off : Nat) (rhs : Surface.Expr) (value : BitVec 32)
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0) (ix : index < 2^64)
    (lookup : tokenLayout.fields.find? (·.name == field) = some (tokenField field off))
    (rhsEval : Surface.eval layouts p 2 (frameContext a heap index depth) rhs =
      .ok (.scalar .u32 (.bits .w32 value)))
    (rest : ErasedExec layouts p ss
      (frameContext a (storedState heap (tokenBuffer a) (tokenField field off)
        (tokenAddress a index off) (.bits .w32 value) default) index depth) flow final) :
    ErasedExec layouts p (.set (.element "toks" (.var "at") field) rhs :: ss)
      (frameContext a heap index depth) flow final := by
  apply record_store_scalarization (fuel := 2) (i := index) (value := .bits .w32 value)
  · rfl
  · exact ix
  · exact token_address_surface a _ index field _ (by rfl) lookup hi nowrap align
  · exact rhsEval
  · rfl
  · exact rest

/-- One callee proof, with exact byte/init effects, for every index and depth. -/
theorem frame_source_completion (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32)
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0) :
    ErasedExec layouts p frame.body (frameContext a heap index depth) .normal
      (frameContext a (frameModel a heap index depth) index depth) := by
  have ix : index < 2^64 := by omega
  change ErasedExec layouts p [_ ,_ ,_ ,_] _ _ _
  apply frame_store_step (field := "start") (off := 0) (value := depth) (a := a) (hi := hi) (nowrap := nowrap) (align := align)
    (ix := ix) (lookup := by rfl) (rhsEval := by rfl)
  apply frame_store_step (field := "end") (off := 4) (value := 0) (a := a) (hi := hi) (nowrap := nowrap) (align := align)
    (ix := ix) (lookup := by rfl) (rhsEval := by rfl)
  apply frame_store_step (field := "line") (off := 8) (value := 0) (a := a) (hi := hi) (nowrap := nowrap) (align := align)
    (ix := ix) (lookup := by rfl) (rhsEval := by rfl)
  apply frame_store_step (field := "col_kind") (off := 12) (value := 0) (a := a) (hi := hi) (nowrap := nowrap) (align := align)
    (ix := ix) (lookup := by rfl) (rhsEval := by rfl)
  exact ErasedExec.nil

#print axioms frame_source_completion
end S6.Pilot
