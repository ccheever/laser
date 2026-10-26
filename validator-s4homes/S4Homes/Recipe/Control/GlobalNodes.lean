import S4Homes.Recipe.Control.FunctionNodes
import S4Homes.Recipe.Control.FunctionBody
import S4Homes.R3.Control.GlobalNodes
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

theorem lowerFunctions_nodeKeys {p : Program} {allocation : AllocationCandidate}
    {functions : List Function} {fresh : Nat} {whole : BuildState}
    (h : S4Homes.recipeFunctions atomicWide p allocation functions fresh = .ok whole) :
    whole.nodes.map R3.Control.nodeKey = functions.flatMap functionKeys := by
  induction functions generalizing fresh whole with
  | nil => cases h; rfl
  | cons fn functions ih =>
    cases hh : S4Homes.recipeFunctionState atomicWide p allocation fn fresh with
    | error e => simp [S4Homes.recipeFunctions, hh, bind, Except.bind] at h
    | ok head =>
      cases ht : S4Homes.recipeFunctions atomicWide p allocation functions head.fresh with
      | error e => simp [S4Homes.recipeFunctions, hh, ht, bind, Except.bind] at h
      | ok tail =>
        have he : S4Homes.appendFunction head tail = whole := by
          simpa only [S4Homes.recipeFunctions, hh, ht, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
        subst whole
        have key := function_nodeKeys atomicWide p allocation fn {fresh} () head (function_run hh)
        simp only [List.map_nil, List.append_nil] at key
        simp only [S4Homes.appendFunction, List.map_append, List.map_reverse, key, List.reverse_reverse,
          List.flatMap_cons, functionKeys, ih ht]

theorem static_nodeKeys {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) :
    ∃ root, p.function p.entry.function = .ok root ∧
      image.nodes.map resolvedKey =
        (root :: p.functions.filter (fun fn => fn.name != p.entry.function)).flatMap functionKeys := by
  obtain ⟨stream, hs⟩ := static_stream h
  have resolved := mapM_preserves_keys (resolveNode stream.labels) R3.Control.nodeKey resolvedKey
    (fun _ _ hr => R3.Control.resolveNode_key hr) stream.nodes
  cases rootLookup : p.function p.entry.function with
  | error e => simp [S4Homes.recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at hs
  | ok root =>
    have lowered : S4Homes.recipeFunctions atomicWide p image.allocation
        (root::p.functions.filter (fun fn => fn.name != p.entry.function)) 0 = .ok stream.symbolic := by
      simpa only [S4Homes.recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] using hs
    exact ⟨root, rfl, resolved.trans (lowerFunctions_nodeKeys lowered)⟩

end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
