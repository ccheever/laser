import S6.LexSpans.State
import S6.ScanLine.EmitScope

/-!
[inferred] Root emits evaluate their four scalar expressions in order after
reserving toks. The last argument snapshots the actual State record.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual root emit_fields argument entry.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def emitArgs (kind first last col : Surface.Expr) : List Surface.Expr :=
  [.var "toks",kind,first,last,col,.var "s"]

theorem emit_arguments (params : Parameters a s)
    (kindPath : ExprPath fullLayouts fullProgram kindExpr (emitBorrow s) (Val.nat .u32 kind) (emitBorrow s))
    (firstPath : ExprPath fullLayouts fullProgram firstExpr (emitBorrow s) (Val.nat .size first) (emitBorrow s))
    (lastPath : ExprPath fullLayouts fullProgram lastExpr (emitBorrow s) (Val.nat .size last) (emitBorrow s))
    (colPath : ExprPath fullLayouts fullProgram colExpr (emitBorrow s) (Val.nat .size col) (emitBorrow s))
    (stateRead : machineRead s.context s.loans "s" = .ok (.record actual))
    (writable : s.readonly.contains "s" = false) :
    ArgumentsPath fullLayouts fullProgram emit emit.params (emitArgs kindExpr firstExpr lastExpr colExpr)
      [] [] s.context.reservations s.loans s (emitScope s a actual kind first last col) s.context [("s","s")] := by
  have noLoan : "s" ∉ s.loans := by simpa using read_loans_free stateRead
  have noReadonly : "s" ∉ s.readonly := by simpa using writable
  have reserved : machineRead (emitBorrow s).context (emitBorrow s).loans "s" = .ok (.record actual) := by
    simp only [emitBorrow,machineRead,read_loans_free stateRead,Bool.false_eq_true,↓reduceIte]
    exact read_reserve_record (context_read_of_machine_read stateRead)
  apply ArgumentsPath.cons (pv := .buffer (Simple.tokenBuffer a)) (root := none)
    (borrowed := ("toks",true)::s.context.reservations) (borrowedLocals := s.loans) (ExprPath.var params.tokens) rfl (by
    simp [prepareArgument,Simple.tokenBuffer,params.free,Surface.Expr.root?,Bind.bind,Except.bind,Pure.pure,Except.pure])
  apply ArgumentsPath.cons kindPath rfl rfl
  apply ArgumentsPath.cons firstPath rfl rfl
  apply ArgumentsPath.cons lastPath rfl rfl
  apply ArgumentsPath.cons colPath rfl rfl
  apply ArgumentsPath.cons (pv := .record actual) (root := some "s")
    (borrowed := ("toks",true)::s.context.reservations) (borrowedLocals := "s"::s.loans) (ExprPath.var reserved) rfl (by
    simp [prepareArgument,Surface.Expr.root?,emitBorrow,noLoan,noReadonly,Bind.bind,Except.bind,Pure.pure,Except.pure])
  exact ArgumentsPath.nil

end S6.LexSpans
