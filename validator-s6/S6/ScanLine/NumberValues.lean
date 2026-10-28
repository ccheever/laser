import S6.ScanLine.Arithmetic
import S6.ScanLine.NumberSyntax
import Validator.Showcase.LexerCore.ScanDecimal.Model

/-!
[inferred] Decimal tests are pure source paths with the same S3 model values.
Padding keeps their speculative proof-side lookaheads inside the source view;
the source machine still performs its ordinary short-circuit evaluation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic arithmetic and boolean composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {s : Scope} {pos finish : Nat}

theorem fraction_test (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram fractionTest s
      (.bool (ScanDecimal.fractionOK a s.context.heap.mem pos finish)) s := by
  have hn := header.view.maxInput
  have plus := size_add (layouts := fullLayouts) (p := fullProgram) (ExprPath.var header.cursor) (ExprPath.num (n := 1) (by decide))
    (by change pos+1 ≤ 9007199254740991; omega)
  have inside := size_lt (layouts := fullLayouts) (p := fullProgram) plus (ExprPath.var header.limit) (by omega) (by omega)
  have dot := byte_index_eq header.view (ExprPath.var header.cursor) (by omega) (k := 46) (by decide) (by decide)
  have digit := digit_index header.view plus (by omega)
  exact ExprPath.andThen (ExprPath.andThen inside dot) digit

theorem exponent_test (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram exponentTest s
      (.bool (ScanDecimal.markerOK a s.context.heap.mem pos finish)) s := by
  have hn := header.view.maxInput
  have inside := size_lt (layouts := fullLayouts) (p := fullProgram) (ExprPath.var header.cursor) (ExprPath.var header.limit) (by omega) (by omega)
  have lower := byte_index_eq header.view (ExprPath.var header.cursor) (by omega) (k := 101) (by decide) (by decide)
  have upper := byte_index_eq header.view (ExprPath.var header.cursor) (by omega) (k := 69) (by decide) (by decide)
  exact ExprPath.andThen inside (ExprPath.group (ExprPath.orElse lower upper))

theorem sign_test (header : CursorScope a s pos finish)
    (read : machineRead s.context s.loans "j" = .ok (Val.nat .size j))
    (jbound : j ≤ finish+1) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram signTest s
      (.bool (ScanDecimal.signOK a s.context.heap.mem j finish)) s := by
  have hn := header.view.maxInput
  have inside := size_lt (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read) (ExprPath.var header.limit) (by omega) (by omega)
  have plus := byte_index_eq header.view (ExprPath.var read) (by omega) (k := 43) (by decide) (by decide)
  have minus := byte_index_eq header.view (ExprPath.var read) (by omega) (k := 45) (by decide) (by decide)
  exact ExprPath.andThen inside (ExprPath.group (ExprPath.orElse plus minus))

theorem exponent_digits_test (header : CursorScope a s pos finish)
    (read : machineRead s.context s.loans "j" = .ok (Val.nat .size j))
    (jbound : j ≤ finish+1) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram exponentDigitsTest s
      (.bool (decide (j < finish) && digitByte (byteAt a s.context.heap.mem j))) s := by
  have hn := header.view.maxInput
  have inside := size_lt (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read) (ExprPath.var header.limit) (by omega) (by omega)
  have digit := digit_index header.view (ExprPath.var read) (by omega)
  exact ExprPath.andThen inside digit

#print axioms fraction_test
#print axioms exponent_test
end S6.ScanLine
