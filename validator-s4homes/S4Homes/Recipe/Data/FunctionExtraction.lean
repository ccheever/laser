import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Substatements
import S4Homes.Recipe.Data.FunctionContext

/-!
[observed] Syntax port of `S4Homes/R3/Data/FunctionExtraction.lean` to the atomic recipe builder.

[observed] S3's successful-substream argument follows the configured function
wrapper; the omitted zero prefix contributes no additional premise.
-- @ref LLP 0002.003#34-producers — extract configured bodies with their real builder states.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

attribute [local irreducible] recipeExpression recipeStatement Contains Tail

theorem lowerFunction_contains_body (ctx : Context)
    (frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (types : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}) :
    Contains (recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      .endFunction ctx.fn.body) (recipeFunction ctx.options ctx.program ctx.allocation ctx.fn) := by
  rcases ctx with ⟨options, p, allocation, fn, layout, typesFrame, locationsMap⟩
  dsimp only at frame types locations
  subst locationsMap
  unfold recipeFunction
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
    (h : recipeFunctionState options p allocation fn fresh = .ok output) :
    (recipeFunction options p allocation fn).run {fresh} = .ok ((), output) := by
  cases hr : (recipeFunction options p allocation fn).run {fresh} with
  | error e => simp [recipeFunctionState, hr, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨result, state⟩
    cases result
    have he : state = output := by
      simpa only [recipeFunctionState, hr, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
    subst state
    rfl


#print axioms lowerFunction_contains_body
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
