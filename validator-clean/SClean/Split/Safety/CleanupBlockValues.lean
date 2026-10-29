import SClean.Split.Safety.CleanupRowResult

/-!
[inferred] Block entries receive a fresh valuation from common demanded
boundary values. At block exit, the exact checked table run converts symbolic
output equalities into those common actual values for the next block.
-- @ref LLP 0002.003#34-producers — compose independent local live-value tables at real block boundaries.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal Position.source

theorem cleanup_block_nonempty (context : CleanupBlock) : 0 < context.block.source.size := by
  have size := (BlockShapeSound.sizes context.block (cleanup_block_shape context)).1
  have nonempty := (cleanup_block_flow context).nonempty
  omega

theorem cleanup_entry_live (context : CleanupBlock) : (sourceDemand context 0).live = context.block.live := by
  have checked := (cleanup_block_flow context).demand
  simp only [Demand.blockDemandCheck,Bool.and_eq_true] at checked
  have equal := of_decide_eq_true checked.1.1
  simpa only [sourceDemand,Nat.add_zero] using equal

theorem cleanup_entry_keys (context : CleanupBlock) :
    (∀ q, q ∈ (sourceDemand context 0).live ∨ q = 33 → q ∈ Tables.keys context.block) ∧
      (∀ q, q ∈ (targetDemand context 0).live ∨ q = 33 → q ∈ Tables.keys context.block) := by
  constructor
  · intro q member
    rcases member with member | rfl
    · rw [cleanup_entry_live] at member
      simp only [Tables.keys,List.mem_eraseDups,List.mem_append]
      exact Or.inl (Or.inl (Or.inl (Or.inl (Or.inr member))))
    · exact cleanup_small_key context.block 33 (by decide)
  · intro q member
    rcases member with member | rfl
    · have within : 0 < context.rows.size := by rw [cleanup_rows_size]; exact cleanup_block_nonempty context
      have actual : targetDemand context 0 = context.rows[0]'within := by
        simp only [targetDemand,Array.getElem?_eq_getElem within,Option.getD_some]
      rw [actual] at member
      exact List.contains_iff_mem.mp (List.all_eq_true.mp (cleanup_target_row context 0 (cleanup_block_nonempty context)).1 q member)
    · exact cleanup_small_key context.block 33 (by decide)

theorem cleanup_start_values (run : Run) (context : CleanupBlock) (source target : FragmentV1Machine.State)
    (stack : source.machine.sp = target.machine.sp)
    (shared : ∀ q ∈ context.block.live, Interpretation.valid q = true →
      Interpretation.view run.a.frames source.machine q = Interpretation.view run.a.frames target.machine q) :
    CleanupValues run context 0 (tableInitial context.block) source target := by
  let environment := ValueInterpretation.initialEnvironment run.a.frames
    (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108) source.machine target.machine
  have initial := ValueInterpretation.initial run.a.frames
    (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108)
    source.machine target.machine context.block.live shared stack
  have keys := cleanup_entry_keys context
  refine ⟨environment,⟨?_,?_⟩,PoolValues.initial run.a.frames _ _ source.machine target.machine⟩
  · apply TableInterpretation.represents (Tables.keys context.block) _ (Symbolic.initial context.block.live).source environment run.a.frames source.machine ?_ keys.1
    intro q _ valid
    exact initial.1 q trivial valid
  · apply TableInterpretation.represents (Tables.keys context.block) _ (Symbolic.initial context.block.live).target environment run.a.frames target.machine ?_ keys.2
    intro q _ valid
    exact initial.2 q trivial valid

theorem target_out_eq (source : Demand.Row) (next : List Nat) (row : TargetDemand.Row) (instruction : Option Arm64.Instr)
    (checked : TargetDemand.rowCheck source next row instruction = true) : row.out = next := by
  change (((decide (row.out = next) && row.live.all Interpretation.valid) && row.out.all Interpretation.valid) && _) = true at checked
  simp only [Bool.and_eq_true] at checked
  exact of_decide_eq_true checked.1.1.1

theorem tablePrefix_full (block : BlockData.Block) : tablePrefix block block.source.size = Tables.execute block := by
  unfold tablePrefix
  have length : block.source.size = (tableRows block).length := by simp only [tableRows,Array.length_toList,Array.size_zipIdx]
  rw [length,List.take_length,tableRows,Array.foldlM_toList]
  rfl

theorem cleanup_table_output (context : CleanupBlock) (after : Tables.State)
    (reached : tablePrefix context.block context.block.source.size = some after) :
    Symbolic.outputCheck context.block (Tables.interpret after) = true := by
  obtain ⟨_,final,whole,output⟩ := BlockShapeSound.values context.block (cleanup_block_values context)
  rw [tablePrefix_full] at reached
  have same := Option.some.inj (whole.symm.trans reached)
  rw [same] at output
  exact output

theorem cleanup_last_source_out (context : CleanupBlock) (offset : Nat)
    (bound : offset < context.block.source.size) (last : offset+1 = context.block.source.size) :
    (sourceDemand context offset).out = context.block.out := by
  have size := (BlockShapeSound.sizes context.block (cleanup_block_shape context)).1
  have nonempty := (cleanup_block_flow context).nonempty
  have index : context.block.start+offset = context.block.stop-1 := by omega
  have checked := (cleanup_block_flow context).demand
  simp only [Demand.blockDemandCheck,Bool.and_eq_true] at checked
  have equal := of_decide_eq_true checked.1.2
  unfold sourceDemand
  rw [index]
  exact equal

theorem cleanup_last_target_out (context : CleanupBlock) (offset : Nat)
    (bound : offset < context.block.source.size) (last : offset+1 = context.block.source.size) :
    (targetDemand context offset).out = context.block.out := by
  have equal := target_out_eq _ _ _ _ (cleanup_demands context offset bound).2
  unfold nextTargetDemand at equal
  rw [if_neg (by rw [cleanup_rows_size]; omega)] at equal
  exact equal

theorem cleanup_output_common (run : Run) (context : CleanupBlock) (offset : Nat)
    (bound : offset < context.block.source.size) (last : offset+1 = context.block.source.size)
    (after : Tables.State) (source target : FragmentV1Machine.State)
    (meaning : CleanupOutputValues run context offset after source target)
    (reached : tablePrefix context.block (offset+1) = some after) :
    ∀ q ∈ context.block.out, Interpretation.valid q = true →
      Interpretation.view run.a.frames source.machine q = Interpretation.view run.a.frames target.machine q := by
  obtain ⟨environment,related,_bases⟩ := meaning
  have sourceOut := cleanup_last_source_out context offset bound last
  have targetOut := cleanup_last_target_out context offset bound last
  rw [sourceOut,targetOut] at related
  have accepted := cleanup_table_output context after (last ▸ reached)
  have output := ValueInterpretation.output context.block (Tables.interpret after) environment run.a.frames source.machine target.machine
    (fun q member valid => related.1 q (Or.inl member) valid) (fun q member valid => related.2 q (Or.inl member) valid) accepted
  intro q member valid
  have data := (cleanup_data context offset bound).1
  have nonlink := DemandSound.data (sourceDemand context offset) data q (sourceOut.symm ▸ member)
  exact output q member nonlink.1 valid

end SClean.Split.Safety
