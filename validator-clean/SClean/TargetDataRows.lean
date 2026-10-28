import SClean.TargetDataChunksComplete
import SClean.TargetDemandSound

/-!
[inferred] Target scalar demand is disjoint from relocated link origins at
all 901 blocks and every actual row. The outer grouping is only a bounded
proof-computation device; it does not restrict the quantified interface.
-- @ref LLP 0002.003#34-producers — expose target live-data separation at every checked row.
-/
namespace SClean.TargetDataRows
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] TargetDemand.proposal

theorem checked (index : Nat) (bound : index < 901) (rows : Array TargetDemand.Row)
    (found : TargetDemand.proposal[index]? = some rows) (offset : Nat) (within : offset < rows.size) :
    rows[offset].live.all DataDemand.data = true ∧ rows[offset].out.all DataDemand.data = true := by
  have chunkBound : index/16 < 57 := by omega
  have checked := TargetDataChunksComplete.checked (index/16) chunkBound
  unfold DataDemand.targetCheck at checked
  have blockBound : index%16 < (Array.range (min 16 (901-16*(index/16)))).size := by simp only [Array.size_range]; omega
  have block := Array.all_eq_true.mp checked (index%16) blockBound
  rw [Array.getElem_range] at block
  have same : 16*(index/16)+index%16 = index := by omega
  rw [same,found] at block
  simp only [Option.getD_some] at block
  have row := Array.all_eq_true.mp block offset within
  simpa only [Bool.and_eq_true] using row

#print axioms checked
end SClean.TargetDataRows
