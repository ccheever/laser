import S4Homes.Recipe.TestSupport.Substatements
import S4Homes.R3.TestSupport.FunctionBuild
import S4Homes.R3.TestSupport.Extraction
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.TestSupport
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Simulation.Statements (bind_ok)

attribute [local irreducible] recipeExpression recipeStatement R3.TestSupport.Contains R3.TestSupport.Tail

theorem lowerFunction_contains_body (ctx : Context)
    (frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (types : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}) :
    R3.TestSupport.Contains (recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      .endFunction ctx.fn.body) (recipeFunction ctx.options ctx.program ctx.allocation ctx.fn) := by
  rcases ctx with ⟨options, p, allocation, fn, layout, typesFrame, locationsMap⟩
  dsimp only at frame types locations
  subst locationsMap
  unfold recipeFunction
  apply R3.TestSupport.contains_lift_ok
  · simp only [frame, requireSome]
    rfl
  apply R3.TestSupport.contains_lift_ok
  · simp only [types, fromIR, Except.mapError]
    rfl
  dsimp only
  repeat' (first
    | exact R3.TestSupport.contains_self _ (tail_statement _ _ _ _ _)
    | (refine R3.TestSupport.contains_bind_left _ _ _ ?_ ?_
       · exact R3.TestSupport.contains_self _ (tail_statement _ _ _ _ _))
    | (refine R3.TestSupport.contains_bind_right _ _ _ (fun value => ?_))
    | apply R3.TestSupport.contains_if
    | exact R3.TestSupport.tail_pure _
    | exact R3.TestSupport.tail_lift _
    | exact R3.TestSupport.tail_emit _
    | exact R3.TestSupport.tail_ingress _
    | exact R3.TestSupport.tail_constant _ _
    | exact R3.TestSupport.tail_addNode _ _ _ _ _ _
    | exact R3.TestSupport.tail_slot _ _ _ _
    | exact R3.TestSupport.tail_memoryAt _ _ _ _ _
    | (refine R3.TestSupport.tail_bind _ _ ?_ (fun value => ?_))
    | (refine R3.TestSupport.tail_forIn _ _ _ (fun value acc => ?_))
    | apply R3.TestSupport.tail_if
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro value))

theorem function_run {options : LoweringOptions} {p : Program} {allocation : AllocationCandidate} {fn : Function}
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

end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
