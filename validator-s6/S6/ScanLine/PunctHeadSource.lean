import S6.ScanLine.PunctLook
import S6.ScanLine.PunctCall

/-!
[inferred] The punctuation call, kind assignment and refusal-7 test share one
source prefix, with actual mutable-root checks and early return.
-- @ref LLP 0002.003.001#8-the-s6-pilot — punctuation call/refusal source prefix.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {s : Scope}

def punctHeadSource : List Surface.Stmt := punctuation.take 2
def punctCallExpr : Surface.Expr := .call "punct" [.var "c",punctLookExpr]
def punctKindScope (s : Scope) (code : Nat) : Scope := put s "kind" (Val.nat .u32 code)
def punctHeadFlow (code : Nat) : Surface.Flow := if code = 0 then .returned (Val.nat .u32 7) else .normal

theorem punct_head_source_shape : punctHeadSource = [
    .set (.local "kind") punctCallExpr,
    .branch (.binary .eq (.var "kind") (.num .u32 0)) [.earlyReturn (.num .u32 7)] []] := rfl

theorem punct_head_source (header : CursorScope a s cursor finish) (bound : code ≤ 41)
    (call : ExprPath fullLayouts fullProgram punctCallExpr s (Val.nat .u32 code) s) :
    Prefix fullLayouts fullProgram punctHeadSource s (punctHeadFlow code) (punctKindScope s code) := by
  rw [punct_head_source_shape]
  apply Prefix.setLocal header.caller.kind call
  have read : machineRead (punctKindScope s code).context (punctKindScope s code).loans "kind" = .ok (Val.nat .u32 code) :=
    read_put_scalar (Bool.or_eq_false_iff.mp header.caller.kind).2
  have test := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .u32) (n := 0) (by decide)) (by change code < 2^32; omega) (by decide)
  apply Prefix.branch test
  by_cases zero : code = 0
  · simp only [zero,beq_self_eq_true,ite_true,List.append_nil,punctHeadFlow]
    exact Prefix.earlyReturn (ExprPath.num (by decide))
  · simp only [show (code == 0) = false from by simp [zero],Bool.false_eq_true,ite_false,List.append_nil,punctHeadFlow,zero]
    exact Prefix.nil

theorem punct_kind_header (header : CursorScope a s cursor finish) : CursorScope a (punctKindScope s code) cursor finish :=
  header.put_aux (by decide) (by decide) (by decide)
theorem punct_kind_effect : LocalEffect ["kind"] s (punctKindScope s code) := LocalEffect.put (by simp)

#print axioms punct_head_source
end S6.ScanLine
