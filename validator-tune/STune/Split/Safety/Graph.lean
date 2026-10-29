import STune.Split.Safety.Boundary
import STune.Split.Safety.ControlAlgebra

/-! [inferred] Follow the closed clean traversal's actual contextual edges.
Interior rows retain the exact replay prefix; boundaries restart from its
proved incoming values. No tuned row is a premise of this traversal lemma.
-- @ref LLP 0002.003#34-producers — compose local safety support through actual calls, loops and returns.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks SClean.Links.proposal
  SClean.Position.source SClean.Position.target SClean.Position.point SClean.Position.kept
  Certificate.source Certificate.target Certificate.point Certificate.kept

def JointActive (run : Run) (old : SClean.Split.Run)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source target : FragmentV1Machine.State) : Prop :=
  ∃ cursor : Cursor, ∃ before : Replay.State,
    SClean.Split.Control.RowInvariant old cursor sources source ∧ Active run cursor before source target

theorem next_stack (cursor : Cursor) (source target : FragmentV1Machine.State)
    (stack : source.machine.sp = target.machine.sp) :
    (sourceStep cursor source).machine.sp = (targetStep cursor target).machine.sp :=
  (source_stack cursor.index cursor.bounds.2.2 source).trans
    (stack.trans (target_stack cursor.index cursor.bounds.2.2 target).symm)

theorem successor_demands (cursor following : Cursor)
    (member : (following.block.context,following.index) ∈ cursor.row.successors) :
    (∀ q ∈ following.demand.sourceLive, q ∈ cursor.demand.sourceOut) ∧
    (∀ q ∈ following.demand.targetLive, q ∈ cursor.demand.targetOut) ∧
    (∀ q ∈ following.demand.memoryLive, q ∈ cursor.demand.memoryOut) := by
  have facts := cursor.facts
  have edge := facts.edges (following.block.context,following.index) member
  rw [cursor.coordinates.1,cursor.coordinates.2] at edge
  exact edge

