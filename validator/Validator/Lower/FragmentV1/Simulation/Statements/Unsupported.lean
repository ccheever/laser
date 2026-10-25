import Validator.Lower.FragmentV1.Simulation.Statements.StatementShape
import Validator.Lower.FragmentV1.Simulation.Statements.StatementExtraction
import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees
import Validator.Lower.FragmentV1.Simulation.Statements.ControlOccurrences

/-!
[inferred] A valid scalar lowering certificate cannot place execution at an
executable lane-memory statement. The contradiction comes from the actual
successful statement builder, rather than a new syntactic restriction.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reject executable lane memory outside the scalar lowering subset.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

inductive LaneStatement : Stmt → Prop where
  | load (destination buffer : Name) (offset : Expr) (check : Check) :
      LaneStatement (.loadLane destination buffer offset check)
  | store (buffer : Name) (offset value : Expr) (check : Check) :
      LaneStatement (.storeLane buffer offset value check)

theorem lane_statement_impossible {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) {stmt : Stmt} (lane : LaneStatement stmt)
    (rest : List Task) (todo : ir.todo = .stmt stmt::rest) : False := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement stmt := point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  have body := statement_body_run run
  cases lane <;> cases body

#print axioms lane_statement_impossible
end Validator.Lower.FragmentV1.Simulation.Statements
