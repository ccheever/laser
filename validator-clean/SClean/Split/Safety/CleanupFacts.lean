import SClean.Split.Safety.Base
import SClean.Split.Safety.Provenance

/-!
[inferred] Local typed access to the frozen block, source-demand and target-
demand certificates. The optional execution is exactly the split projection.
-- @ref LLP 0002.003#34-producers — bind the safety induction to the actual checked rows.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal
  Position.source Position.target Position.point Position.kept

def targetOption (index : Nat) : Option Arm64.Instr :=
  if Position.kept index then some (Position.target (Position.point index)) else none

def execOptional (instruction : Option Arm64.Instr) (target : FragmentV1Machine.State) : FragmentV1Machine.State :=
  match instruction with | none => target | some instruction => Word.exec instruction target

theorem execOptional_machine (instruction : Option Arm64.Instr) (target : FragmentV1Machine.State) :
    (execOptional instruction target).machine = JointInterpretation.optional instruction target.machine := by
  cases instruction <;> rfl

theorem execOptional_entry (instruction : Option Arm64.Instr) (target : FragmentV1Machine.State) :
    (execOptional instruction target).entry = target.entry := by cases instruction <;> rfl

theorem targetOption_shape (index : Nat) : (targetOption index).isSome = Position.kept index := by
  unfold targetOption
  cases selected : Position.kept index <;> rfl

structure CleanupBlock where
  number : Nat
  bound : number < 901
  block : BlockData.Block
  found : BlockData.blocks[number]? = some block
  rows : Array TargetDemand.Row
  rowsFound : TargetDemand.proposal[number]? = some rows

theorem cleanup_block_values (context : CleanupBlock) : Tables.check context.block = true := by
  have within : context.number < BlockData.blocks.size := by rw [BlockCount.count]; exact context.bound
  have checked := CertificateSound.values context.number context.bound
  have actual : BlockData.blocks[context.number]'within = context.block := by
    have found := context.found
    rw [Array.getElem?_eq_getElem within] at found
    exact Option.some.inj found
  rw [actual] at checked
  exact checked

theorem cleanup_block_flow (context : CleanupBlock) : FlowSound.Valid context.block := by
  have within : context.number < BlockData.blocks.size := by rw [BlockCount.count]; exact context.bound
  have checked := CertificateSound.flow context.number context.bound
  have actual : BlockData.blocks[context.number]'within = context.block := by
    have found := context.found
    rw [Array.getElem?_eq_getElem within] at found
    exact Option.some.inj found
  rw [actual] at checked
  exact FlowSound.valid context.block checked

theorem cleanup_block_shape (context : CleanupBlock) : Symbolic.shape context.block = true :=
  (BlockShapeSound.values context.block (cleanup_block_values context)).1

theorem cleanup_rows_size (context : CleanupBlock) : context.rows.size = context.block.source.size :=
  (TargetDemandSound.entry context.number context.block context.rows context.found context.rowsFound
    (TargetDemandComplete.checked context.number context.bound)).1

theorem cleanup_row (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    context.block.source[offset] = Position.source (context.block.start+offset) ∧
      context.block.target[offset]?.getD none = targetOption (context.block.start+offset) :=
  BlockShapeSound.row context.block (cleanup_block_shape context) offset bound

theorem cleanup_source_row (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    DemandSound.Valid (Demand.rowAt context.block.context (context.block.start+offset)) context.block.source[offset] :=
  BlockShapeSound.source_demand context.block (cleanup_block_shape context) (cleanup_block_flow context) offset bound

theorem cleanup_target_row (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    (context.rows[offset]'(by rw [cleanup_rows_size]; exact bound)).live.all (Tables.keys context.block).contains = true ∧
    (context.rows[offset]'(by rw [cleanup_rows_size]; exact bound)).out.all (Tables.keys context.block).contains = true ∧
    TargetDemand.rowCheck (Demand.rowAt context.block.context (context.block.start+offset))
      (if offset+1 < context.rows.size then (context.rows[offset+1]?.getD default).live else context.block.out)
      (context.rows[offset]'(by rw [cleanup_rows_size]; exact bound)) (context.block.target[offset]?.getD none) = true := by
  exact TargetDemandSound.row context.number context.block context.rows context.found context.rowsFound
    (TargetDemandComplete.checked context.number context.bound) offset (by rw [cleanup_rows_size]; exact bound)

end SClean.Split.Safety
