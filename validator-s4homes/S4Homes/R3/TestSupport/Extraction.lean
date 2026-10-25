import S4Homes.R3.TestSupport.Substatements
import S4Homes.R3.TestSupport.FunctionBuild

/-!
[observed] Configured transport of S3 `Simulation/Statements/Extraction.lean`.
-- @ref LLP 0002.003#118-s4-the-route — retain exact configured syntax and reuse S3 source facts.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

attribute [local irreducible] expression statement Contains Tail

theorem lowerFunction_contains_body (ctx : Context)
    (frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (types : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}) :
    Contains (statement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      .endFunction ctx.fn.body) (lowerFunction ctx.options ctx.program ctx.allocation ctx.fn) := by
  rcases ctx with ⟨options, p, allocation, fn, layout, typesFrame, locationsMap⟩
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
    | exact tail_ingress _
    | exact tail_constant _ _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro value))

theorem function_run {options : LoweringOptions} {p : Program} {allocation : AllocationCandidate} {fn : Function}
    {fresh : Nat} {output : BuildState}
    (h : lowerFunctionState options p allocation fn fresh = .ok output) :
    (lowerFunction options p allocation fn).run {fresh} = .ok ((), output) := by
  cases hr : (lowerFunction options p allocation fn).run {fresh} with
  | error e => simp [lowerFunctionState, hr, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨result, state⟩
    cases result
    have he : state = output := by
      simpa only [lowerFunctionState, hr, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
    subst state
    rfl

end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
