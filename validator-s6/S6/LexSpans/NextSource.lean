import S6.LexSpans.PhysicalJoint
import S6.LexSpans.SourceHeader
import S6.SurfaceScalarPaths

/-!
[inferred] The next-line bound is evaluated by the actual source conditional
before its immutable binding, retaining the physical cursor and inherited loans.
-- @ref LLP 0002.003.001#8-the-s6-pilot — pair the source next-line binding with its checked IR setup.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def nextExpr : Surface.Expr := .conditional (.binary .lt (.var "physical_end") (.var "n"))
  (.binary .add (.var "physical_end") (.num .size 1)) (.var "n")
def nextScope (a : EntryInput) (s : Scope) (physical : Nat) : Scope :=
  bind s "next" false (Val.nat .size (RootPhysical.nextValue a physical))

theorem next_source (header : PhysicalSource a s physical) (bound : physical ≤ a.n) :
    ScanLine.Prefix fullLayouts fullProgram [.binding false "next" none nextExpr]
      s .normal (nextScope a s physical) := by
  have hn := header.view.maxInput
  have test := size_lt (layouts := fullLayouts) (p := fullProgram) (ExprPath.var header.read) (ExprPath.var header.params.n)
    (by change physical < 2^64; omega) (by change a.n < 2^64; omega)
  have value : ExprPath fullLayouts fullProgram nextExpr s (Val.nat .size (RootPhysical.nextValue a physical)) s := by
    apply ExprPath.conditional test
    by_cases inside : physical < a.n
    · simpa only [nextExpr,inside,decide_true,ite_true,RootPhysical.nextValue] using
        size_add (ExprPath.var header.read) (ExprPath.num (k := .size) (n := 1) (by decide))
          (by change physical+1 ≤ 9007199254740991; omega)
    · simpa only [nextExpr,inside,decide_false,Bool.false_eq_true,ite_false,RootPhysical.nextValue] using
        (ExprPath.var (layouts := fullLayouts) (p := fullProgram) header.params.n)
  exact ScanLine.Prefix.binding value ScanLine.Prefix.nil

end S6.LexSpans
