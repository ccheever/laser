import Validator.Lower.FragmentV1.Simulation.Statements.FunctionNodes
import Validator.Lower.FragmentV1.Simulation.Statements.Extraction

/-!
[inferred] The global certificate's resolved structural identities are the
entry-first concatenation of the source control trees. Label resolution also
retains each symbolic node's exact start-label lookup.
-- @ref LLP 0002.003#34-producers — extract source identities and byte labels from the checked global node stream.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

def resolvedKey (node : NodeBoundary) : NodeKey := (node.function, node.path, node.source)

def functionKeys (fn : Function) : List NodeKey :=
  statementKeys fn.name [] fn.body ++ [(fn.name, [], .endFunction)]

theorem resolveNode_key {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (h : resolveNode labels symbolic = .ok node) : resolvedKey node = nodeKey symbolic := by
  unfold resolveNode at h
  repeat (rw [bind_ok] at h; obtain ⟨_, _, h⟩ := h)
  split at h
  · cases h
  · cases h; rfl

theorem resolveNode_start {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (h : resolveNode labels symbolic = .ok node) :
    labels.get? symbolic.startLabel = some node.code.startByte := by
  unfold resolveNode at h
  obtain ⟨start, hs, h⟩ := (bind_ok _ _ _).mp h
  have lookup : labels.get? symbolic.startLabel = some start := by
    unfold labelOffset at hs
    cases hv : labels.get? symbolic.startLabel with
    | none => rw [hv] at hs; cases hs
    | some actual =>
      rw [hv] at hs
      have same : actual = start := Except.ok.inj hs
      rw [same]
  repeat (rw [bind_ok] at h; obtain ⟨_, _, h⟩ := h)
  split at h
  · cases h
  · cases h; exact lookup

theorem mapM_preserves_keys {α β κ ε : Type} (f : α → Except ε β) (firstKey : α → κ) (secondKey : β → κ)
    (preserved : ∀ x y, f x = .ok y → secondKey y = firstKey x)
    {xs : List α} {ys : List β} (h : xs.mapM f = .ok ys) : ys.map secondKey = xs.map firstKey := by
  induction xs generalizing ys with
  | nil => cases h; rfl
  | cons x xs ih =>
    rw [List.mapM_cons] at h
    obtain ⟨y, hy, h⟩ := (bind_ok _ _ _).mp h
    obtain ⟨rest, hr, h⟩ := (bind_ok _ _ _).mp h
    cases h
    simp only [List.map_cons, preserved x y hy, ih hr]

theorem mapM_member {α β ε : Type} (f : α → Except ε β) {xs : List α} {ys : List β}
    {value : β} (mapping : xs.mapM f = .ok ys) (member : value ∈ ys) :
    ∃ source ∈ xs, f source = .ok value := by
  induction xs generalizing ys with
  | nil => cases mapping; simp at member
  | cons first rest ih =>
    rw [List.mapM_cons] at mapping
    obtain ⟨head, hh, mapping⟩ := (bind_ok _ _ _).mp mapping
    obtain ⟨tail, ht, mapping⟩ := (bind_ok _ _ _).mp mapping
    cases mapping
    rcases List.mem_cons.mp member with rfl | member
    · exact ⟨first, by simp, hh⟩
    · obtain ⟨source, hs, hr⟩ := ih ht member
      exact ⟨source, by simp [hs], hr⟩

theorem mapM_source {α β ε : Type} (f : α → Except ε β) {xs : List α} {ys : List β}
    {source : α} (mapping : xs.mapM f = .ok ys) (member : source ∈ xs) :
    ∃ value ∈ ys, f source = .ok value := by
  induction xs generalizing ys with
  | nil => simp at member
  | cons first rest ih =>
    rw [List.mapM_cons] at mapping
    obtain ⟨head, hh, mapping⟩ := (bind_ok _ _ _).mp mapping
    obtain ⟨tail, ht, mapping⟩ := (bind_ok _ _ _).mp mapping
    cases mapping
    rcases List.mem_cons.mp member with rfl | member
    · exact ⟨head, by simp, hh⟩
    · obtain ⟨value, hv, hr⟩ := ih ht member
      exact ⟨value, by simp [hv], hr⟩

theorem lowerFunctions_nodeKeys {p : Program} {allocation : AllocationCandidate}
    {functions : List Function} {fresh : Nat} {whole : BuildState}
    (h : lowerFunctions p allocation functions fresh = .ok whole) :
    whole.nodes.map nodeKey = functions.flatMap functionKeys := by
  induction functions generalizing fresh whole with
  | nil => cases h; rfl
  | cons fn functions ih =>
    cases hh : lowerFunctionState p allocation fn fresh with
    | error e => simp [lowerFunctions, hh, bind, Except.bind] at h
    | ok head =>
      cases ht : lowerFunctions p allocation functions head.fresh with
      | error e => simp [lowerFunctions, hh, ht, bind, Except.bind] at h
      | ok tail =>
        have he : appendFunction head tail = whole := by
          simpa only [lowerFunctions, hh, ht, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
        subst whole
        have key := function_nodeKeys p allocation fn {fresh} () head (function_run hh)
        simp only [List.map_nil, List.append_nil] at key
        simp only [appendFunction, List.map_append, List.map_reverse, key, List.reverse_reverse,
          List.flatMap_cons, functionKeys, ih ht]

theorem static_nodeKeys {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) :
    ∃ root, p.function p.entry.function = .ok root ∧
      image.nodes.map resolvedKey =
        (root :: p.functions.filter (fun fn => fn.name != p.entry.function)).flatMap functionKeys := by
  obtain ⟨stream, hs⟩ := static_stream h
  have resolved := mapM_preserves_keys (resolveNode stream.labels) nodeKey resolvedKey
    (fun _ _ hr => resolveNode_key hr) stream.nodes
  cases rootLookup : p.function p.entry.function with
  | error e => simp [lowerProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at hs
  | ok root =>
    have lowered : lowerFunctions p image.allocation
        (root::p.functions.filter (fun fn => fn.name != p.entry.function)) 0 = .ok stream.symbolic := by
      simpa only [lowerProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] using hs
    exact ⟨root, rfl, resolved.trans (lowerFunctions_nodeKeys lowered)⟩

theorem node_has_symbolic_start {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {node : NodeBoundary} (member : node ∈ image.nodes) :
    ∃ stream : Stream image, ∃ symbolic ∈ stream.symbolic.nodes,
      resolveNode stream.labels symbolic = .ok node ∧
      stream.labels.get? symbolic.startLabel = some node.code.startByte ∧
      resolvedKey node = nodeKey symbolic := by
  obtain ⟨stream, _⟩ := static_stream h
  obtain ⟨symbolic, hm, hr⟩ := mapM_member (resolveNode stream.labels) stream.nodes member
  exact ⟨stream, symbolic, hm, hr, resolveNode_start hr, resolveNode_key hr⟩

#print axioms static_nodeKeys
#print axioms node_has_symbolic_start
end Validator.Lower.FragmentV1.Simulation.Statements
