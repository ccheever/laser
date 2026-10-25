import Validator.Lower.FragmentV1.Simulation.Statements.Split
import Validator.Lower.FragmentV1.Simulation.Statements.StatementShape
import Validator.Lower.FragmentV1.Simulation.Statements.StatementExtraction
import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees
import Validator.Lower.FragmentV1.Simulation.Statements.ControlOccurrences

/-!
[inferred] Atomic erasures emit only their start/end labels. Their actual
resolved node consequently has zero words; this does not identify the outer
continuation or bypass any enclosing conditional join branch.
-- @ref LLP 0002.003#34-producers — derive zero-word erasure boundaries from the exact certificate run.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem erased_shape {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {statement : Stmt} {fresh : Nat} {output : BuildState}
    (erased : AtomicErased statement)
    (run : (Certificate.statement ctx path exits continuation statement).run {fresh} = .ok ((), output)) :
    output.nodes = [rootSymbolic ctx path exits statement fresh] ∧
      output.calls = [] ∧
      output.items.reverse = [.label (labelAt fresh), .label (labelAt (fresh+1))] := by
  have body := statement_body_run run
  cases erased <;> cases body <;> exact ⟨rfl, rfl, rfl⟩

private theorem labelOffset_eq {labels : Labels} {name : Label} {offset : Nat}
    (h : labelOffset labels name = .ok offset) : labels.get? name = some offset := by
  unfold labelOffset at h
  cases lookup : labels.get? name with
  | none => rw [lookup] at h; cases h
  | some actual => rw [lookup] at h; cases h; rfl

theorem resolveNode_zero {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (resolved : resolveNode labels symbolic = .ok node)
    (same : labels.get? symbolic.startLabel = labels.get? symbolic.endLabel) :
    node.code.wordLength = 0 := by
  unfold resolveNode at resolved
  obtain ⟨start, hs, resolved⟩ := (bind_ok _ _ _).mp resolved
  obtain ⟨finish, hf, resolved⟩ := (bind_ok _ _ _).mp resolved
  have equal : start = finish := Option.some.inj
    ((labelOffset_eq hs).symm.trans (same.trans (labelOffset_eq hf)))
  repeat (rw [bind_ok] at resolved; obtain ⟨_, _, resolved⟩ := resolved)
  split at resolved
  · cases resolved
  · cases resolved
    simp only [equal, Nat.sub_self, Nat.zero_div]

/-- The current PC is at a certified empty atomic boundary. Continuing from
that boundary still requires a located machine path to the next source node. -/
theorem erased_current_zero {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) {statement : Stmt} (erased : AtomicErased statement)
    (rest : List Task) (todo : ir.todo = .stmt statement :: rest) :
    ∃ node ∈ image.nodes, node.function = ir.frame.function ∧
      node.source = .statement statement ∧ node.code.wordLength = 0 ∧
      s.machine.pc = a.imageBase + BitVec.ofNat 64 node.code.startByte := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement statement := point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  obtain ⟨nodes, _, shape⟩ := erased_shape erased run
  have rootMember : rootSymbolic ctx source.path exits statement fresh ∈ output.nodes := by
    simp only [nodes, List.mem_singleton]
  obtain ⟨node, nodeInImage, resolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ rootMember)
  have sameKey : resolvedKey current = resolvedKey node := by
    rw [resolveNode_key resolved]
    simp only [resolvedKey, nodeKey, rootSymbolic, currentFunction, currentPath,
      currentSource, context.2.2.2.1, point]
  have sameNode := node_unique h currentMember nodeInImage sameKey
  have gathered : gatherLabels (before ++ .label (labelAt fresh) ::
      .label (labelAt (fresh+1)) :: after) 0 {} = .ok (stream.labels, stream.endByte) := by
    simpa only [items, shape, List.append_assoc, List.cons_append, List.nil_append] using stream.gathered
  obtain ⟨prior, start, gatheredBefore, gatheredLabels⟩ := gatherLabels_split (head := before) gathered
  have priorWF := (gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty gatheredBefore).1
  have sameLabels := gatherLabels_consecutive priorWF gatheredLabels
  have zero := resolveNode_zero resolved sameLabels
  rw [← sameNode] at zero
  exact ⟨current, currentMember, currentFunction, currentSource.trans point, zero, pc⟩

#print axioms erased_shape
#print axioms resolveNode_zero
#print axioms erased_current_zero
end Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
