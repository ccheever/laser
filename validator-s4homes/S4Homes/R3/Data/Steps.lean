import S4Homes.R3.Data.Assignment
import S4Homes.R3.Data.Store

/-!
[observed] S3's source inversion and data-row assembly apply unchanged after
the configured execution leaves and complete-continuation interface.
-- @ref LLP 0002.003#34-producers — assemble the exact assignment, load and store cases.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Data
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem assign_step {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static p candidate image) (homes : HomeLaws) (expressions : ExpressionCorrect p image)
    {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (destination : Name) (expr : Expr) (rest : List Task)
    (todo : ir.todo = .stmt (.assign destination expr)::rest) (stepped : step p ir = .next next) :
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t := by
  obtain ⟨value, state, evaluated, written, nextEq⟩ := Simulation.Statements.assign_source p ir next rest destination expr
    (by simpa only [← todo] using stepped)
  obtain ⟨middle, node, member, function, point, segment, data, pc, source⟩ :=
    assignment_data static homes expressions related destination expr rest todo value state evaluated written
  obtain ⟨t, suffix, related⟩ := resume_data static (ir := {ir with state}) node member function
    (.assign destination expr) point (.assign ..) source rest todo data pc
  exact ⟨t, segment.trans suffix, by simpa only [nextEq] using related⟩

#print axioms assign_step
#print axioms load_step
#print axioms store_step
end Validator.Lower.FragmentV1.S4Homes.R3.Data
