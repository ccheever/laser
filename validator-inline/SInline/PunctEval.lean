import SInline.PureEmbed
import S4Shape.V2.ScanJoint.PunctRead
import Validator.Showcase.LexerLeaf.Simple.Common

/-!
[observed] The frozen pure-body evaluation is the same finite case split used
by S4Shape/V2/ScanJoint/PunctLeaf.lean. Its private theorem is not importable;
this additive module exposes that source evaluation for the generic inliner.
-- @ref LLP 0002.003#118-s4-the-route — reuse the literal punct body and its canonical code model.
-/
namespace SInline.Punct
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Simple Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 20000000
set_option linter.unusedSimpArgs false

private theorem code_zero (c next : Nat)
    (h : c ∉ [61,33,60,62,38,124,40,41,123,125,91,93,44,58,63,46,43,45,42,47,37]) : punctCode c next = 0 := by
  simp only [List.mem_cons, List.mem_nil_iff, or_false, not_or] at h
  unfold punctCode
  (repeat' split) <;> omega

theorem punct_exec (c next : BitVec 8) :
    ∃ env', Symbolic.exec LaserFragment.fn_951.locals
      (LaserFragment.fn_951.params.flatMap paramNames) Symbolic.noLengths
      [("c@5734", .bits .w8 c), ("next@5741", .bits .w8 next)] LaserFragment.fn_951.body =
      .ok (env', some [u32 (punctCode c.toNat next.toNat)]) := by
  by_cases hc : c.toNat ∈ [61,33,60,62,38,124,40,41,123,125,91,93,44,58,63,46,43,45,42,47,37]
  · simp only [List.mem_cons, List.mem_nil_iff, or_false] at hc
    rcases hc with hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc | hc <;>
      by_cases hn0 : next.toNat = 61 <;> (try omega) <;>
      by_cases hn1 : next.toNat = 38 <;> (try omega) <;>
      by_cases hn2 : next.toNat = 124 <;> (try omega) <;>
      by_cases hn3 : next.toNat = 62 <;> (try omega) <;>
      simp [hc, hn0, hn1, hn2, hn3, LaserFragment.fn_951, BitVec.toNat_eq, Symbolic.exec,
        Symbolic.eval, Symbolic.evalList, Symbolic.read, paramNames, evalBinary, Value.asBool,
        Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure, BinOp.ctorIdx,
        Signedness.ctorIdx, Width.ctorIdx, Width.bits, BEq.beq, Ty.accepts,
        punctCode, u32, integer, instBEqWidth.beq, instBEqBinOp.beq, instBEqSignedness.beq]
  · have hz := code_zero c.toNat next.toNat hc
    simp only [List.mem_cons, List.mem_nil_iff, or_false, not_or] at hc
    by_cases hn : next.toNat = 61 <;>
      simp_all [LaserFragment.fn_951, BitVec.toNat_eq, Symbolic.exec, Symbolic.eval,
        Symbolic.evalList, Symbolic.read, paramNames, evalBinary, Value.asBool,
        Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure, BinOp.ctorIdx,
        Signedness.ctorIdx, Width.ctorIdx, Width.bits, BEq.beq, Ty.accepts,
        u32, integer, instBEqWidth.beq, instBEqBinOp.beq, instBEqSignedness.beq]


#print axioms punct_exec
end SInline.Punct
