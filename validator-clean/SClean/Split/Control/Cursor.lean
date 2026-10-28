import SClean.TableStability
import SClean.TargetDemandComplete
import SClean.TargetDataRows
import SClean.SourceDataRows
import SClean.BorrowedReadComplete
import SClean.BorrowedReadTrace
import SClean.Split.Control.Invariant
import SClean.Split.Control.ControlShape
import SClean.LinkRows

/-!
[inferred] A cursor is an actual prefix of one checked table execution. All
per-row facts below come from the authoritative block/demand certificates.
-- @ref LLP 0002.003#34-producers — bind the graph invariant to exact checked table-prefix states.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal Links.proposal
attribute [local irreducible] Position.source Position.target Position.point Position.kept

structure Cursor where
  blockIndex : Nat
  blockBound : blockIndex < 901
  block : BlockData.Block
  blockFound : BlockData.blocks[blockIndex]? = some block
  demands : Array TargetDemand.Row
  demandsFound : TargetDemand.proposal[blockIndex]? = some demands
  offset : Nat
  within : offset < block.source.size
  before : Tables.State
  checkedPrefix : (block.source.zipIdx.toList.take offset).foldlM (TableFold.rowStep block)
    (Tables.reify (Tables.keys block) (Symbolic.initial block.live)) = some before

def Cursor.index (cursor : Cursor) : Nat := cursor.block.start+cursor.offset
def Cursor.row (cursor : Cursor) : Demand.Row := Demand.rowAt cursor.block.context cursor.index
def Cursor.targetRow (cursor : Cursor) : TargetDemand.Row := (cursor.demands[cursor.offset]?.getD default)
def Cursor.nextDemand (cursor : Cursor) : List Nat :=
  if cursor.offset+1 < cursor.demands.size then (cursor.demands[cursor.offset+1]?.getD default).live else cursor.block.out

theorem Cursor.values (cursor : Cursor) : Tables.check cursor.block = true := by
  have accepted := CertificateSound.values cursor.blockIndex cursor.blockBound
  have found := Array.getElem?_eq_some_iff.mp cursor.blockFound
  rw [found.2] at accepted
  exact accepted

theorem Cursor.flow_checked (cursor : Cursor) : Flow.check cursor.block = true := by
  have accepted := CertificateSound.flow cursor.blockIndex cursor.blockBound
  have found := Array.getElem?_eq_some_iff.mp cursor.blockFound
  rw [found.2] at accepted
  exact accepted

theorem Cursor.flow (cursor : Cursor) : FlowSound.Valid cursor.block :=
  FlowSound.valid cursor.block cursor.flow_checked

theorem Cursor.shape (cursor : Cursor) : Symbolic.shape cursor.block = true :=
  (BlockShapeSound.values cursor.block cursor.values).1

theorem Cursor.bounds (cursor : Cursor) :
    (Demand.frame cursor.block.context).entry ≤ cursor.index ∧
    cursor.index < (Demand.frame cursor.block.context).stop ∧ cursor.index < 8985 :=
  BlockShapeSound.in_code cursor.block cursor.shape cursor.flow cursor.offset cursor.within

theorem Cursor.source (cursor : Cursor) : cursor.block.source[cursor.offset]'cursor.within = Position.source cursor.index :=
  (BlockShapeSound.row cursor.block cursor.shape cursor.offset cursor.within).1

theorem Cursor.target (cursor : Cursor) : cursor.block.target[cursor.offset]?.getD none = selected cursor.index :=
  (BlockShapeSound.row cursor.block cursor.shape cursor.offset cursor.within).2

theorem Cursor.coordinates (cursor : Cursor) : cursor.row.context = cursor.block.context ∧ cursor.row.index = cursor.index := by
  have facts := SourceRows.row cursor.block.context cursor.index cursor.flow.context cursor.bounds.1 cursor.bounds.2.1
  exact ⟨facts.1,facts.2.1⟩