theorem active_inside (run : Run) (old : SClean.Split.Run) (sameInput : old.a = run.a)
    (cursor : Cursor) (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State)
    (source target : FragmentV1Machine.State) (before after : Replay.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (active : Active run cursor before source target) (result : RowResult run cursor after source target)
    (reached : Replay.prefixRun cursor.block (cursor.offset+1) = some after)
    (following : Cursor) (sameBlock : following.block = cursor.block) (sameOffset : following.offset = cursor.offset+1)
    (member : (following.block.context,following.index) ∈ cursor.row.successors)
    (pcs : SClean.Split.Control.PCs old following.index (SClean.Split.Control.nextSources cursor sources)
      (SClean.Split.Control.nextTarget cursor source)) :
    Active run following after (sourceStep cursor source) (targetStep cursor target) := by
  have demands := successor_demands cursor following member
  obtain ⟨environment,left,right,bases⟩ := result.values
  refine ⟨?_,?_,?_,?_,?_,?_⟩
  · rw [sameBlock,sameOffset]
    exact reached
  · trace "inside values"
    exact ⟨environment,meaning_restrict _ _ _ _ _ _ left demands.1,
      meaning_restrict _ _ _ _ _ _ right demands.2.1,bases⟩
  · trace "inside heap"
    exact heap_restrict run _ _ _ _ result.heap demands.2.2
  · trace "inside origins"
    exact origins_edge run old cursor sources source (targetStep cursor target) invariant result.origins
      (following.block.context,following.index) member
  · trace "inside pc"
    apply result.pc (following.block.context,following.index) member following.bounds.2.2
    rw [←sameInput]
    exact pcs.2
  · exact next_stack cursor source target active.stack

theorem active_boundary (run : Run) (old : SClean.Split.Run) (sameInput : old.a = run.a)
    (cursor : Cursor) (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State)
    (source target : FragmentV1Machine.State) (before after : Replay.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (active : Active run cursor before source target) (result : RowResult run cursor after source target)
    (reached : Replay.prefixRun cursor.block (cursor.offset+1) = some after)
    (last : cursor.offset+1 = cursor.block.source.size)
    (following : Cursor) (zero : following.offset = 0)
    (member : (following.block.context,following.index) ∈ cursor.row.successors)
    (pcs : SClean.Split.Control.PCs old following.index (SClean.Split.Control.nextSources cursor sources)
      (SClean.Split.Control.nextTarget cursor source)) :
    Active run following (Replay.reify (Replay.initial following.block)) (sourceStep cursor source) (targetStep cursor target) := by
  have demands := successor_demands cursor following member
  obtain ⟨environment,left,right,bases⟩ := result.values
  have incoming := boundary_incoming cursor following zero last after reached member
  have stack := next_stack cursor source target active.stack
  have start := incoming_start run following zero _ _ (Replay.interpret after) environment _ _ left right demands.1 demands.2.1 stack incoming
  refine ⟨?_,entry_values run following zero _ _ start,
    heap_restrict run _ _ _ _ result.heap demands.2.2,
    origins_edge run old cursor sources source (targetStep cursor target) invariant result.origins
      (following.block.context,following.index) member,
    result.pc (following.block.context,following.index) member following.bounds.2.2 ?_,stack⟩
  · rw [zero]
    rfl
  · rw [←sameInput]
    exact pcs.2

theorem graph_advance (run : Run) (old : SClean.Split.Run) (sameInput : old.a = run.a)
    (cursor : Cursor) (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State)
    (source target : FragmentV1Machine.State) (before after : Replay.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (active : Active run cursor before source target)
    (oldAfter : SClean.Tables.State)
    (oldReached : (cursor.block.source.zipIdx.toList.take (cursor.offset+1)).foldlM (SClean.TableFold.rowStep cursor.block)
      (SClean.Tables.reify (SClean.Tables.keys cursor.block) (SClean.Symbolic.initial cursor.block.live)) = some oldAfter)
    (oldResult : SClean.Split.Control.RowResult old cursor sources source oldAfter)
    (reached : Replay.prefixRun cursor.block (cursor.offset+1) = some after)
    (result : RowResult run cursor after source target) :
    JointActive run old (SClean.Split.Control.nextSources cursor sources) (sourceStep cursor source) (targetStep cursor target) ∨
      SClean.Split.Control.Finished old (SClean.Split.Control.nextSources cursor sources) (sourceStep cursor source) := by
  rcases oldResult.outcome with routed | finished
  · left
    obtain ⟨next,member,pcs⟩ := routed
    have origins := invariant.origins.edge cursor.row (SClean.Position.source cursor.index) _ _ cursor.links oldResult.origins
      (by rw [cursor.coordinates.2]) next member
    have edge := cursor.source_valid.edges next member
    by_cases inside : cursor.offset+1 < cursor.block.source.size
    · have nextEq := cursor.internal_successor inside next member
      let following := cursor.next inside oldAfter oldReached
      have context : following.block.context = next.1 := by rw [nextEq]; rfl
      have index : following.index = next.2 := by
        rw [nextEq]
        change cursor.block.start+(cursor.offset+1) = (cursor.block.start+cursor.offset)+1
        omega
      have nextMember : (following.block.context,following.index) ∈ cursor.row.successors := by rw [context,index]; exact member
      have nextPC : SClean.Split.Control.PCs old following.index (SClean.Split.Control.nextSources cursor sources)
          (SClean.Split.Control.nextTarget cursor source) := by rw [index]; exact pcs
      refine ⟨following,after,?_,active_inside run old sameInput cursor sources source target before after invariant active result reached
        following rfl rfl nextMember nextPC⟩
      refine ⟨oldResult.heap,nextPC,?_,?_⟩
      · rw [context,index]; exact origins
      · apply SClean.Split.Control.meaning_restrict old cursor.row.out cursor.targetRow.out following.row.live following.targetRow.live
          (SClean.Tables.interpret oldAfter) _ _ oldResult.meaning
        · intro q live
          apply edge.2 q
          change q ∈ (SClean.Demand.rowAt next.1 next.2).live
          simpa only [SClean.Split.Control.Cursor.row,context,index] using live
        · intro q live
          rw [cursor.target_out_next]
          change q ∈ (if cursor.offset+1 < cursor.demands.size then
            (cursor.demands[cursor.offset+1]?.getD default).live else cursor.block.out)
          rw [if_pos (by rw [cursor.demand_size]; exact inside)]
          exact live
    · have last : cursor.offset+1 = cursor.block.source.size := by have := cursor.within; omega
      have start : SClean.Flow.starts next.1 next.2 = true := by
        apply cursor.flow.edges next
        change next ∈ (SClean.Demand.rowAt cursor.block.context (cursor.block.stop-1)).successors
        simpa only [SClean.Split.Control.Cursor.row,cursor.last_index last] using member
      obtain ⟨following,context,index,zero,initial⟩ := SClean.Split.Control.cursor_at next.1 next.2 start
      have live := cursor.output_live last old _ _ oldAfter oldResult.meaning (cursor.final_check last oldAfter oldReached)
      have nextLive : SClean.Split.Control.Live old following.block.live (SClean.Split.Control.nextSources cursor sources)
          (SClean.Split.Control.nextTarget cursor source) := by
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
      have nextMember : (following.block.context,following.index) ∈ cursor.row.successors := by rw [context,index]; exact member
      have nextPC : SClean.Split.Control.PCs old following.index (SClean.Split.Control.nextSources cursor sources)
          (SClean.Split.Control.nextTarget cursor source) := by rw [index]; exact pcs
      refine ⟨following,Replay.reify (Replay.initial following.block),?_,
        active_boundary run old sameInput cursor sources source target before after invariant active result reached last following zero nextMember nextPC⟩
      refine ⟨oldResult.heap,nextPC,?_,following.entry_meaning zero initial old _ _ oldResult.heap nextLive⟩
      rw [context,index]
      exact origins
  · exact Or.inr finished

end STune.Split.Safety
