import Validator.Showcase.LexerLeaf.Simple.Common

/-!+[inferred] Symbolic evaluation of the frozen `space` body, with abstract cells.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact helper meaning.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic

set_option maxRecDepth 4096
set_option maxHeartbeats 1000000

theorem space (a : EntryInput) : space_contract a := by
  intro before c
  apply pure_summary a LaserFragment.fn_942 before
    [("c@536", .bits .w8 c)] [.bool (spaceByte c.toNat)]
  · rfl
  · by_cases h : c.toNat = 32 <;>
      simp [h,LaserFragment.fn_942, BitVec.toNat_eq, Symbolic.exec, Symbolic.eval, Symbolic.evalList, Symbolic.read, paramNames, evalBinary,
      Value.asBool, Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure,
      BinOp.ctorIdx, Signedness.ctorIdx, Width.ctorIdx, Width.bits, BEq.beq, Ty.accepts, spaceByte, integer, instBEqWidth, instBEqWidth.beq,
      instBEqBinOp, instBEqBinOp.beq, instBEqSignedness, instBEqSignedness.beq]

#print axioms space
end Validator.Showcase.FragmentV1.Lexer.Simple
