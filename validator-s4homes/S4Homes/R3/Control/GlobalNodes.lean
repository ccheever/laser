import S4Homes.R3.Control.FunctionNodes
import S4Homes.R3.Control.FunctionBody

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

theorem lowerFunctions_nodeKeys {p : Program} {allocation : AllocationCandidate}
    {functions : List Function} {fresh : Nat} {whole : BuildState}
    (h : S4Homes.lowerFunctions nozeroWide p allocation functions fresh = .ok whole) :
    whole.nodes.map nodeKey = functions.flatMap functionKeys := by
  induction functions generalizing fresh whole with
  | nil => cases h; rfl
  | cons fn functions ih =>
    cases hh : S4Homes.lowerFunctionState nozeroWide p allocation fn fresh with
    | error e => simp [S4Homes.lowerFunctions, hh, bind, Except.bind] at h
    | ok head =>
      cases ht : S4Homes.lowerFunctions nozeroWide p allocation functions head.fresh with
      | error e => simp [S4Homes.lowerFunctions, hh, ht, bind, Except.bind] at h
      | ok tail =>
        have he : S4Homes.appendFunction head tail = whole := by
          simpa only [S4Homes.lowerFunctions, hh, ht, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
        subst whole
        have key := function_nodeKeys nozeroWide p allocation fn {fresh} () head (function_run hh)
        simp only [List.map_nil, List.append_nil] at key
        simp only [S4Homes.appendFunction, List.map_append, List.map_reverse, key, List.reverse_reverse,
          List.flatMap_cons, functionKeys, ih ht]

theorem static_nodeKeys {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : R3.Static p candidate image) :
    ∃ root, p.function p.entry.function = .ok root ∧
      image.nodes.map resolvedKey =
        (root :: p.functions.filter (fun fn => fn.name != p.entry.function)).flatMap functionKeys := by
  obtain ⟨stream, hs⟩ := static_stream h
  have resolved := mapM_preserves_keys (resolveNode stream.labels) nodeKey resolvedKey
    (fun _ _ hr => resolveNode_key hr) stream.nodes
  cases rootLookup : p.function p.entry.function with
  | error e => simp [S4Homes.lowerProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at hs
  | ok root =>
    have lowered : S4Homes.lowerFunctions nozeroWide p image.allocation
        (root::p.functions.filter (fun fn => fn.name != p.entry.function)) 0 = .ok stream.symbolic := by
      simpa only [S4Homes.lowerProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] using hs
    exact ⟨root, rfl, resolved.trans (lowerFunctions_nodeKeys lowered)⟩

end Validator.Lower.FragmentV1.S4Homes.R3.Control
