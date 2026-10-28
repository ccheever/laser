import S6.ScanLine.TemplateScope
import S6.ScanLine.Syntax

/-!
[observed] Template bindings, the is_none refusal, and unwrap/cursor/kind writes
are projections of the frozen source. [inferred] Generic construct rules compose
them around the assumed template call.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual template source arm.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {s : Scope} {tag : Bool} {payload : Nat}

def templateExpr : Surface.Expr := .call "template_end" [.var "b",.var "i",.var "end",.var "scratch_start",.var "toks"]
def templateScratch (s : Scope) (scratch : Nat) : Scope := bind s "scratch_start" false (Val.nat .size scratch)
def templateBound (s : Scope) (tag : Bool) (payload : Nat) : Scope :=
  bind s "template" false (.optionSize (if tag then some (BitVec.ofNat 64 payload) else none))
def templateTailSource : List Surface.Stmt := template.drop 2
def templateTailScope (s : Scope) (tag : Bool) (payload : Nat) : Scope :=
  if tag then put (put s "i" (Val.nat .size payload)) "kind" (Val.nat .u32 4) else s
def templateSourceFlow (tag : Bool) : Surface.Flow := if tag then .normal else .returned (Val.nat .u32 6)

theorem template_source_shape : template = [
    .binding false "scratch_start" none (.field "s" "ntok"),
    .binding false "template" none templateExpr] ++ templateTailSource := rfl

theorem template_tail_shape : templateTailSource = [
    .branch (.isNone (.var "template")) [.earlyReturn (.num .u32 6)] [],
    .set (.local "i") (.unwrap (.var "template")),.set (.local "kind") (.num .u32 4)] := rfl

theorem template_bound_read (available : s.loans.contains "template" = false) :
    machineRead (templateBound s tag payload).context (templateBound s tag payload).loans "template" =
      .ok (.optionSize (if tag then some (BitVec.ofNat 64 payload) else none)) := by
  have absent : "template" ∉ s.loans := by simpa using available
  simp [templateBound,bind,machineRead,absent,Surface.Context.read,Surface.Context.set,List.find?,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem template_tail_source (header : CursorScope a s cursor finish)
    (read : machineRead s.context s.loans "template" = .ok (.optionSize (if tag then some (BitVec.ofNat 64 payload) else none))) :
    Prefix fullLayouts fullProgram templateTailSource s (templateSourceFlow tag) (templateTailScope s tag payload) := by
  rw [template_tail_shape]
  cases tag
  · have test : ExprPath fullLayouts fullProgram (.isNone (.var "template")) s (.bool true) s :=
      ExprPath.unary (expr := .isNone (.var "template")) (op := .isNone) (ExprPath.var read) rfl (by intro stack; rfl)
    exact Prefix.branch test (Prefix.earlyReturn (ExprPath.num (by decide)))
  · have test : ExprPath fullLayouts fullProgram (.isNone (.var "template")) s (.bool false) s :=
      ExprPath.unary (expr := .isNone (.var "template")) (op := .isNone) (ExprPath.var read) rfl (by intro stack; rfl)
    have value : ExprPath fullLayouts fullProgram (.unwrap (.var "template")) s (Val.nat .size payload) s :=
      ExprPath.unary (expr := .unwrap (.var "template")) (op := .unwrap) (ExprPath.var read) rfl (by intro stack; rfl)
    exact Prefix.branch test (Prefix.setLocal header.writeCursor value
      (Prefix.setLocal header.caller.kind (ExprPath.num (by decide)) Prefix.nil))

theorem template_tail_header (header : CursorScope a s cursor finish) :
    CursorScope a (templateTailScope s tag payload) (if tag then payload else cursor) finish := by
  cases tag
  · exact header
  · exact (header.put_cursor payload).put_aux (by decide) (by decide) (by decide)

theorem template_tail_effect : LocalEffect ["i","kind"] s (templateTailScope s tag payload) := by
  cases tag
  · exact LocalEffect.refl
  · exact (LocalEffect.put (by simp)).trans (LocalEffect.put (by simp))

#print axioms template_tail_source
end S6.ScanLine
