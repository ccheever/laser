import S4Shape.V2.ScanJoint.PunctRead
import Validator.Showcase.LexerLeaf.Simple.Common

/-!
[inferred] Exact punctuation codes and lookahead facts from the frozen body.
-- @ref LLP 0002.003#118-s4-the-route — replay the unchanged frozen punct body under shapeProgram using S3 scalar rules.
-/
namespace S4Shape.V2.ScanJoint.PunctLeaf
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Simple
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

theorem pure_summary (a : EntryInput) (fn : Function) (before : Config)
    (env : Symbolic.Env) (vs : List Value)
    (lookup : shapeProgram.function fn.name = .ok fn)
    (executed : ∃ env', Symbolic.exec fn.locals (fn.params.flatMap paramNames)
      Symbolic.noLengths env fn.body = .ok (env', some vs)) :
    FunctionSummary shapeProgram a fn.name
      (fun t => Entry fn before t ∧ Inputs t env)
      (returns fun out t => out = vs ∧ Effect fn before t (fun _ => False) ∧
        t.state.accesses = before.state.accesses) := by
  intro fn' hfn
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,inputs⟩
  obtain ⟨env',hexec⟩ := executed
  obtain ⟨t,hpath,hframe,heffect,ha⟩ := Symbolic.exec_sound shapeProgram a fn.body c
    ready.2.2.1 ready.2.2.2.1 (Simple.agrees_of_inputs inputs)
    (Symbolic.noLengths_sound c.frame c.state) hexec
  exact ⟨.returned,vs,t,hpath,rfl,
    effect_of_local ready hframe (segment_callers hpath.segment) heffect, heffect.2.2.2.1⟩


def contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (c next : BitVec 8),
    FunctionSummary shapeProgram a "punct"
      (fun t => Entry LaserFragment.fn_951 before t ∧
        Inputs t [("c@5734", .bits .w8 c), ("next@5741", .bits .w8 next)])
      (returns fun vs t => vs = [u32 (punctCode c.toNat next.toNat)] ∧
        punctCode c.toNat next.toNat ≤ 41 ∧
        (0 < punctCode c.toNat next.toNat → punctCode c.toNat next.toNat ≤ 22 → next ≠ 0) ∧
        Effect LaserFragment.fn_951 before t (fun _ => False) ∧
        t.state.accesses = before.state.accesses)


theorem punct (a : EntryInput) : contract a := by
  intro before c next
  apply function_consequence (pure_summary a LaserFragment.fn_951 before
    [("c@5734", .bits .w8 c), ("next@5741", .bits .w8 next)]
    [u32 (punctCode c.toNat next.toNat)] (by unfold Program.function; rw [functions_exact]; rfl) (punct_exec c next))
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
end S4Shape.V2.ScanJoint.PunctLeaf
