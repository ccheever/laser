import S4Homes.Recipe.TestSupport.GlobalNodes
import Validator.Lower.FragmentV1.Simulation.Statements.NodeUniqueness
import S4Homes.R3.TestSupport.NodeUniqueness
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
open Simulation.Statements (resolvedKey functionList_keys_nodup validated_functionNames function_lookup)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Showcase.FragmentV1
open Simulation.Statements (resolvedKey functionList_keys_nodup validated_functionNames function_lookup)

theorem static_nodeKeys_nodup {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) : (image.nodes.map resolvedKey).Nodup := by
  obtain ⟨root, lookup, keys⟩ := static_nodeKeys h
  rw [keys]
  apply functionList_keys_nodup
  have original : p.functions.Pairwise (fun first second => first.name ≠ second.name) := by
    simpa only [List.Nodup, List.pairwise_map] using validated_functionNames h.valid
  apply List.pairwise_cons.mpr
  refine ⟨?_, original.filter _⟩
  intro fn member
  have different := (List.mem_filter.mp member).2
  have rootName := (function_lookup lookup).2
  intro same
  have bad : fn.name = p.entry.function := same.symm.trans rootName
  simp [bad] at different

theorem node_unique {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) {first second : NodeBoundary}
    (hf : first ∈ image.nodes) (hs : second ∈ image.nodes)
    (key : resolvedKey first = resolvedKey second) : first = second := by
  have injective := List.pairwise_map.mp (static_nodeKeys_nodup h)
  let R : NodeBoundary → NodeBoundary → Prop := fun a b => resolvedKey a = resolvedKey b → a = b
  have forward : image.nodes.Pairwise R := injective.imp (fun different same => False.elim (different same))
  have backward : image.nodes.Pairwise (flip R) := forward.imp (fun equal same => (equal same.symm).symm)
  exact List.Pairwise.forall_of_forall_of_flip (fun node _ _ => rfl) forward backward hf hs key

#print axioms static_nodeKeys_nodup
#print axioms node_unique
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
