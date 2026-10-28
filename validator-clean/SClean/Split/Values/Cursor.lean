import SClean.Split.Values.Certified
import SClean.Split.Values.Machine
import SClean.Split.Values.Prefix

/-!
[inferred] The cursor records the actual checked table ranPrefix and actual
source block ranPrefix. The latter carries the source guard into the sole pool
read, without relying on a fresh symbolic load name for its value.
-- @ref LLP 0002.003#34-producers — retain exact block-ranPrefix provenance in the values induction.
-/
namespace SClean.Split.Values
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
  blockSource : FragmentV1Machine.State
  blockPC : blockSource.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*block.start)
  blockExecution : source = Word.execute (block.source.toList.take offset) blockSource
  guard : block.start = 4991 → (blockSource.machine.x 9).toNat < 309
  machine : MachinePair run block.context (block.start+offset) source target
  meaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a)
    (Demand.rowAt block.context (block.start+offset)).live (rows[offset]?.getD default).live
    (Tables.interpret before) source.machine target.machine

#print axioms Cursor
end SClean.Split.Values
