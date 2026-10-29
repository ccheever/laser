import SClean.Split.Memory.Cleanup.Certified
import SClean.Split.Memory.Cleanup.Machine
import SClean.Split.Memory.Cleanup.Prefix

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] The cursor records the actual checked table ranPrefix and actual
source block ranPrefix. The latter carries the source guard into the sole pool
read, without relying on a fresh symbolic load name for its value.
-- @ref LLP 0002.003#34-producers — retain exact block-ranPrefix provenance in the values induction.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure Cursor (run : Run) (source target : FragmentV1Machine.State) where
  number : Nat
  block : BlockData.Block
  rows : Array TargetDemand.Row
  certificate : Certified number block rows
  offset : Nat
  bound : offset < block.source.size
  before : Tables.State
  tableRun : tablePrefix block offset = some before
  machine : MachinePair run block.context (block.start+offset) source target
  meaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a)
    (Demand.rowAt block.context (block.start+offset)).live (rows[offset]?.getD default).live
    (Tables.interpret before) source.machine target.machine

#print axioms Cursor
end SClean.Split.Memory.Cleanup
