import Validator.Lower.FragmentV1.Simulation.Statements.Context
import Validator.Lower.FragmentV1.Simulation.Statements.ExpressionTrace
import Validator.Lower.FragmentV1.Simulation.Statements.Occurrences
import Validator.Lower.FragmentV1.Simulation.Statements.FunctionBuild

/-!
[inferred] Full syntactic expression extraction: only Static, a declared
function lookup and the source occurrence are assumed. Fresh-label runs,
internal branch targets, pool targets and exact image slices are derived.
-- @ref LLP 0002.003#34-producers — connect statement occurrences to the shared expression interface.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

attribute [local irreducible] expression statement Contains Tail

theorem lowerFunction_contains_body (ctx : Context)
    (frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (types : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}) :
    Contains (statement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      .endFunction ctx.fn.body) (lowerFunction ctx.program ctx.allocation ctx.fn) := by
  rcases ctx with ⟨p, allocation, fn, layout, typesFrame, locationsMap⟩
  dsimp only at frame types locations
  subst locationsMap
  unfold lowerFunction
  apply contains_lift_ok
  · simp only [frame, requireSome]
    rfl
  apply contains_lift_ok
  · simp only [types, fromIR, Except.mapError]
    rfl
  dsimp only
  repeat' (first
    | exact contains_self _ (tail_statement _ _ _ _ _)
    | (refine contains_bind_left _ _ _ ?_ ?_
       · exact contains_self _ (tail_statement _ _ _ _ _))
    | (refine contains_bind_right _ _ _ (fun value => ?_))
    | apply contains_if
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro value))

theorem function_run {p : Program} {allocation : AllocationCandidate} {fn : Function}
    {fresh : Nat} {output : BuildState}
    (h : lowerFunctionState p allocation fn fresh = .ok output) :
    (lowerFunction p allocation fn).run {fresh} = .ok ((), output) := by
  cases hr : (lowerFunction p allocation fn).run {fresh} with
  | error e => simp [lowerFunctionState, hr, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨result, state⟩
    cases result
    have he : state = output := by
      simpa only [lowerFunctionState, hr, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
    subst state
    rfl

theorem expressionSlice_of_occurs {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {ir : Config} {fn : Function}
    (lookup : p.function ir.frame.function = .ok fn) {depth : Nat} {expr : Expr}
    (occurs : ExprOccurs depth expr fn.body) :
    ∃ ctx startByte endByte, ContextAt p image ir ctx ∧
      ExpressionSlice image ctx depth expr startByte endByte := by
  obtain ⟨stream, hs⟩ := static_stream h
  obtain ⟨fresh, output, before, after, lowered, hi, _, _⟩ := lowerProgram_member hs lookup
  obtain ⟨ctx, hctx, hframe⟩ := lowerFunction_context lookup lowered
  have fnEq : ctx.fn = fn := Except.ok.inj (hctx.2.2.1.symm.trans lookup)
  have frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame := by
    simpa only [hctx.2.1, fnEq] using hframe
  have body := lowerFunction_contains_body ctx frame
    (by simpa only [hctx.1] using hctx.2.2.2.2.2.2.1) hctx.2.2.2.2.2.2.2
  have expressionBody := statement_contains_expression (stmt := ctx.fn.body) (ctx := ctx) (path := [])
    (exits := ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩)
    (continuation := .endFunction) (by simpa only [fnEq] using occurs)
  have contained := contains_trans expressionBody body
  have run : (lowerFunction ctx.program ctx.allocation ctx.fn).run {fresh} = .ok ((), output) := by
    simpa only [hctx.1, hctx.2.1, fnEq] using function_run lowered
  unfold Contains at contained
  obtain ⟨exprFresh, value, isolated, exprBefore, exprAfter, he, hitems, _⟩ := contained {fresh} () output run
  cases value
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [hctx.1]
    exact h.placement.1.2.2.2.2.2.1
  have refs := expression_references ctx depth expr image.poolOffsets names he
  refine ⟨ctx, itemBytes (before++exprBefore),
    itemBytes (before++exprBefore) + itemBytes isolated.items.reverse, hctx, ?_⟩
  apply expressionSlice_of_certificate h stream ctx depth expr exprFresh isolated
    (before++exprBefore) (exprAfter++after) he
  · simp only [hi, hitems, List.append_assoc]
  · exact refs.1
  · exact refs.2

#print axioms expressionSlice_of_occurs
end Validator.Lower.FragmentV1.Simulation.Statements
