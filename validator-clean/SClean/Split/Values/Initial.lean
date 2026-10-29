import SClean.Split.Values.RowFacts
import SClean.Split.Values.BlockEntries

/-!
[inferred] Arbitrary admitted caller registers and private views initialize
the root value table; canonical pool bases remain separately interpreted.
-- @ref LLP 0002.003#34-producers — initialize the closed actual-run value induction.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem initial_cursor (run : Run) : Nonempty (Cursor run (ReferenceEntry.state run.a run.base run.target) run.target) := by
  obtain ⟨block,rows,facts⟩ := certified 0 (by decide)
  have coordinates := initial_block
  rw [facts.found] at coordinates
  simp only [Option.getD_some] at coordinates
  have size := facts.sizes.1
  have nonempty := facts.flow.nonempty
  have within : 0 < block.source.size := by omega
  have pair := machine_initial run
  have initial := meaning_initial run.a.frames (sourcePool run.base) (targetPool run.a)
    (ReferenceEntry.state run.a run.base run.target).machine run.target.machine block.live
    (Demand.rowAt block.context (block.start+0)).live (rows[0]?.getD default).live
    (fun q _ _ => InitialValues.view run.a run.base run.memory run.target run.contract run.space q) pair.stack
  have meaning := meaning_reify run.a.frames (sourcePool run.base) (targetPool run.a) (Tables.keys block)
    (Demand.rowAt block.context (block.start+0)).live (rows[0]?.getD default).live (Symbolic.initial block.live)
    (ReferenceEntry.state run.a run.base run.target).machine run.target.machine initial
    (fun q member => TableDomain.live block q (by simpa only [Nat.add_zero,facts.boundaries.1] using member))
    (fun q member => List.contains_iff_mem.mp (List.all_eq_true.mp (facts.targetRow 0 within).1 q member))
    (TableDomain.scalar block 33 (by simp))
  refine ⟨{
    number := 0,block := block,rows := rows,certificate := facts,offset := 0,bound := within,
    before := Tables.reify (Tables.keys block) (Symbolic.initial block.live),tableRun := rfl,
    blockSource := ReferenceEntry.state run.a run.base run.target,blockPC := ?_,blockExecution := rfl,
    guard := ?_,machine := ?_,meaning := meaning }⟩
  · rw [coordinates.2]
    exact pair.sourcePC
  · intro guard
    omega
  · simpa only [coordinates.1,coordinates.2,Nat.add_zero] using pair

#print axioms initial_cursor
end SClean.Split.Values
