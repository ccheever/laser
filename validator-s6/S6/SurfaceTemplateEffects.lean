import S6.SurfaceTemplateRead

-- @ref LLP 0002.003.001#8-the-s6-pilot — one source call/store adapter carries the complete byte/init effect at every branch.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Hoare Hoare.Symbolic
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ctx : Surface.Context} {scratch slots j i : Nat} {model : Depths}

/-- Source stores preserve the private heap components. Only bytes/init are shared. -/
def sourceHeap (old model : State) : State := {old with mem := model.mem, initialized := model.initialized}

def rawFrameContext (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32) : Surface.Context :=
  ⟨[("toks",.buffer (tokenBuffer a)),("at",Val.nat .size index),
    ("depth",.scalar .u32 (.bits .w32 depth))],[],heap,[]⟩

theorem source_frame_store (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32)
    (field : String) (off : Nat) (rhs : Surface.Expr) (value : BitVec 32)
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0)
    (lookup : tokenLayout.fields.find? (·.name == field) = some (tokenField field off))
    (rhsEval : Surface.eval layouts p 2 (rawFrameContext a heap index depth) rhs = .ok (.scalar .u32 (.bits .w32 value)))
    (rest : ErasedExec layouts p ss
      (rawFrameContext a (sourceHeap heap (storedState heap (tokenBuffer a) (tokenField field off)
        (tokenAddress a index off) (.bits .w32 value) default)) index depth) flow final) :
    ErasedExec layouts p (.set (.element "toks" (.var "at") field) rhs :: ss)
      (rawFrameContext a heap index depth) flow final := by
  apply record_store_scalarization (fuel := 2) (i := index) (value := .bits .w32 value)
  · rfl
  · omega
  · exact token_address_surface a _ index field _ (by rfl) lookup hi nowrap align
  · exact rhsEval
  · rfl
  · exact rest

theorem source_frame_completion (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32)
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0) :
    ErasedExec layouts p frame.body (rawFrameContext a heap index depth) .normal
      (rawFrameContext a (sourceHeap heap (frameModel a heap index depth)) index depth) := by
  change ErasedExec layouts p [_ ,_ ,_ ,_] _ _ _
  apply source_frame_store (field := "start") (off := 0) (value := depth)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl) (rhsEval := by rfl)
  apply source_frame_store (field := "end") (off := 4) (value := 0)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl) (rhsEval := by rfl)
  apply source_frame_store (field := "line") (off := 8) (value := 0)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl) (rhsEval := by rfl)
  apply source_frame_store (field := "col_kind") (off := 12) (value := 0)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl) (rhsEval := by rfl)
  exact ErasedExec.nil

theorem frame_invoke_source (indexExpr depthExpr : Surface.Expr) (index : Nat) (depth : BitVec 32)
    (indexEval : Surface.eval layouts templateProgram (fuel+1) {ctx with reservations := [("toks",true)]} indexExpr = .ok (Val.nat .size index))
    (depthEval : Surface.eval layouts templateProgram (fuel+1) {ctx with reservations := [("toks",true)]} depthExpr = .ok (.scalar .u32 (.bits .w32 depth)))
    (buf : ctx.read "toks" = .ok (.buffer (tokenBuffer a))) (unreserved : ctx.reservations = [])
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0)
    (rest : ErasedExec layouts templateProgram ss
      {ctx with heap := sourceHeap ctx.heap (frameModel a ctx.heap index depth)} flow final) :
    ErasedExec layouts templateProgram (.invoke "frame" [.var "toks",indexExpr,depthExpr] :: ss) ctx flow final := by
  let bindings : List (String × Val) := [("toks",.buffer (tokenBuffer a)),("at",Val.nat .size index),("depth",.scalar .u32 (.bits .w32 depth))]
  have arguments : capture layouts templateProgram (fuel+1) ctx frame.params [.var "toks",indexExpr,depthExpr] = .ok bindings := by
    simp only [frame,capture,eval_var,buf,tokenBuffer,unreserved,List.any_nil,Bool.not_true,
      Bool.false_or,Bool.false_and,↓reduceIte,Bind.bind,Except.bind,Pure.pure,Except.pure]
    simp only [indexEval,depthEval,capture,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rfl
  apply ErasedExec.invoke (fn := frame) (bindings := bindings) (fuel := fuel+1)
      (middle := ⟨bindings,[],sourceHeap ctx.heap (frameModel a ctx.heap index depth),[]⟩) (by rfl) arguments
  · simpa only [callEntry,unreserved,bindings,rawFrameContext] using source_frame_completion (p := templateProgram) a ctx.heap index depth hi nowrap align
  · exact rest

end S6.Pilot
