import Validator.Showcase.LexerLeaf.Simple.Common

/-!
[inferred] Symbolic evaluation of the frozen `letter` body, with abstract cells.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact helper meaning.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic

set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

theorem letter (a : EntryInput) : letter_contract a := by
  intro before c
  apply pure_summary a LaserFragment.fn_939 before
    [("c@264", .bits .w8 c)] [.bool (letterByte c.toNat)]
  · rfl
  · by_cases h0 : (65 : Int) ≤ (c.toNat : Int) <;> (try omega) <;>
      by_cases h1 : (c.toNat : Int) ≤ (90 : Int) <;> (try omega) <;>
      by_cases h2 : (97 : Int) ≤ (c.toNat : Int) <;> (try omega) <;>
      by_cases h3 : (c.toNat : Int) ≤ (122 : Int) <;> (try omega) <;>
      simp [h0, h1, h2, h3, LaserFragment.fn_939, BitVec.toNat_eq, Symbolic.exec, Symbolic.eval,
        Symbolic.evalList, Symbolic.read, paramNames, evalBinary, Value.asBool,
        Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure, BinOp.ctorIdx,
        Signedness.ctorIdx, Width.ctorIdx, Width.bits, BEq.beq, Ty.accepts,
        letterByte, digitByte, wordByte, hexByte, integer, instBEqWidth.beq,
        instBEqBinOp.beq, instBEqSignedness.beq] <;> omega

#print axioms letter
end Validator.Showcase.FragmentV1.Lexer.Simple
