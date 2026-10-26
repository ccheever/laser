import S4Homes.Recipe.Control.Tail
import S4Homes.Recipe.Control.Context
import S4Homes.R3.Control.Contains
import S4Homes.R3.Control.FunctionBody
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

attribute [local irreducible] S4Homes.recipeExpression S4Homes.recipeStatement R3.Control.Contains R3.Control.Tail

theorem lowerFunction_contains_body (ctx : S4Homes.Context)
    (frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (types : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}) :
    R3.Control.Contains (S4Homes.recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      .endFunction ctx.fn.body) (S4Homes.recipeFunction ctx.options ctx.program ctx.allocation ctx.fn) := by
  rcases ctx with ⟨options, p, allocation, fn, layout, typesFrame, locationsMap⟩
  dsimp only at frame types locations
  subst locationsMap
  unfold S4Homes.recipeFunction
  apply R3.Control.contains_lift_ok
  · simp only [frame, requireSome]
    rfl
  apply R3.Control.contains_lift_ok
  · simp only [types, fromIR, Except.mapError]
    rfl
  dsimp only
  repeat' (first
    | exact R3.Control.contains_self _ (tail_statement _ _ _ _ _)
    | (refine R3.Control.contains_bind_left _ _ _ ?_ ?_
       · exact R3.Control.contains_self _ (tail_statement _ _ _ _ _))
    | (refine R3.Control.contains_bind_right _ _ _ (fun value => ?_))
    | apply R3.Control.contains_if
    | exact R3.Control.tail_pure _
    | exact R3.Control.tail_lift _
    | exact R3.Control.tail_emit _
    | exact R3.Control.tail_addNode _ _ _ _ _ _
    | exact R3.Control.tail_slot _ _ _ _
    | exact R3.Control.tail_memoryAt _ _ _ _ _
    | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))
    | (refine R3.Control.tail_forIn _ _ _ (fun value acc => ?_))
    | apply R3.Control.tail_if
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro value))

theorem function_run {p : Program} {allocation : AllocationCandidate} {fn : Function}
    {fresh : Nat} {output : BuildState}
    (h : S4Homes.recipeFunctionState atomicWide p allocation fn fresh = .ok output) :
    (S4Homes.recipeFunction atomicWide p allocation fn).run {fresh} = .ok ((), output) := by
  cases hr : (S4Homes.recipeFunction atomicWide p allocation fn).run {fresh} with
  | error e => simp [S4Homes.recipeFunctionState, hr, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨result, state⟩
    cases result
    have he : state = output := by
      simpa only [S4Homes.recipeFunctionState, hr, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
    subst state
    rfl

end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
