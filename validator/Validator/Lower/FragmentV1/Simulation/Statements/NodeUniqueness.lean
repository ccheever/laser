import Validator.Lower.FragmentV1.Simulation.Statements.GlobalNodes
import Validator.Lower.FragmentV1.Simulation.Statements.Structural
import Validator.Showcase.FragmentV1Rules.Distinct

/-!
[inferred] No two certified structural nodes have the same function/path/source
key. This permits a current source point to identify its unique emitted node,
including programs with repeated identical statements.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structural labels are unambiguous across the active control context.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem statement_end_absent (fn : Name) (path finishPath : List Nat) (stmt : Stmt) :
    (fn, finishPath, ControlPoint.endFunction) ∉ statementKeys fn path stmt := by
  induction stmt generalizing path finishPath <;> simp [statementKeys, *]

theorem functionKeys_nodup (fn : Function) : (functionKeys fn).Nodup := by
  apply List.nodup_append.mpr
  refine ⟨statementKeys_nodup _ _ _, by simp, ?_⟩
  intro key member endKey ending same
  have he : key = (fn.name, [], .endFunction) := same.trans (List.mem_singleton.mp ending)
  rw [he] at member
  exact statement_end_absent _ _ _ _ member

theorem statementKey_function {fn : Name} {path : List Nat} {stmt : Stmt} {key : NodeKey}
    (member : key ∈ statementKeys fn path stmt) : key.1 = fn := by
  rw [statementKeys_control fn path [] stmt] at member
  obtain ⟨node, _, rfl⟩ := List.mem_map.mp member
  rfl

theorem functionKey_function {fn : Function} {key : NodeKey} (member : key ∈ functionKeys fn) :
    key.1 = fn.name := by
  rcases List.mem_append.mp member with statement | ending
  · exact statementKey_function statement
  · have he : key = (fn.name, [], .endFunction) := List.mem_singleton.mp ending
    subst key
    rfl

theorem functionList_keys_nodup (functions : List Function)
    (names : functions.Pairwise (fun first second => first.name ≠ second.name)) :
    (functions.flatMap functionKeys).Nodup := by
  apply List.pairwise_flatMap.mpr
  refine ⟨fun fn _ => functionKeys_nodup fn, ?_⟩
  apply names.imp
  intro first second different key₁ h₁ key₂ h₂ same
  apply different
  exact (functionKey_function h₁).symm.trans ((congrArg Prod.fst same).trans (functionKey_function h₂))

theorem validated_functionNames {p : Program} (h : p.validate = .ok ()) :
    (p.functions.map (·.name)).Nodup := by
  apply Hoare.distinct_nodup
  unfold Program.validate at h
  split at h
  · cases h
  · rename_i good
    cases hd : distinct (p.functions.map (·.name)) with
    | false => simp only [hd, Bool.not_false, Bool.true_or] at good; contradiction
    | true => rfl

theorem static_nodeKeys_nodup {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) : (image.nodes.map resolvedKey).Nodup := by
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
    (h : Static p candidate image) {first second : NodeBoundary}
    (hf : first ∈ image.nodes) (hs : second ∈ image.nodes)
    (key : resolvedKey first = resolvedKey second) : first = second := by
  have injective := List.pairwise_map.mp (static_nodeKeys_nodup h)
  let R : NodeBoundary → NodeBoundary → Prop := fun a b => resolvedKey a = resolvedKey b → a = b
  have forward : image.nodes.Pairwise R := injective.imp (fun different same => False.elim (different same))
  have backward : image.nodes.Pairwise (flip R) := forward.imp (fun equal same => (equal same.symm).symm)
  exact List.Pairwise.forall_of_forall_of_flip (fun node _ _ => rfl) forward backward hf hs key

#print axioms static_nodeKeys_nodup
#print axioms node_unique
end Validator.Lower.FragmentV1.Simulation.Statements