theorem Cursor.source_checked (cursor : Cursor) : Demand.rowCheck cursor.row (Position.source cursor.index) = true :=
  (SourceRows.row cursor.block.context cursor.index cursor.flow.context cursor.bounds.1 cursor.bounds.2.1).2.2

theorem Cursor.source_valid (cursor : Cursor) : DemandSound.Valid cursor.row (Position.source cursor.index) :=
  DemandSound.valid _ _ cursor.source_checked

theorem Cursor.demand_size (cursor : Cursor) : cursor.demands.size = cursor.block.source.size :=
  (TargetDemandSound.entry cursor.blockIndex cursor.block cursor.demands cursor.blockFound cursor.demandsFound
    (TargetDemandComplete.checked cursor.blockIndex cursor.blockBound)).1

theorem Cursor.target_within (cursor : Cursor) : cursor.offset < cursor.demands.size := by
  rw [cursor.demand_size]
  exact cursor.within

theorem Cursor.target_checked (cursor : Cursor) :
    TargetDemand.rowCheck cursor.row cursor.nextDemand cursor.targetRow (selected cursor.index) = true := by
  have facts := TargetDemandSound.row cursor.blockIndex cursor.block cursor.demands cursor.blockFound cursor.demandsFound
    (TargetDemandComplete.checked cursor.blockIndex cursor.blockBound) cursor.offset cursor.target_within
  simpa only [Cursor.row,Cursor.index,Cursor.targetRow,Cursor.nextDemand,cursor.target,Array.getElem?_eq_getElem cursor.target_within,Option.getD_some] using facts.2.2

theorem Cursor.source_data (cursor : Cursor) :
    cursor.row.live.all DataDemand.data = true ∧ cursor.row.out.all DataDemand.data = true :=
  SourceDataRows.checked cursor.block.context cursor.index cursor.flow.context cursor.bounds.1 cursor.bounds.2.1

theorem Cursor.target_data (cursor : Cursor) :
    cursor.targetRow.live.all DataDemand.data = true ∧ cursor.targetRow.out.all DataDemand.data = true := by
  have facts := TargetDataRows.checked cursor.blockIndex cursor.blockBound cursor.demands cursor.demandsFound cursor.offset cursor.target_within
  simpa only [Cursor.targetRow,Array.getElem?_eq_getElem cursor.target_within,Option.getD_some] using facts

theorem Cursor.links (cursor : Cursor) : Links.rowCheck (Links.atRow cursor.block.context cursor.index) cursor.row = true :=
  LinkRows.checked cursor.block.context cursor.index cursor.flow.context cursor.bounds.1 cursor.bounds.2.1

theorem Cursor.link_forms (cursor : Cursor) : Links.forms cursor.index = true :=
  LinkRows.forms cursor.block.context cursor.index cursor.flow.context cursor.bounds.1 cursor.bounds.2.1

