import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.FunctionNodes
import S4Homes.Recipe.Data.FunctionExtraction
import S4Homes.Recipe.Data.Syntax
import Validator.Lower.FragmentV1.Simulation.Statements.NodeUniqueness

/-!
[observed] Syntax port of `S4Homes/R3/Data/GlobalNodes.lean` to the atomic recipe builder.

[observed] S3's source-tree key uniqueness applies unchanged. The configured
builder's metadata projection and shared resolver supply its exact key list.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain unique configured source boundaries.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

abbrev resolvedKey := Simulation.Statements.resolvedKey
abbrev functionKeys := Simulation.Statements.functionKeys

theorem lowerFunctions_nodeKeys {options : LoweringOptions} {p : Program} {allocation : AllocationCandidate}
    {functions : List Function} {fresh : Nat} {whole : BuildState}
    (h : recipeFunctions options p allocation functions fresh = .ok whole) :
    whole.nodes.map nodeKey = functions.flatMap functionKeys := by
  induction functions generalizing fresh whole with
  | nil => cases h; rfl
  | cons fn functions ih =>
    cases hh : recipeFunctionState options p allocation fn fresh with
    | error e => simp [recipeFunctions, hh, bind, Except.bind] at h
    | ok head =>
      cases ht : recipeFunctions options p allocation functions head.fresh with
      | error e => simp [recipeFunctions, hh, ht, bind, Except.bind] at h
      | ok tail =>
        have he : appendFunction head tail = whole := by
          simpa only [recipeFunctions, hh, ht, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
        subst whole
        have key := function_nodeKeys options p allocation fn {fresh} () head (function_run hh)
        simp only [List.map_nil, List.append_nil] at key
        simp only [appendFunction, List.map_append, List.map_reverse, key, List.reverse_reverse,
          List.flatMap_cons, functionKeys, Simulation.Statements.functionKeys, statementKeys, ih ht]

theorem static_nodeKeys {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) :
    ∃ root, p.function p.entry.function = .ok root ∧
      image.nodes.map resolvedKey =
        (root :: p.functions.filter (fun fn => fn.name != p.entry.function)).flatMap functionKeys := by
  obtain ⟨symbolic, labels, bytes, all, hs, gathered, resolvedInstructions, nodes, calls⟩ := static_resolution h
  have resolved := Simulation.Statements.mapM_preserves_keys (resolveNode labels) nodeKey resolvedKey
    (fun _ _ hr => resolveNode_key hr) nodes
  cases rootLookup : p.function p.entry.function with
  | error e => simp [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at hs
  | ok root =>
    have lowered : recipeFunctions atomicWide p image.allocation
        (root::p.functions.filter (fun fn => fn.name != p.entry.function)) 0 = .ok symbolic := by
      simpa only [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] using hs
    exact ⟨root, rfl, resolved.trans (lowerFunctions_nodeKeys lowered)⟩

theorem static_nodeKeys_nodup {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) : (image.nodes.map resolvedKey).Nodup := by
  obtain ⟨root, lookup, keys⟩ := static_nodeKeys h
  rw [keys]
  apply Simulation.Statements.functionList_keys_nodup
  have original : p.functions.Pairwise (fun first second => first.name ≠ second.name) := by
    simpa only [List.Nodup, List.pairwise_map] using Simulation.Statements.validated_functionNames h.valid
  apply List.pairwise_cons.mpr
  refine ⟨?_, original.filter _⟩
  intro fn member
  have different := (List.mem_filter.mp member).2
  have rootName := (Simulation.Frames.lookup_function lookup).2
  intro same
  have bad : fn.name = p.entry.function := same.symm.trans rootName
  simp [bad] at different

theorem node_unique {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) {first second : NodeBoundary}
    (hf : first ∈ image.nodes) (hs : second ∈ image.nodes)
    (key : resolvedKey first = resolvedKey second) : first = second := by
  have injective := List.pairwise_map.mp (static_nodeKeys_nodup h)
  let R : NodeBoundary → NodeBoundary → Prop := fun a b => resolvedKey a = resolvedKey b → a = b
  have forward : image.nodes.Pairwise R := injective.imp (fun different same => False.elim (different same))
  have backward : image.nodes.Pairwise (flip R) := forward.imp (fun equal same => (equal same.symm).symm)
  exact List.Pairwise.forall_of_forall_of_flip (fun node _ _ => rfl) forward backward hf hs key

#print axioms node_unique
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
