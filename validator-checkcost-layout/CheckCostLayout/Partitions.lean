import CheckCostLayout.PartitionProofs

/-! [observed] Independent finite partition and permutation checks.
-- @ref LLP 0002.003#34-producers — the literal map is checked in the kernel.
-/
namespace CheckCostLayout.Partitions
open Layout Layout.Dscan.SliceG CheckCostLayout.PartitionProofs
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem old_chain : chain Block.oldStart Block.words 0 blocks.toList 4423 = true := by
  decide +kernel

#print axioms old_chain

theorem blocks_positive : blocks.all (fun b => b.words != 0) = true :=
  blocks_positive_decision

#print axioms blocks_positive

theorem order_positions : (List.range 940).all (fun i =>
    (positions[i]?.bind fun p => order[p]?) == some i) = true :=
  order_positions_decision

#print axioms order_positions

theorem positions_order : (List.range 940).all (fun i =>
    (order[i]?.bind fun p => positions[p]?) == some i) = true :=
  positions_order_decision

#print axioms positions_order

theorem permuted : permutation map = true := by
  exact permutation_of_parts map (by decide +kernel) (by decide +kernel)
    order_positions positions_order

#print axioms permuted

theorem new_chain : chain Block.newStart Block.newWords 0 map.physical 4266 = true :=
  new_chain_decision

#print axioms new_chain

theorem partitions_checked : partitions map = true := by
  exact partitions_of_parts map old_chain blocks_positive (by decide +kernel)
    permuted new_chain

#print axioms partitions_checked
end CheckCostLayout.Partitions
