import S6.SurfaceFrameExact
import S6.SurfaceTemplateEffects
import S6.SurfaceReplay

-- @ref LLP 0002.003.001#8-the-s6-pilot — frame calls preserve the whole caller heap, permissions and reservations.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def rawFrameScope (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32)
    (readonly : List String) : Scope := ⟨rawFrameContext a heap index depth,[],readonly⟩

theorem raw_frame_store_path (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32)
    (field : String) (off : Nat) (rhs : Surface.Expr) (value : BitVec 32) (readonly : List String)
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0)
    (lookup : tokenLayout.fields.find? (·.name == field) = some (tokenField field off))
    (rhsPath : ExprPath layouts p rhs (rawFrameScope a heap index depth readonly)
      (.scalar .u32 (.bits .w32 value)) (rawFrameScope a heap index depth readonly))
    (rest : BodyPath layouts p ss (rawFrameScope a (sourceHeap heap
      (storedState heap (tokenBuffer a) (tokenField field off) (tokenAddress a index off)
        (.bits .w32 value) default)) index depth readonly) flow final) :
    BodyPath layouts p (.set (.element "toks" (.var "at") field) rhs :: ss)
      (rawFrameScope a heap index depth readonly) flow final := by
  apply BodyPath.setElement (iv := Val.nat .size index) (n := index)
    (buf := tokenBuffer a) (fld := tokenField field off) (addr := tokenAddress a index off)
    (v := .scalar .u32 (.bits .w32 value))
  · exact ExprPath.var (by rfl)
  · exact nat_value .size index (by change index < 2^64; omega)
  · exact token_address_surface a _ index field _ (by rfl) lookup hi nowrap align
  · exact rhsPath
  · rfl
  · exact rest

theorem raw_frame_source_path (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32)
    (readonly : List String) (hi : index < a.tokenCapacity)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0) :
    BodyPath layouts p frame.body (rawFrameScope a heap index depth readonly) .normal
      (rawFrameScope a (sourceHeap heap (frameModel a heap index depth)) index depth readonly) := by
  change BodyPath layouts p [_,_,_,_] _ _ _
  apply raw_frame_store_path (field := "start") (off := 0) (value := depth)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl)
    (rhsPath := ExprPath.var (by rfl))
  apply raw_frame_store_path (field := "end") (off := 4) (value := 0)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl)
    (rhsPath := ExprPath.num (by decide))
  apply raw_frame_store_path (field := "line") (off := 8) (value := 0)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl)
    (rhsPath := ExprPath.num (by decide))
  apply raw_frame_store_path (field := "col_kind") (off := 12) (value := 0)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl)
    (rhsPath := ExprPath.num (by decide))
  exact BodyPath.nil

theorem frame_call_path (indexExpr depthExpr : Surface.Expr) (index : Nat) (depth : BitVec 32)
    (indexValue : PureValue layouts templateProgram {ctx with reservations := [("toks",true)]} indexExpr (Val.nat .size index))
    (depthValue : PureValue layouts templateProgram {ctx with reservations := [("toks",true)]} depthExpr (.scalar .u32 (.bits .w32 depth)))
    (buf : ctx.read "toks" = .ok (.buffer (tokenBuffer a))) (unreserved : ctx.reservations = [])
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0) (readonly : List String) :
    ExprPath layouts templateProgram (.call "frame" [.var "toks",indexExpr,depthExpr]) ⟨ctx,[],readonly⟩ .unit
      ⟨{ctx with heap := sourceHeap ctx.heap (frameModel a ctx.heap index depth)},[],readonly⟩ := by
  let bindings : List (String × Val) := [("toks",.buffer (tokenBuffer a)),("at",Val.nat .size index),("depth",.scalar .u32 (.bits .w32 depth))]
  let middle := rawFrameScope a (sourceHeap ctx.heap (frameModel a ctx.heap index depth)) index depth ["at","depth"]
  have arguments : ArgumentsPath layouts templateProgram frame frame.params [.var "toks",indexExpr,depthExpr]
      [] [] ctx.reservations [] ⟨ctx,[],readonly⟩ (calleeScope frame ctx bindings) ctx [] := by
    apply ArgumentsPath.cons (pv := .buffer (tokenBuffer a)) (root := none)
      (borrowed := [("toks",true)]) (borrowedLocals := []) (PureValue.var buf readonly) rfl
      (by simp [prepareArgument,unreserved,tokenBuffer,Expr.root?,Pure.pure,Except.pure])
    have iv := indexValue readonly
    have dv := depthValue readonly
    simp only [← unreserved] at iv dv
    apply ArgumentsPath.cons (by simpa only [unreserved] using iv) rfl (by rfl)
    apply ArgumentsPath.cons (by simpa only [unreserved] using dv) rfl (by rfl)
    exact ArgumentsPath.nil
  have body : BodyPath layouts templateProgram frame.body (calleeScope frame ctx bindings) .normal middle := by
    simpa [calleeScope,callEntry,unreserved,bindings,readonlyParams,frame,middle,rawFrameScope,rawFrameContext] using
      raw_frame_source_path (p := templateProgram) a ctx.heap index depth ["at","depth"] hi nowrap align
  have copy : copyOut ctx middle.context [] = .ok {ctx with heap := sourceHeap ctx.heap (frameModel a ctx.heap index depth)} := by rfl
  simpa only [frame] using ExprPath.callNormal (fn := frame) (by rfl) arguments body copy

theorem frame_invoke_path (indexExpr depthExpr : Surface.Expr) (index : Nat) (depth : BitVec 32)
    (indexValue : PureValue layouts templateProgram {ctx with reservations := [("toks",true)]} indexExpr (Val.nat .size index))
    (depthValue : PureValue layouts templateProgram {ctx with reservations := [("toks",true)]} depthExpr (.scalar .u32 (.bits .w32 depth)))
    (buf : ctx.read "toks" = .ok (.buffer (tokenBuffer a))) (unreserved : ctx.reservations = [])
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0)
    (rest : TemplateReplay layouts templateProgram ss
      {ctx with heap := sourceHeap ctx.heap (frameModel a ctx.heap index depth)} flow final) :
    TemplateReplay layouts templateProgram (.invoke "frame" [.var "toks",indexExpr,depthExpr] :: ss) ctx flow final :=
  TemplateReplay.invoke (fun readonly _ => frame_call_path indexExpr depthExpr index depth
    indexValue depthValue buf unreserved hi nowrap align readonly) rest

end S6.Pilot
