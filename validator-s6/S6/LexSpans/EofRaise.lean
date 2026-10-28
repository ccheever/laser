import S6.LexSpans.EofEmitJoint
import S6.LexSpans.LineInit

/-!
[inferred] The EOF line increment is a real checked u32 State write; its
fresh front position is retained by the following actual emit calls.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source EOF line-number increment.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem eof_raise_source (view : RootView a c scope state count) (line : state.line≤a.n) :
    ScanLine.Prefix fullLayouts fullProgram [.addAssign (.field "s" "line") (.num .u32 1)] scope .normal (raisedScope scope state) := by
  have maxInput : a.n≤16777214 := view.ir.1.1.1.1
  have plain := (state_fields view.fields) "line" (Val.nat .u32 state.line) (by simp [stateFields])
  apply ScanLine.Prefix.addField (value := Val.nat .u32 (state.line+1)) view.writableState
    (state_read (field := "line") view.fields (by rfl)) plain (ExprPath.num (k := .u32) (n := 1) (by decide))
  · exact (checked_nat .u32 state.line 1 (by change state.line<2^32; omega) (by decide)).trans
      (by simp [show state.line+1≤IntTy.u32.max by change state.line+1≤4294967295; omega])
  · exact ScanLine.Prefix.nil

end S6.LexSpans
