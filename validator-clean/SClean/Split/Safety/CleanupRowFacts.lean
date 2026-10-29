import SClean.Split.Safety.CleanupTable

/-!
[inferred] Complete row facts and finite-table key containment used by the
local safety rules. Every fact is extracted from a checked frozen certificate.
-- @ref LLP 0002.003#34-producers — make source, target and link demands available at the same block row.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal Links.proposal
  Position.source Position.target Position.point Position.kept

def sourceDemand (context : CleanupBlock) (offset : Nat) := Demand.rowAt context.block.context (context.block.start+offset)
def targetDemand (context : CleanupBlock) (offset : Nat) := context.rows[offset]?.getD default
def nextTargetDemand (context : CleanupBlock) (offset : Nat) :=
  if offset+1 < context.rows.size then (context.rows[offset+1]?.getD default).live else context.block.out

theorem cleanup_demands (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    Demand.rowCheck (sourceDemand context offset) context.block.source[offset] = true ∧
      TargetDemand.rowCheck (sourceDemand context offset) (nextTargetDemand context offset) (targetDemand context offset)
        (context.block.target[offset]?.getD none) = true := by
  have bounds := BlockShapeSound.in_code context.block (cleanup_block_shape context) (cleanup_block_flow context) offset bound
  have source := (SourceRows.row context.block.context (context.block.start+offset) (cleanup_block_flow context).context bounds.1 bounds.2.1).2.2
  rw [←(cleanup_row context offset bound).1] at source
  have target := (cleanup_target_row context offset bound).2.2
  have within : offset < context.rows.size := by rw [cleanup_rows_size]; exact bound
  simpa only [sourceDemand,targetDemand,nextTargetDemand,Array.getElem?_eq_getElem within,Option.getD_some] using And.intro source target

theorem cleanup_data (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    (sourceDemand context offset).out.all DataDemand.data = true ∧ (targetDemand context offset).out.all DataDemand.data = true := by
  have bounds := BlockShapeSound.in_code context.block (cleanup_block_shape context) (cleanup_block_flow context) offset bound
  have source := (SourceDataRows.checked context.block.context (context.block.start+offset)
    (cleanup_block_flow context).context bounds.1 bounds.2.1).2
  have target := (TargetDataRows.checked context.number context.bound context.rows context.rowsFound offset
    (by rw [cleanup_rows_size]; exact bound)).2
  have within : offset < context.rows.size := by rw [cleanup_rows_size]; exact bound
  simpa only [sourceDemand,targetDemand,Array.getElem?_eq_getElem within,Option.getD_some] using And.intro source target

theorem cleanup_links (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    Links.rowCheck (Links.atRow context.block.context (context.block.start+offset)) (sourceDemand context offset) = true := by
  have bounds := BlockShapeSound.in_code context.block (cleanup_block_shape context) (cleanup_block_flow context) offset bound
  exact LinkRows.checked context.block.context (context.block.start+offset) (cleanup_block_flow context).context bounds.1 bounds.2.1

theorem cleanup_source_out (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    (sourceDemand context offset).out = context.block.afters[offset]?.getD [] := by
  have checked := (cleanup_block_flow context).demand
  simp only [Demand.blockDemandCheck,Bool.and_eq_true] at checked
  have row := Array.all_eq_true.mp checked.2 offset (by simpa only [Array.size_range] using bound)
  rw [Array.getElem_range] at row
  exact of_decide_eq_true row

theorem cleanup_small_key (block : BlockData.Block) (q : Nat) (bound : q < 34) : q ∈ Tables.keys block := by
  simp only [Tables.keys,List.mem_eraseDups,List.mem_append]
  have member : q ∈ List.range 34 := List.mem_range.mpr bound
  exact Or.inl (Or.inl (Or.inl (Or.inl (Or.inl member))))

theorem cleanup_after_key (block : BlockData.Block) (offset q : Nat) (member : q ∈ block.afters[offset]?.getD []) : q ∈ Tables.keys block := by
  have present : q ∈ block.afters.toList.flatten := by
    cases found : block.afters[offset]? with
    | none => rw [found] at member; contradiction
    | some values =>
      rw [found] at member
      exact List.mem_flatten.mpr ⟨values,(by simpa using (Array.mem_iff_getElem?.mpr ⟨offset,found⟩ : values ∈ block.afters)),member⟩
  simp only [Tables.keys,List.mem_eraseDups,List.mem_append]
  exact Or.inl (Or.inl (Or.inr present))

theorem cleanup_out_keys (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    (∀ q, q ∈ (sourceDemand context offset).out ∨ q = 33 → q ∈ Tables.keys context.block) ∧
      (∀ q, q ∈ (targetDemand context offset).out ∨ q = 33 → q ∈ Tables.keys context.block) := by
  have targetKeys := (cleanup_target_row context offset bound).2.1
  have within : offset < context.rows.size := by rw [cleanup_rows_size]; exact bound
  change (context.rows[offset]'within).out.all (Tables.keys context.block).contains = true at targetKeys
  constructor
  · intro q member
    rcases member with member | rfl
    · exact cleanup_after_key context.block offset q (cleanup_source_out context offset bound ▸ member)
    · exact cleanup_small_key context.block 33 (by decide)
  · intro q member
    rcases member with member | rfl
    · have actual : targetDemand context offset = context.rows[offset]'within := by
        simp only [targetDemand,Array.getElem?_eq_getElem within,Option.getD_some]
      rw [actual] at member
      exact List.contains_iff_mem.mp (List.all_eq_true.mp targetKeys q member)
    · exact cleanup_small_key context.block 33 (by decide)

theorem cleanup_block_of_member (block : BlockData.Block) (member : block ∈ BlockData.blocks) :
    ∃ context : CleanupBlock, context.block = block := by
  obtain ⟨number,within,same⟩ := Array.mem_iff_getElem.mp member
  have bound : number < 901 := by rwa [BlockCount.count] at within
  have found : BlockData.blocks[number]? = some block := by rw [Array.getElem?_eq_getElem within,same]
  have checked := TargetDemandComplete.checked number bound
  unfold TargetDemand.check at checked
  rw [found] at checked
  cases rowsFound : TargetDemand.proposal[number]? with
  | none => rw [rowsFound] at checked; contradiction
  | some rows => exact ⟨⟨number,bound,block,found,rows,rowsFound⟩,rfl⟩

theorem cleanup_block_start (context index : Nat) (starts : Flow.starts context index = true) :
    ∃ block : CleanupBlock, block.block.context = context ∧ block.block.start = index := by
  obtain ⟨block,member,sameContext,sameStart⟩ := FlowSound.starts context index starts
  obtain ⟨certificate,same⟩ := cleanup_block_of_member block member
  exact ⟨certificate,same ▸ sameContext,same ▸ sameStart⟩

end SClean.Split.Safety
