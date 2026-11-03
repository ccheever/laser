import CheckCostLayout.PartitionBridge

-- [inferred] Decision replacements retain the original auxiliary statements.
-- @ref LLP 0010.002#2-choices — shared correspondence plus small kernel decisions.
namespace CheckCostLayout.PartitionProofs
open Layout Layout.Dscan.SliceG CheckCostLayout.Indexed CheckCostLayout.Tables
open CheckCostLayout.PartitionBridge
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem blocks_positive_decision : blocks.all (fun b => b.words != 0) = true :=
  Array.all_toList.symm.trans (by decide +kernel)

theorem order_positions_decision : (List.range 940).all (fun i =>
    (positions[i]?.bind fun p => order[p]?) == some i) = true :=
  (inverse_eq positionsTable orderTable positions order positions_lookup order_lookup 940).symm.trans
    (by decide +kernel)

theorem positions_order_decision : (List.range 940).all (fun i =>
    (order[i]?.bind fun p => positions[p]?) == some i) = true :=
  (inverse_eq orderTable positionsTable order positions order_lookup positions_lookup 940).symm.trans
    (by decide +kernel)

theorem new_chain_decision : chain Block.newStart Block.newWords 0 map.physical 4266 = true :=
  (congrArg (fun bs => chain Block.newStart Block.newWords 0 bs 4266) physical_eq).symm.trans
    (by decide +kernel)

#print axioms blocks_positive_decision
#print axioms order_positions_decision
#print axioms positions_order_decision
#print axioms new_chain_decision
end CheckCostLayout.PartitionProofs
