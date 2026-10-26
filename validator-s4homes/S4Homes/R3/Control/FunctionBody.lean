import S4Homes.R3.Control.Context
import S4Homes.R3.Control.Contains

/-!
[observed] Adapted from S3 Simulation.Statements builder proofs, using the
configured S4 recipes and executable allocator item representation.
-- @ref LLP 0002.003#118-s4-the-route — reuse control structure while changing home recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

attribute [local irreducible] S4Homes.expression S4Homes.statement Contains Tail

theorem lowerFunction_contains_body (ctx : S4Homes.Context)
    (frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (types : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}) :
    Contains (S4Homes.statement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      .endFunction ctx.fn.body) (S4Homes.lowerFunction ctx.options ctx.program ctx.allocation ctx.fn) := by
  rcases ctx with ⟨options, p, allocation, fn, layout, typesFrame, locationsMap⟩
  dsimp only at frame types locations
  subst locationsMap
  unfold S4Homes.lowerFunction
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
    (h : S4Homes.lowerFunctionState nozeroWide p allocation fn fresh = .ok output) :
    (S4Homes.lowerFunction nozeroWide p allocation fn).run {fresh} = .ok ((), output) := by
  cases hr : (S4Homes.lowerFunction nozeroWide p allocation fn).run {fresh} with
  | error e => simp [S4Homes.lowerFunctionState, hr, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨result, state⟩
    cases result
    have he : state = output := by
      simpa only [S4Homes.lowerFunctionState, hr, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
    subst state
    rfl

end Validator.Lower.FragmentV1.S4Homes.R3.Control
