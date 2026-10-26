import S4Homes.Recipe.Control.Stream
import S4Homes.R3.Control.Context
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

private theorem lift_bind_ok {α β : Type} (action : LowerM α) (next : α → Build β)
    (input : BuildState) (result : β × BuildState)
    (h : (monadLift action >>= next).run input = .ok result) :
    ∃ value, action = .ok value ∧ (next value).run input = .ok result := by
  cases action with
  | error e => cases h
  | ok value => exact ⟨value, rfl, h⟩

theorem lowerFunction_context {p : Program} {image : Image} {ir : Config} {fn : Function}
    {fresh : Nat} {output : BuildState}
    (lookup : p.function ir.frame.function = .ok fn)
    (lowered : S4Homes.recipeFunctionState atomicWide p image.allocation fn fresh = .ok output) :
    ∃ ctx, Recipe.ContextAt atomicWide p image ir ctx ∧
      image.allocation.frames.find? (·.function == fn.name) = some ctx.frame := by
  have fnName := (function_lookup lookup).2
  cases hr : (S4Homes.recipeFunction atomicWide p image.allocation fn).run {fresh} with
  | error e => simp [S4Homes.recipeFunctionState, hr, bind, Except.bind] at lowered
  | ok pair =>
    rcases pair with ⟨result, state⟩
    unfold S4Homes.recipeFunction at hr
    obtain ⟨frame, hf, hr⟩ := lift_bind_ok _ _ _ _ hr
    obtain ⟨types, ht, _⟩ := lift_bind_ok _ _ _ _ hr
    cases hfind : image.allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, hfind] at hf
    | some found =>
      have same : found = frame := by simpa only [requireSome, hfind, Except.ok.injEq] using hf
      subst found
      have frameName : frame.function = fn.name := by simpa using List.find?_some hfind
      have static : staticFrame p fn = .ok types := by
        cases hs : staticFrame p fn with
        | error e => simp only [fromIR, hs, Except.mapError, reduceCtorEq] at ht
        | ok actual =>
          have he : actual = types := by
            simpa only [fromIR, hs, Except.mapError, Except.ok.injEq] using ht
          rw [he]
      refine ⟨⟨atomicWide, p, image.allocation, fn, frame, types,
        frame.homes.foldl (fun map h => map.insert h.name h) {}⟩,
        ⟨rfl, rfl, rfl, lookup, fnName, List.mem_of_find?_eq_some hfind,
          frameName.trans fnName, static, rfl⟩, rfl⟩

end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
