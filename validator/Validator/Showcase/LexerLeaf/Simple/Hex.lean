import Validator.Showcase.LexerLeaf.Simple.Common

/-!
[inferred] Symbolic evaluation of the frozen `hex` body, with abstract cells.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact helper meaning.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic

set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

theorem hex (a : EntryInput) : hex_contract a := by
  intro before c
  apply pure_summary a LaserFragment.fn_941 before
    [("c@429", .bits .w8 c)] [.bool (hexByte c.toNat)]
  · rfl
  · by_cases h0 : (48 : Int) ≤ (c.toNat : Int) <;> (try omega) <;>
      by_cases h1 : (c.toNat : Int) ≤ (57 : Int) <;> (try omega) <;>
      by_cases h2 : (65 : Int) ≤ (c.toNat : Int) <;> (try omega) <;>
      by_cases h3 : (c.toNat : Int) ≤ (70 : Int) <;> (try omega) <;>
      by_cases h4 : (97 : Int) ≤ (c.toNat : Int) <;> (try omega) <;>
      by_cases h5 : (c.toNat : Int) ≤ (102 : Int) <;> (try omega) <;>
      simp [h0, h1, h2, h3, h4, h5, LaserFragment.fn_941, BitVec.toNat_eq, Symbolic.exec, Symbolic.eval,
        Symbolic.evalList, Symbolic.read, paramNames, evalBinary, Value.asBool,
        Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure, BinOp.ctorIdx,
        Signedness.ctorIdx, Width.ctorIdx, Width.bits, BEq.beq, Ty.accepts,
        letterByte, digitByte, wordByte, hexByte, integer, instBEqWidth.beq,
        instBEqBinOp.beq, instBEqSignedness.beq] <;> omega

#print axioms hex
end Validator.Showcase.FragmentV1.Lexer.Simple
