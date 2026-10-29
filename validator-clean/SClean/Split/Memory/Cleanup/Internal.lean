import SClean.Split.Memory.Cleanup.Reify

/-!
[inferred] Internal block edges are the sequential coordinate, including a
removed source comparison proved untaken by the symbolic row. Every other
control transfer must terminate a block.
-- @ref LLP 0002.003#34-producers — advance table cursors only along checked internal graph edges.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.kept

theorem internal_successors (row : Demand.Row) (instruction : Instr) (context index : Nat)
    (coordinates : row.context = context ∧ row.index = index)
    (demand : DemandSound.Valid row instruction) (internal : Flow.internal index instruction = true) :
    (Demand.Row.successors row) = [(context,index+1)] := by
  rw [demand.successors]
  cases instruction <;> simp only [Flow.internal] at internal <;> try contradiction
  case compareBranch width nonzero register offset =>
    have removed : Position.kept index = false := by simpa only [Bool.not_eq_true'] using internal
    change ((if Position.kept row.index then [row.index+1,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4]
      else [row.index+1]).map (row.context,·)) = _
    rw [coordinates.1,coordinates.2,removed]
    rfl
  all_goals change [(row.context,row.index+1)] = [(context,index+1)]
  all_goals rw [coordinates.1,coordinates.2]

namespace Cursor
variable {run : Run} {source target : FragmentV1Machine.State}

theorem internal (cursor : Cursor run source target) (more : cursor.offset+1 < cursor.block.source.size) :
    Flow.internal cursor.index cursor.instruction = true := by
  have checked := cursor.certificate.flow.internal cursor.offset more
  simpa only [Array.getElem?_eq_getElem cursor.bound,Option.getD_some] using checked

theorem internal_successors (cursor : Cursor run source target) (more : cursor.offset+1 < cursor.block.source.size) :
    (Demand.Row.successors cursor.row) = [(cursor.block.context,cursor.index+1)] :=
  Cleanup.internal_successors cursor.row cursor.instruction cursor.block.context cursor.index
    ⟨(cursor.certificate.source cursor.offset cursor.bound).1,(cursor.certificate.source cursor.offset cursor.bound).2.1⟩
    (DemandSound.valid _ _ (cursor.certificate.source cursor.offset cursor.bound).2.2) (cursor.internal more)

#print axioms internal_successors
end Cursor
end SClean.Split.Memory.Cleanup
