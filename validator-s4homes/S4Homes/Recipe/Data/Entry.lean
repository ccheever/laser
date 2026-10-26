import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.GlobalNodes
import S4Homes.Recipe.Data.StatementExtraction
import S4Homes.Recipe.Data.Shape

namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (point_eq_head function_at_node mapM_source)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

/-!
[observed] Syntax port of `S4Homes/R3/Data/Entry.lean` to the atomic recipe builder.

[observed] S3's occurrence/key/current-PC proof over the configured stream.
-- @ref LLP 0002.003#34-producers — locate exact configured data recipeStatement entries.
-/
theorem statement_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (stmt : Stmt) (rest : List Task)
    (todo : ir.todo = .stmt stmt :: rest) :
    ∃ stream : Stream image, ∃ ctx path exits continuation fresh output before after,
      ContextAt atomicWide p image ir ctx ∧
      (S4Homes.recipeStatement ctx path exits continuation stmt).run {fresh} = .ok ((), output) ∧
      stream.symbolic.items = before ++ output.items.reverse ++ after ∧
      (∀ node ∈ output.nodes, node ∈ stream.symbolic.nodes) ∧
      s.machine.pc = a.imageBase+BitVec.ofNat 64 (itemBytes before) ∧
      SourceAtPath p ir stmt path := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement stmt := point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := statement_of_occurs static lookup atPath
  obtain ⟨rootMember, trailing, shape⟩ := statement_root_all run
  obtain ⟨parent, parentInImage, parentResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ rootMember)
  have sameKey : resolvedKey current = resolvedKey parent := by
    change Simulation.Statements.resolvedKey current = Simulation.Statements.resolvedKey parent
    rw [resolveNode_key parentResolved]
    simp only [Simulation.Statements.resolvedKey, Simulation.Statements.nodeKey, toS3Node, rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.2.1, point]
  have parentEq := node_unique static currentMember parentInImage sameKey
  have gathered : gatherLabels (before ++ .label (labelAt fresh) :: (trailing++after)) 0 {} =
      .ok (stream.labels, stream.endByte) := by
    simpa only [items, shape, List.reverse_nil, List.nil_append, List.cons_append, List.append_assoc] using stream.gathered
  have located : stream.labels.get? (labelAt fresh) = some (itemBytes before) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?] using
      gatherLabels_mark before (trailing++after) (labelAt fresh) stream.labels stream.endByte gathered
  have parentStart : parent.code.startByte = itemBytes before :=
    Option.some.inj ((resolveNode_start parentResolved).symm.trans located)
  rw [parentEq, parentStart] at pc
  exact ⟨stream, ctx, source.path, exits, continuation, fresh, output, before, after,
    context, run, items, included, pc, fn, lookup, source, sourceMember, rfl, point, matching⟩


#print axioms statement_entry
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
