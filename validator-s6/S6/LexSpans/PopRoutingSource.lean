import S6.LexSpans.PopBinding
import S6.LexSpans.PushSource
import S6.LexSpans.NormalDedentJoint

/-!
[inferred] Source short-circuit evaluation selects the same attribute-only
exception from the real popped/count/flag locals and initialized stack top.
-- @ref LLP 0002.003.001#8-the-s6-pilot — exact actual pop continuation test.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def popExceptionSource : Surface.Expr := .binary .andThen
  (.binary .andThen (.binary .eq (.var "popped") (.num .size 1)) (.binary .gt (.var "indent") topIndentSource)) (.var "only_attributes")
def popAfterSource : Surface.Stmt := .branch popExceptionSource pushStoresSource ordinaryDedentSource

theorem pop_after_source_shape : indentPopBodySource = popBindingsSource ++
    [.annotatedLoop indentPopConditionSource popSourceInvariants (.var "count") popSourceBody,popAfterSource] := rfl

theorem pop_exception_source (source : PopSource a c scope l state count depth code bad popped flag)
    (stack : IndentStack a c a.scratch count paid) (poppedBound : popped ≤ 5793) (indentBound : l.pos-state.base < 2^64) :
    ExprPath fullLayouts fullProgram popExceptionSource scope
      (.bool (decide (exception popped (l.pos-state.base) (levelIndent c a.scratch (count-1)) flag))) scope := by
  have oneTest := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var source.poppedRead) (ExprPath.num (k := .size) (n := 1) (by decide))
    (by change popped < 2^64; omega) (by decide)
  have largerTest := size_gt_source (ExprPath.var source.line.line.indentRead) (top_indent_source source.line.view stack)
    indentBound (BitVec.isLt _)
  have flagTest := ExprPath.var (layouts := fullLayouts) (p := fullProgram) source.flagRead
  have combined := ExprPath.andThen (ExprPath.andThen oneTest largerTest) flagTest
  have values : ((popped == 1 && decide (levelIndent c a.scratch (count-1) < l.pos-state.base)) && flag) =
      decide (exception popped (l.pos-state.base) (levelIndent c a.scratch (count-1)) flag) := by
    apply Bool.eq_iff_iff.mpr
    simp [exception,and_assoc]
  simpa only [popExceptionSource,values] using combined

end S6.LexSpans
