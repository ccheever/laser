import Validator.Showcase.LexerLeaf.Simple.Common

/-!
[inferred] Exact punctuation codes and lookahead facts from the frozen body.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact helper meaning.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 20000000
set_option linter.unusedSimpArgs false

private theorem code_zero (c next : Nat)
    (h : c ∉ [61,33,60,62,38,124,40,41,123,125,91,93,44,58,63,46,43,45,42,47,37]) : punctCode c next = 0 := by
  simp only [List.mem_cons, List.mem_nil_iff, or_false, not_or] at h
  unfold punctCode
  (repeat' split) <;> omega

private theorem punct_exec (c next : BitVec 8) :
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

private theorem code_bounds (c next : Nat) : punctCode c next ≤ 41 ∧
    (0 < punctCode c next → punctCode c next ≤ 22 → next ≠ 0) := by
  unfold punctCode
  (repeat' split) <;> omega

theorem punct (a : EntryInput) : punct_contract a := by
  intro before c next
  apply function_consequence (pure_summary a LaserFragment.fn_951 before
    [("c@5734", .bits .w8 c), ("next@5741", .bits .w8 next)]
    [u32 (punctCode c.toNat next.toNat)] (by rfl) (punct_exec c next))
  · intro t h; exact h
  · intro exit_ vs t ht
    cases exit_ <;> simp only [Posts.at, returns] at ht ⊢
    rcases ht with ⟨rfl,he,ha⟩
    refine ⟨rfl, (code_bounds c.toNat next.toNat).1, ?_, he, ha⟩
    intro hpos hsmall hn
    have nz := (code_bounds c.toNat next.toNat).2 hpos hsmall
    apply nz
    simpa [hn]

#print axioms punct
end Validator.Showcase.FragmentV1.Lexer.Simple
