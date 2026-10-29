import SClean.Split.Values.Terminal
import SClean.Split.Values.BlockEntries

/-!
[inferred] A completed checked block hands equal live boundary values to the
next actual certified block. Pool-read entry bounds come from the incoming
source guard, rather than an arbitrary boundary-pair assumption.
-- @ref LLP 0002.003#34-producers — compose live-only block interpretations along real source graph edges.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] BlockData.blocks TargetDemand.proposal Demand.proposal

theorem next_block_cursor (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (done : RowDone run source target cursor) (last : cursor.offset+1 = cursor.block.source.size)
    (control : GraphStep (BitVec.ofNat 64 run.base) run.a.imageBase cursor.sourceRow cursor.sourceAfter.machine cursor.targetAfter.machine) :
    Nonempty (Cursor run cursor.sourceAfter cursor.targetAfter) := by
  have size := cursor.certificate.sizes.1
  have nonempty := cursor.certificate.flow.nonempty
  have index : cursor.block.start+cursor.offset = cursor.block.stop-1 := by omega
  have atLast : cursor.sourceRow = Demand.rowAt cursor.block.context (cursor.block.stop-1) := by
    change Demand.rowAt cursor.block.context (cursor.block.start+cursor.offset) = _
    rw [index]
  obtain ⟨successor,member,sourcePC,targetPC⟩ := control
  have lastMember : successor ∈ (Demand.rowAt cursor.block.context (cursor.block.stop-1)).successors := by
    rw [←atLast]
    exact member
  obtain ⟨number,block,rows,facts,contextEq,startEq⟩ := certified_start successor.1 successor.2
    (cursor.certificate.flow.edges successor lastMember)
  have shape := cursor.certificate.row cursor.offset cursor.bound
  have pair := machine_step run source target cursor.block.context (cursor.block.start+cursor.offset) cursor.machine cursor.sourceRow cursor.instruction cursor.next
    (cursor.certificate.bounds cursor.offset cursor.bound).2.2 shape.1.symm shape.2 done.memory
    (by simpa only [Cursor.sourceAfter,Cursor.targetAfter,optional_machine,Word.exec] using done.origins) successor member
    (by simpa only [Cursor.sourceAfter,Word.exec] using sourcePC)
    (by simpa only [Cursor.targetAfter,optional_machine] using targetPC)
  have output := block_output run source target cursor done last
  have sourceValid := DemandSound.valid cursor.sourceRow cursor.instruction (cursor.certificate.source cursor.offset cursor.bound).2.2
  have subset := (sourceValid.edges successor member).2
  have sourceOut : cursor.sourceRow.out = cursor.block.out := by rw [atLast]; exact cursor.certificate.boundaries.2
  have blockSize := facts.sizes.1
  have blockNonempty := facts.flow.nonempty
  have within : 0 < block.source.size := by omega
  have bounds := facts.bounds 0 within
  have liveData := (SourceDataRows.checked block.context (block.start+0) facts.flow.context bounds.1 bounds.2.1).1
  have equal (q : Nat) (present : q ∈ block.live) (allowed : valid q = true) :
      view run.a.frames cursor.sourceAfter.machine q = view run.a.frames cursor.targetAfter.machine q := by
    have rowPresent : q ∈ (Demand.rowAt successor.1 successor.2).live := by
      rw [←contextEq,←startEq,facts.boundaries.1]
      exact present
    have oldPresent := subset q rowPresent
    rw [sourceOut] at oldPresent
    have ordinary : q ≠ 30 := DataDemand.no_lr q (List.all_eq_true.mp liveData q (by simpa only [Nat.add_zero,facts.boundaries.1] using present))
    exact output q oldPresent ordinary allowed
  have initial := meaning_initial run.a.frames (sourcePool run.base) (targetPool run.a)
    cursor.sourceAfter.machine cursor.targetAfter.machine block.live
    (Demand.rowAt block.context (block.start+0)).live (rows[0]?.getD default).live equal pair.stack
  have meaning := meaning_reify run.a.frames (sourcePool run.base) (targetPool run.a) (Tables.keys block)
    (Demand.rowAt block.context (block.start+0)).live (rows[0]?.getD default).live (Symbolic.initial block.live)
    cursor.sourceAfter.machine cursor.targetAfter.machine initial
    (fun q present => TableDomain.live block q (by simpa only [Nat.add_zero,facts.boundaries.1] using present))
    (fun q present => List.contains_iff_mem.mp (List.all_eq_true.mp (facts.targetRow 0 within).1 q present))
    (TableDomain.scalar block 33 (by simp))
  have guard : block.start = 4991 → (cursor.sourceAfter.machine.x 9).toNat < 309 := by
    intro pool
    have nextIndex : successor.2 = 4991 := startEq.symm.trans pool
    have incoming := incoming_guard cursor.block cursor.certificate.metadata successor lastMember nextIndex
    apply guarded_successor run source target cursor incoming.1 incoming.2.1 last
    simpa only [nextIndex] using sourcePC
  refine ⟨{
    number := number,block := block,rows := rows,certificate := facts,offset := 0,bound := within,
    before := Tables.reify (Tables.keys block) (Symbolic.initial block.live),tableRun := rfl,
    blockSource := cursor.sourceAfter,blockPC := ?_,blockExecution := rfl,guard := guard,machine := ?_,meaning := meaning }⟩
  · rw [startEq]
    exact pair.sourcePC
  · simpa only [contextEq,startEq,Nat.add_zero] using pair

#print axioms next_block_cursor
end SClean.Split.Values
