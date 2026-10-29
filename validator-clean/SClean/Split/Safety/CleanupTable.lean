import SClean.Split.Safety.CleanupFacts

/-!
[inferred] An active row uses the exact reached of the checked finite table
run. Borrowed reads and freshness therefore refer to that same table state.
-- @ref LLP 0002.003#34-producers — connect actual safety induction states to checked symbolic prefixes.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal

def tableRows (block : BlockData.Block) : List TableFold.Row := block.source.zipIdx.toList
def tableInitial (block : BlockData.Block) : Tables.State := Tables.reify (Tables.keys block) (Symbolic.initial block.live)
def tablePrefix (block : BlockData.Block) (offset : Nat) : Option Tables.State :=
  ((tableRows block).take offset).foldlM (TableFold.rowStep block) (tableInitial block)

theorem table_row_get (block : BlockData.Block) (offset : Nat) (bound : offset < block.source.size) :
    (tableRows block)[offset]'(by simp [tableRows,bound]) = (block.source[offset],offset) := by
  simp only [tableRows,Array.toList_zipIdx,List.getElem_zipIdx,Array.getElem_toList,Nat.zero_add]

theorem table_row_split (block : BlockData.Block) (offset : Nat) (bound : offset < block.source.size) :
    tableRows block = (tableRows block).take offset ++ (block.source[offset],offset)::(tableRows block).drop (offset+1) := by
  have within : offset < (tableRows block).length := by simpa only [tableRows,Array.length_toList,Array.size_zipIdx] using bound
  have split := List.take_append_drop offset (tableRows block)
  rw [List.drop_eq_getElem_cons within,table_row_get block offset bound] at split
  exact split.symm

theorem cleanup_table_next (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before : Tables.State) (reached : tablePrefix context.block offset = some before) :
    ∃ after, TableFold.rowStep context.block before (context.block.source[offset],offset) = some after ∧
      tablePrefix context.block (offset+1) = some after := by
  obtain ⟨_,final,whole,_⟩ := BlockShapeSound.values context.block (cleanup_block_values context)
  have full : (tableRows context.block).foldlM (TableFold.rowStep context.block) (tableInitial context.block) = some final := by
    rw [tableRows,Array.foldlM_toList]
    exact whole
  rw [table_row_split context.block offset bound,List.foldlM_append] at full
  change (tablePrefix context.block offset >>= fun state =>
    ((context.block.source[offset],offset)::(tableRows context.block).drop (offset+1)).foldlM
      (TableFold.rowStep context.block) state) = some final at full
  rw [reached] at full
  cases first : TableFold.rowStep context.block before (context.block.source[offset],offset) with
  | none => simp only [Option.bind_some,List.foldlM_cons,first,Bind.bind,Option.bind] at full; contradiction
  | some after =>
    refine ⟨after,rfl,?_⟩
    unfold tablePrefix
    rw [List.take_succ,List.getElem?_eq_getElem (by simp [tableRows]; exact bound),table_row_get context.block offset bound]
    have previous := reached
    unfold tablePrefix at previous
    simp only [Option.toList_some,List.foldlM_append,previous,List.foldlM_cons,List.foldlM_nil,
      Bind.bind,Option.bind,first,Pure.pure]

theorem cleanup_table_step (block : BlockData.Block) (offset : Nat) (instruction : Arm64.Instr)
    (before after : Tables.State) (step : TableFold.rowStep block before (instruction,offset) = some after) :
    ∃ values, Symbolic.step (block.start+offset) (block.afters[offset]?.getD []) instruction
      (block.target[offset]?.getD none) (Tables.interpret before) = some values ∧
      after = Tables.reify (Tables.keys block) values := by
  unfold TableFold.rowStep at step
  cases result : Symbolic.step (block.start+offset) (block.afters[offset]?.getD []) instruction
      (block.target[offset]?.getD none) (Tables.interpret before) with
  | none => simp only [result,Bind.bind,Option.bind] at step; contradiction
  | some values =>
    simp only [result,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at step
    exact ⟨values,rfl,step.symm⟩

theorem ordered_take (rows : List TableFold.Row) (index count : Nat) (ordered : TableFold.Ordered index rows) :
    TableFold.Ordered index (rows.take count) := by
  induction count generalizing rows index with
  | zero => trivial
  | succ count ih => cases rows with
    | nil => trivial
    | cons row rest => exact ⟨ordered.1,ih rest (index+1) ordered.2⟩

theorem cleanup_prefix_stable (block : BlockData.Block) (offset : Nat) (bound : offset ≤ block.source.size)
    (before : Tables.State) (reached : tablePrefix block offset = some before) :
    StepStability.Pair (block.start+offset) (Tables.interpret before) := by
  have ordered : TableFold.Ordered 0 (tableRows block) := by
    simpa only [tableRows,Array.toList_zipIdx] using TableFold.ordered_zip block.source.toList 0
  have result := TableStability.fold block ((tableRows block).take offset) 0 (tableInitial block) before
    (ordered_take _ 0 offset ordered) (by simpa only [Nat.add_zero,tableInitial] using TableStability.initial block) reached
  have length : ((tableRows block).take offset).length = offset := by
    simp only [List.length_take,tableRows,Array.length_toList,Array.size_zipIdx,Nat.min_eq_left bound]
  simpa only [length,Nat.zero_add] using result

theorem cleanup_prefix_borrowed (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before : Tables.State) (reached : tablePrefix context.block offset = some before) :
    BorrowedReadCheck.row context.block.source[offset] (context.block.target[offset]?.getD none)
      (context.rows[offset]?.getD default).out (Tables.interpret before) = true := by
  exact BorrowedReadTrace.checked_prefix context.number context.block context.rows context.found context.rowsFound
    (BorrowedReadComplete.checked context.number context.bound) offset bound
    ((tableRows context.block).take offset) ((tableRows context.block).drop (offset+1))
    (table_row_split context.block offset bound) before reached

end SClean.Split.Safety
