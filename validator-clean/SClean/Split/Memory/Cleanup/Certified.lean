import SClean.Split.Memory.Cleanup.AdditionalFacts
import SClean.Split.Memory.Cleanup.FormFacts
import SClean.Split.Memory.Cleanup.LoadModeTrace
import SClean.SourceDataRows
import SClean.TargetDataRows
import SClean.TargetDemandComplete
import SClean.BorrowedReadComplete
import SClean.InstructionRows
import SClean.LinkRows
import SClean.TargetLinkForms
import SClean.TableDomain

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] A local certificate packages facts about one actual frozen block.
It contains no concrete-machine equality and is discharged solely by the
existing kernel checks and the supplementary bounded checks in this lane.
-- @ref LLP 0002.003#34-producers — expose checked block facts for actual value execution.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] BlockData.blocks TargetDemand.proposal Demand.proposal

structure Certified (number : Nat) (block : BlockData.Block) (rows : Array TargetDemand.Row) : Prop where
  bound : number < 901
  found : BlockData.blocks[number]? = some block
  demands : TargetDemand.proposal[number]? = some rows
  tables : Tables.check block = true
  flow : FlowSound.Valid block
  target : TargetDemand.check number = true
  borrowed : BorrowedReadCheck.check number = true
  metadata : blockMetadata block = true
  loads : LoadMode.check number = true

theorem certified (number : Nat) (bound : number < 901) :
    ∃ block rows, Certified number block rows := by
  have blockBound : number < BlockData.blocks.size := by rw [BlockCount.count]; exact bound
  let block := BlockData.blocks[number]
  have found : BlockData.blocks[number]? = some block := Array.getElem?_eq_getElem blockBound
  have target := TargetDemandComplete.checked number bound
  have demandExists : ∃ rows, TargetDemand.proposal[number]? = some rows := by
    cases lookup : TargetDemand.proposal[number]? with
    | none =>
      unfold TargetDemand.check at target
      rw [found,lookup] at target
      contradiction
    | some rows => exact ⟨rows,rfl⟩
  obtain ⟨rows,demands⟩ := demandExists
  have extra := additional_facts number bound block found
  have table : Tables.check block = true := by exact CertificateSound.values number bound
  have flow : FlowSound.Valid block := FlowSound.valid block (CertificateSound.flow number bound)
  refine ⟨block,rows,?_⟩
  constructor
  · exact bound
  · exact found
  · exact demands
  · exact table
  · exact flow
  · exact target
  · exact BorrowedReadComplete.checked number bound
  · exact extra.1
  · exact extra.2


variable {number : Nat} {block : BlockData.Block} {rows : Array TargetDemand.Row}

theorem Certified.shape (facts : Certified number block rows) : Symbolic.shape block = true :=
  (BlockShapeSound.values block facts.tables).1

theorem Certified.sizes (facts : Certified number block rows) :
    block.source.size = block.stop-block.start ∧ block.target.size = block.source.size ∧
      block.afters.size = block.source.size ∧ rows.size = block.source.size :=
  ⟨(BlockShapeSound.sizes block facts.shape).1,(BlockShapeSound.sizes block facts.shape).2.1,
    (BlockShapeSound.sizes block facts.shape).2.2,
    (TargetDemandSound.entry number block rows facts.found facts.demands facts.target).1⟩

theorem Certified.row (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    block.source[offset] = Position.source (block.start+offset) ∧
      block.target[offset]?.getD none = (if Position.kept (block.start+offset) then
        some (Position.target (Position.point (block.start+offset))) else none) :=
  BlockShapeSound.row block facts.shape offset bound

theorem Certified.bounds (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    (Demand.frame block.context).entry ≤ block.start+offset ∧
      block.start+offset < (Demand.frame block.context).stop ∧ block.start+offset < 8985 :=
  BlockShapeSound.in_code block facts.shape facts.flow offset bound

theorem Certified.source (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    (Demand.rowAt block.context (block.start+offset)).context = block.context ∧
      (Demand.rowAt block.context (block.start+offset)).index = block.start+offset ∧
      Demand.rowCheck (Demand.rowAt block.context (block.start+offset)) block.source[offset] = true := by
  have bounds := facts.bounds offset bound
  have actual := SourceRows.row block.context (block.start+offset) facts.flow.context bounds.1 bounds.2.1
  rw [←(facts.row offset bound).1] at actual
  exact actual

theorem Certified.sourceOut (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    (Demand.rowAt block.context (block.start+offset)).out = block.afters[offset]?.getD [] := by
  have demand := facts.flow.demand
  simp only [Demand.blockDemandCheck,Bool.and_eq_true,decide_eq_true_eq] at demand
  have checked := Array.all_eq_true.mp demand.2 offset (by simpa only [Array.size_range] using bound)
  simpa only [Array.getElem_range,decide_eq_true_eq] using checked

theorem Certified.boundaries (facts : Certified number block rows) :
    (Demand.rowAt block.context block.start).live = block.live ∧
      (Demand.rowAt block.context (block.stop-1)).out = block.out := by
  have demand := facts.flow.demand
  simp only [Demand.blockDemandCheck,Bool.and_eq_true,decide_eq_true_eq] at demand
  exact demand.1

theorem Certified.targetRow (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    let row := rows[offset]?.getD default
    row.live.all (Tables.keys block).contains = true ∧ row.out.all (Tables.keys block).contains = true ∧
    TargetDemand.rowCheck (Demand.rowAt block.context (block.start+offset))
      (if offset+1 < block.source.size then (rows[offset+1]?.getD default).live else block.out)
      row (block.target[offset]?.getD none) = true := by
  have within : offset < rows.size := by rw [facts.sizes.2.2.2]; exact bound
  have checked := TargetDemandSound.row number block rows facts.found facts.demands facts.target offset within
  simpa only [Array.getElem?_eq_getElem within,Option.getD_some,facts.sizes.2.2.2] using checked

theorem Certified.data (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    (Demand.rowAt block.context (block.start+offset)).out.all DataDemand.data = true ∧
      (rows[offset]?.getD default).out.all DataDemand.data = true := by
  have bounds := facts.bounds offset bound
  have left := SourceDataRows.checked block.context (block.start+offset) facts.flow.context bounds.1 bounds.2.1
  have within : offset < rows.size := by rw [facts.sizes.2.2.2]; exact bound
  have right := TargetDataRows.checked number facts.bound rows facts.demands offset within
  exact ⟨left.2,by simpa only [Array.getElem?_eq_getElem within,Option.getD_some] using right.2⟩

theorem Certified.links (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    Links.rowCheck (Links.atRow block.context (block.start+offset)) (Demand.rowAt block.context (block.start+offset)) = true ∧
      Links.forms (block.start+offset) = true := by
  have bounds := facts.bounds offset bound
  exact ⟨LinkRows.checked _ _ facts.flow.context bounds.1 bounds.2.1,
    LinkRows.forms _ _ facts.flow.context bounds.1 bounds.2.1⟩

#print axioms certified
#print axioms Certified.targetRow
end SClean.Split.Memory.Cleanup
