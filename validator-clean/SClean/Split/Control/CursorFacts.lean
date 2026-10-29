import SClean.Split.Control.Cursor

/-!
[inferred] Demand and finite-key facts for an actual checked cursor. These
connect reification and block resets to the live machine interpretation.
-- @ref LLP 0002.003#34-producers — derive finite-table semantic domains from the checked block and demand shapes.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal Links.proposal

theorem Cursor.source_out_after (cursor : Cursor) :
    cursor.row.out = cursor.block.afters[cursor.offset]?.getD [] := by
  have checked := cursor.flow.demand
  unfold Demand.blockDemandCheck at checked
  simp only [Bool.and_eq_true] at checked
  have fact := Array.all_eq_true.mp checked.2 cursor.offset (by simpa only [Array.size_range] using cursor.within)
  rw [Array.getElem_range] at fact
  exact of_decide_eq_true fact

theorem Cursor.source_out_keys (cursor : Cursor) : ∀ q ∈ cursor.row.out, q ∈ Tables.keys cursor.block := by
  intro q member
  have within : cursor.offset < cursor.block.afters.size := by
    rw [(BlockShapeSound.sizes cursor.block cursor.shape).2.2]
    exact cursor.within
  rw [cursor.source_out_after,Array.getElem?_eq_getElem within,Option.getD_some] at member
  exact TableDomain.after cursor.block cursor.block.afters[cursor.offset] (Array.getElem_mem within) q member

theorem Cursor.target_out_keys (cursor : Cursor) : ∀ q ∈ cursor.targetRow.out, q ∈ Tables.keys cursor.block := by
  have facts := TargetDemandSound.row cursor.blockIndex cursor.block cursor.demands cursor.blockFound cursor.demandsFound
    (TargetDemandComplete.checked cursor.blockIndex cursor.blockBound) cursor.offset cursor.target_within
  intro q member
  have actual : q ∈ (cursor.demands[cursor.offset]'cursor.target_within).out := by
    simpa only [Cursor.targetRow,Array.getElem?_eq_getElem cursor.target_within,Option.getD_some] using member
  exact List.contains_iff_mem.mp (List.all_eq_true.mp facts.2.1 q actual)

theorem Cursor.target_out_next (cursor : Cursor) : cursor.targetRow.out = cursor.nextDemand := by
  have checked := cursor.target_checked
  unfold TargetDemand.rowCheck at checked
  simp only [Bool.and_eq_true] at checked
  exact of_decide_eq_true checked.1.1.1

theorem Cursor.block_live (cursor : Cursor) : (Demand.rowAt cursor.block.context cursor.block.start).live = cursor.block.live := by
  have checked := cursor.flow.demand
  unfold Demand.blockDemandCheck at checked
  simp only [Bool.and_eq_true] at checked
  exact of_decide_eq_true checked.1.1

theorem Cursor.block_out (cursor : Cursor) : (Demand.rowAt cursor.block.context (cursor.block.stop-1)).out = cursor.block.out := by
  have checked := cursor.flow.demand
  unfold Demand.blockDemandCheck at checked
  simp only [Bool.and_eq_true] at checked
  exact of_decide_eq_true checked.1.2

theorem Cursor.last_index (cursor : Cursor) (last : cursor.offset+1 = cursor.block.source.size) :
    cursor.index = cursor.block.stop-1 := by
  have size := (BlockShapeSound.sizes cursor.block cursor.shape).1
  have nonempty := cursor.flow.nonempty
  change cursor.block.start+cursor.offset = cursor.block.stop-1
  omega

theorem Cursor.last_out (cursor : Cursor) (last : cursor.offset+1 = cursor.block.source.size) :
    cursor.row.out = cursor.block.out := by
  change (Demand.rowAt cursor.block.context cursor.index).out = cursor.block.out
  rw [cursor.last_index last]
  exact cursor.block_out

theorem Cursor.symbolic_step (cursor : Cursor) (after : Tables.State)
    (checked : TableFold.rowStep cursor.block cursor.before (cursor.block.source[cursor.offset]'cursor.within,cursor.offset) = some after) :
    ∃ result, Symbolic.step cursor.index cursor.row.out (Position.source cursor.index) (selected cursor.index)
      (Tables.interpret cursor.before) = some result ∧ after = Tables.reify (Tables.keys cursor.block) result := by
  unfold TableFold.rowStep at checked
  rw [cursor.source,cursor.target,←cursor.source_out_after] at checked
  change (Symbolic.step cursor.index cursor.row.out (Position.source cursor.index) (selected cursor.index)
    (Tables.interpret cursor.before)).bind (fun result => some (Tables.reify (Tables.keys cursor.block) result)) = some after at checked
  cases ran : Symbolic.step cursor.index cursor.row.out (Position.source cursor.index) (selected cursor.index)
      (Tables.interpret cursor.before) with
  | none => simp only [ran,Bind.bind,Option.bind] at checked; contradiction
  | some result =>
    simp only [ran,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
    exact ⟨result,rfl,checked.symm⟩

theorem Cursor.reify_meaning (cursor : Cursor) (run : Run) (values : Symbolic.Pair)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (meaning : Meaning run cursor.row.out cursor.targetRow.out values sources target) :
    Meaning run cursor.row.out cursor.targetRow.out (Tables.interpret (Tables.reify (Tables.keys cursor.block) values)) sources target :=
  meaning_reify run _ _ values sources target _ cursor.source_out_keys cursor.target_out_keys
    (TableDomain.scalar cursor.block 33 (Or.inr (Or.inr rfl))) meaning

#print axioms Cursor.symbolic_step
end SClean.Split.Control
