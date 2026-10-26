import Validator.Lower.FragmentV1.Simulation.Statements.GlobalNodes
import S4Homes.Recipe.TestSupport.FunctionNodes
import S4Homes.Recipe.TestSupport.Extraction
import S4Homes.Recipe.TestSupport.Certificate
import S4Homes.R3.TestSupport.GlobalNodes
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
open Simulation.Statements (bind_ok NodeKey statementKeys functionKeys resolvedKey function_lookup)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
theorem lowerFunctions_nodeKeys {p : Program} {allocation : AllocationCandidate}
    {functions : List Function} {fresh : Nat} {whole : BuildState}
    (h : recipeFunctions atomicWide p allocation functions fresh = .ok whole) :
    whole.nodes.map R3.TestSupport.nodeKey = functions.flatMap functionKeys := by
  induction functions generalizing fresh whole with
  | nil => cases h; rfl
  | cons fn functions ih =>
    cases hh : recipeFunctionState atomicWide p allocation fn fresh with
    | error e => simp [recipeFunctions, hh, bind, Except.bind] at h
    | ok head =>
      cases ht : recipeFunctions atomicWide p allocation functions head.fresh with
      | error e => simp [recipeFunctions, hh, ht, bind, Except.bind] at h
      | ok tail =>
        have he : appendFunction head tail = whole := by
          simpa only [recipeFunctions, hh, ht, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
        subst whole
        have key := function_nodeKeys p allocation fn {fresh} () head (function_run hh)
        simp only [List.map_nil, List.append_nil] at key
        simp only [appendFunction, List.map_append, List.map_reverse, key, List.reverse_reverse,
          List.flatMap_cons, functionKeys, ih ht]

theorem static_nodeKeys {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) :
    ∃ root, p.function p.entry.function = .ok root ∧
      image.nodes.map resolvedKey =
        (root :: p.functions.filter (fun fn => fn.name != p.entry.function)).flatMap functionKeys := by
  obtain ⟨stream, hs⟩ := static_stream h
  have resolved := R3.TestSupport.mapM_preserves_keys (resolveNode stream.labels) R3.TestSupport.nodeKey resolvedKey
    (fun _ _ hr => R3.TestSupport.resolveNode_key hr) stream.nodes
  cases rootLookup : p.function p.entry.function with
  | error e => simp [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at hs
  | ok root =>
    have lowered : recipeFunctions atomicWide p image.allocation
        (root::p.functions.filter (fun fn => fn.name != p.entry.function)) 0 = .ok stream.symbolic := by
      simpa only [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] using hs
    exact ⟨root, rfl, resolved.trans (lowerFunctions_nodeKeys lowered)⟩

theorem node_has_symbolic_start {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) {node : NodeBoundary} (member : node ∈ image.nodes) :
    ∃ stream : R3.TestSupport.Stream image, ∃ symbolic ∈ stream.symbolic.nodes,
      resolveNode stream.labels symbolic = .ok node ∧
      stream.labels.get? symbolic.startLabel = some node.code.startByte ∧
      resolvedKey node = R3.TestSupport.nodeKey symbolic := by
  obtain ⟨stream, _⟩ := static_stream h
  obtain ⟨symbolic, hm, hr⟩ := R3.TestSupport.mapM_member (resolveNode stream.labels) stream.nodes member
  exact ⟨stream, symbolic, hm, hr, R3.TestSupport.resolveNode_start hr, R3.TestSupport.resolveNode_key hr⟩

#print axioms static_nodeKeys
#print axioms node_has_symbolic_start
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
