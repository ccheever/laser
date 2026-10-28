import SClean.Split.Control.Row
import SClean.BlockCount

/-!
[inferred] Checked graph starts provide fresh block cursors. Resetting the
symbolic environment uses exactly the block's demanded equality and equal SP.
-- @ref LLP 0002.003#34-producers — reset the finite table interpretation at checked block boundaries.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal Links.proposal

theorem cursor_at (context index : Nat) (starts : Flow.starts context index = true) :
    ∃ cursor : Cursor, cursor.block.context = context ∧ cursor.index = index ∧ cursor.offset = 0 ∧
      cursor.before = Tables.reify (Tables.keys cursor.block) (Symbolic.initial cursor.block.live) := by
  obtain ⟨block,member,coordinates⟩ := FlowSound.starts context index starts
  obtain ⟨blockIndex,found⟩ := Array.mem_iff_getElem?.mp member
  have foundData := Array.getElem?_eq_some_iff.mp found
  have blockBound : blockIndex < 901 := by rw [←BlockCount.count]; exact foundData.1
  have flowChecked := CertificateSound.flow blockIndex blockBound
  have valuesChecked := CertificateSound.values blockIndex blockBound
  rw [foundData.2] at flowChecked valuesChecked
  have flow := FlowSound.valid block flowChecked
  have shape := (BlockShapeSound.values block valuesChecked).1
  have sizes := (BlockShapeSound.sizes block shape).1
  have positive : 0 < block.source.size := by have := flow.nonempty; omega
  have demandChecked := TargetDemandComplete.checked blockIndex blockBound
  obtain ⟨demands,demandsFound⟩ : ∃ demands, TargetDemand.proposal[blockIndex]? = some demands := by
    cases actual : TargetDemand.proposal[blockIndex]? with
    | none => unfold TargetDemand.check at demandChecked; rw [found,actual] at demandChecked; contradiction
    | some demands => exact ⟨demands,rfl⟩
  let cursor : Cursor := ⟨blockIndex,blockBound,block,found,demands,demandsFound,0,positive,
    Tables.reify (Tables.keys block) (Symbolic.initial block.live),rfl⟩
  exact ⟨cursor,coordinates.1,by change block.start+0 = index; omega,rfl,rfl⟩

theorem Cursor.entry_meaning (cursor : Cursor) (zero : cursor.offset = 0)
    (initial : cursor.before = Tables.reify (Tables.keys cursor.block) (Symbolic.initial cursor.block.live))
    (run : Run) (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (heap : Heap run sources target) (live : Live run cursor.block.live sources target) :
    Meaning run cursor.row.live cursor.targetRow.live (Tables.interpret cursor.before) sources target := by
  rw [initial]
  apply meaning_reify run _ _ (Symbolic.initial cursor.block.live) sources target (Tables.keys cursor.block)
  · intro q member
    have same : cursor.row.live = cursor.block.live := by
      change (Demand.rowAt cursor.block.context (cursor.block.start+cursor.offset)).live = _
      rw [zero,Nat.add_zero,cursor.block_live]
    rw [same] at member
    exact TableDomain.live cursor.block q member
  · intro q member
    have entry := TargetDemandSound.entry cursor.blockIndex cursor.block cursor.demands cursor.blockFound cursor.demandsFound
      (TargetDemandComplete.checked cursor.blockIndex cursor.blockBound)
    have actual : q ∈ (cursor.demands[0]?.getD default).live := by
      simpa only [Cursor.targetRow,zero] using member
    exact TableDomain.live cursor.block q (entry.2 q actual)
  · exact TableDomain.scalar cursor.block 33 (Or.inr (Or.inr rfl))
  · exact meaning_initial run cursor.block _ _ sources target live heap.stack

def Active (run : Run) (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State) : Prop :=
  ∃ cursor, RowInvariant run cursor sources target

theorem initial_active (run : Run) : Active run (reference run) run.target := by
  have starts : Flow.starts 0 0 = true := by
    have checked := FlowFacts00.initial
    simp only [Flow.initial,Bool.and_eq_true] at checked
    exact checked.1
  obtain ⟨cursor,context,index,zero,initial⟩ := cursor_at 0 0 starts
  refine ⟨cursor,initial_heap run,?_,?_,cursor.entry_meaning zero initial run _ _ (initial_heap run) (initial_live run _)⟩
  · rw [index]; exact initial_pcs run
  · rw [context,index]; exact initial_origins run

#print axioms initial_active
end SClean.Split.Control
