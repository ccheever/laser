import SDscan.Split.Quote.ScratchPaths

/-! [inferred] The exhausted join needs frame, status and live caller
inputs, while cursor, byte temporaries and flags may differ.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — state precisely the continuation's needed inputs.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

structure ExhaustInput (run : Run 2) (s t : Arm64.State) : Prop where
  memory : CommonMemory run.a s.mem t.mem
  stack : s.sp = t.sp
  gp : ∀ r : Fin 31, r.val ∉ [0,1,4,8,11,22] → s.x r = t.x r
  vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r
  frame : s.x 6 = run.a.frames
  openQuote : s.x 21 = 0#64

theorem ScanRelation.exhaustInput (run : Run 2) (s t : Arm64.State) (related : ScanRelation run s t) :
    ExhaustInput run s t :=
  ⟨related.memory,related.stack,fun r h => related.gp r (by simp_all),related.vectors,related.frame,related.openQuote⟩

theorem ExhaustInput.afterScratch (run : Run 2) (s t : Arm64.State) (related : ExhaustInput run s t)
    (left right : List Arm64.Instr) (source : left.all scratchCheck = true) (target : right.all scratchCheck = true) :
    ExhaustInput run (execList left s) (execList right t) := by
  have sf := scratch_execute left source s
  have tf := scratch_execute right target t
  refine ⟨?_,sf.stack.symm.trans (related.stack.trans tf.stack),?_,?_,?_,?_⟩
  · rw [←sf.memory,←tf.memory]
    exact related.memory
  · intro r absent
    exact (sf.gp r absent).symm.trans ((related.gp r absent).trans (tf.gp r absent))
  · intro r high
    exact (sf.vectors r high).symm.trans ((related.vectors r high).trans (tf.vectors r high))
  · exact (sf.gp 6 (by decide)).symm.trans related.frame
  · exact (sf.gp 21 (by decide)).symm.trans related.openQuote

#print axioms ExhaustInput.afterScratch
end SDscan.Split.Quote