theorem Cursor.row_split (cursor : Cursor) :
    cursor.block.source.zipIdx.toList = cursor.block.source.zipIdx.toList.take cursor.offset ++
      (cursor.block.source[cursor.offset]'cursor.within,cursor.offset)::cursor.block.source.zipIdx.toList.drop (cursor.offset+1) := by
  have bound : cursor.offset < cursor.block.source.zipIdx.toList.length := by
    simpa only [Array.length_toList,Array.size_zipIdx] using cursor.within
  have same : cursor.block.source.zipIdx.toList[cursor.offset] = (cursor.block.source[cursor.offset]'cursor.within,cursor.offset) := by
    simp only [Array.getElem_toList,Array.getElem_zipIdx,Nat.zero_add]
  have split := List.take_append_drop cursor.offset cursor.block.source.zipIdx.toList
  rw [List.drop_eq_getElem_cons bound,same] at split
  exact split.symm

theorem Cursor.borrowed (cursor : Cursor) :
    BorrowedReadCheck.row (Position.source cursor.index) (selected cursor.index)
      cursor.targetRow.out (Tables.interpret cursor.before) = true := by
  have fact := BorrowedReadTrace.checked_prefix cursor.blockIndex cursor.block cursor.demands cursor.blockFound cursor.demandsFound
    (BorrowedReadComplete.checked cursor.blockIndex cursor.blockBound) cursor.offset cursor.within
    (cursor.block.source.zipIdx.toList.take cursor.offset) (cursor.block.source.zipIdx.toList.drop (cursor.offset+1))
    cursor.row_split cursor.before cursor.checkedPrefix
  rw [cursor.source,cursor.target] at fact
  exact fact

theorem Cursor.stable (cursor : Cursor) : StepStability.Pair cursor.index (Tables.interpret cursor.before) := by
  have ordered := TableFold.ordered_zip cursor.block.source.toList 0
  have arrayOrdered : TableFold.Ordered 0 cursor.block.source.zipIdx.toList := by
    simpa only [Array.toList_zipIdx] using ordered
  have takeOrdered : TableFold.Ordered 0 (cursor.block.source.zipIdx.toList.take cursor.offset) := by
    have general : ∀ (rows : List TableFold.Row) (start length : Nat), TableFold.Ordered start rows →
        TableFold.Ordered start (rows.take length) := by
      intro rows
      induction rows with
      | nil => intro start length holds; simp only [List.take_nil]; trivial
      | cons row rest ih =>
        intro start length holds
        cases length with
        | zero => trivial
        | succ length => exact ⟨holds.1,ih (start+1) length holds.2⟩
    exact general _ _ _ arrayOrdered
  have stable := TableStability.fold cursor.block _ 0 _ cursor.before takeOrdered
    (by simpa only [Nat.add_zero] using TableStability.initial cursor.block) cursor.checkedPrefix
  have length : (cursor.block.source.zipIdx.toList.take cursor.offset).length = cursor.offset := by
    rw [List.length_take,Array.length_toList,Array.size_zipIdx,Nat.min_eq_left (Nat.le_of_lt cursor.within)]
  simpa only [Cursor.index,length,Nat.zero_add] using stable

theorem Cursor.step (cursor : Cursor) : ∃ after,
    TableFold.rowStep cursor.block cursor.before (cursor.block.source[cursor.offset]'cursor.within,cursor.offset) = some after ∧
    (cursor.block.source.zipIdx.toList.take (cursor.offset+1)).foldlM (TableFold.rowStep cursor.block)
      (Tables.reify (Tables.keys cursor.block) (Symbolic.initial cursor.block.live)) = some after := by
  obtain ⟨_shape,final,ran,_output⟩ := BlockShapeSound.values cursor.block cursor.values
  have whole : cursor.block.source.zipIdx.toList.foldlM (TableFold.rowStep cursor.block)
      (Tables.reify (Tables.keys cursor.block) (Symbolic.initial cursor.block.live)) = some final := by
    rw [Array.foldlM_toList]
    exact ran
  rw [cursor.row_split,List.foldlM_append,cursor.checkedPrefix] at whole
  dsimp only [Bind.bind,Option.bind] at whole
  cases first : TableFold.rowStep cursor.block cursor.before (cursor.block.source[cursor.offset]'cursor.within,cursor.offset) with
  | none => simp only [List.foldlM_cons,first,Bind.bind,Option.bind] at whole; contradiction
  | some after =>
    refine ⟨after,rfl,?_⟩
    have bound : cursor.offset < cursor.block.source.zipIdx.toList.length := by simpa only [Array.length_toList,Array.size_zipIdx] using cursor.within
    rw [List.take_succ_eq_append_getElem bound,List.foldlM_append,cursor.checkedPrefix]
    have same : cursor.block.source.zipIdx.toList[cursor.offset] = (cursor.block.source[cursor.offset]'cursor.within,cursor.offset) := by
      simp only [Array.getElem_toList,Array.getElem_zipIdx,Nat.zero_add]
    simp only [Bind.bind,Option.bind,same,List.foldlM_cons,first,List.foldlM_nil]
    rfl

#print axioms Cursor.borrowed
#print axioms Cursor.step
end SClean.Split.Control
