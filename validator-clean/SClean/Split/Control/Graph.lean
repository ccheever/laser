import SClean.Split.Control.GraphFacts

/-!
[inferred] Every concrete row either returns to the host or transfers the
full control invariant to an actual checked successor. Internal rows retain
the same table execution; block edges restart from demanded-value equality.
-- @ref LLP 0002.003#34-producers — close graph traversal over actual branch-selected successor coordinates.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal Links.proposal
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem graph_advance (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (after : Tables.State)
    (prefixChecked : (cursor.block.source.zipIdx.toList.take (cursor.offset+1)).foldlM (TableFold.rowStep cursor.block)
      (Tables.reify (Tables.keys cursor.block) (Symbolic.initial cursor.block.live)) = some after)
    (result : RowResult run cursor sources target after) :
    Active run (nextSources cursor sources) (nextTarget cursor target) ∨
      Finished run (nextSources cursor sources) (nextTarget cursor target) := by
  rcases result.outcome with routed | finished
  · left
    obtain ⟨next,member,pcs⟩ := routed
    have origins := invariant.origins.edge cursor.row (Position.source cursor.index) _ _ cursor.links result.origins
      (by rw [cursor.coordinates.2]) next member
    have edge := cursor.source_valid.edges next member
    by_cases inside : cursor.offset+1 < cursor.block.source.size
    · have nextEq := cursor.internal_successor inside next member
      let following := cursor.next inside after prefixChecked
      have context : following.block.context = next.1 := by rw [nextEq]; rfl
      have index : following.index = next.2 := by
        rw [nextEq]
        change cursor.block.start+(cursor.offset+1) = (cursor.block.start+cursor.offset)+1
        omega
      refine ⟨following,result.heap,?_,?_,?_⟩
      · rw [index]; exact pcs
      · rw [context,index]; exact origins
      · apply meaning_restrict run cursor.row.out cursor.targetRow.out following.row.live following.targetRow.live
          (Tables.interpret after) _ _ result.meaning
        · intro q live
          apply edge.2 q
          change q ∈ (Demand.rowAt next.1 next.2).live
          simpa only [Cursor.row,context,index] using live
        · intro q live
          rw [cursor.target_out_next]
          change q ∈ (if cursor.offset+1 < cursor.demands.size then
            (cursor.demands[cursor.offset+1]?.getD default).live else cursor.block.out)
          rw [if_pos (by rw [cursor.demand_size]; exact inside)]
          exact live
    · have last : cursor.offset+1 = cursor.block.source.size := by have := cursor.within; omega
      have start : Flow.starts next.1 next.2 = true := by
        apply cursor.flow.edges next
        change next ∈ (Demand.rowAt cursor.block.context (cursor.block.stop-1)).successors
        simpa only [Cursor.row,cursor.last_index last] using member
      obtain ⟨following,context,index,zero,initial⟩ := cursor_at next.1 next.2 start
      have live := cursor.output_live last run _ _ after result.meaning (cursor.final_check last after prefixChecked)
      have nextLive : Live run following.block.live (nextSources cursor sources) (nextTarget cursor target) := by
        intro placement q present allowed
        apply live placement q ?_ allowed
        rw [←cursor.last_out last]
        apply edge.2 q
        have blockLive := following.block_live
        rw [context] at blockLive
        have startEq : following.block.start = next.2 := by
          have idx : following.index = following.block.start := by
            change following.block.start+following.offset = following.block.start
            rw [zero,Nat.add_zero]
          exact idx.symm.trans index
        rw [startEq] at blockLive
        rw [blockLive]
        exact present
      refine ⟨following,result.heap,?_,?_,following.entry_meaning zero initial run _ _ result.heap nextLive⟩
      · rw [index]; exact pcs
      · rw [context,index]; exact origins
  · exact Or.inr finished

#print axioms graph_advance
end SClean.Split.Control
