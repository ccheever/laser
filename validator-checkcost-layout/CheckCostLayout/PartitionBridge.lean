import CheckCostLayout.BlocksTable
import CheckCostLayout.OrderTable
import CheckCostLayout.PositionsTable

-- [inferred] Transport computation through generic getter equalities once.
-- @ref LLP 0010.002#2-choices — the arrays and partition predicate stay fixed.
namespace CheckCostLayout.PartitionBridge
open Layout Layout.Dscan.SliceG CheckCostLayout.Indexed CheckCostLayout.Tables
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def physical : List Block := order.toList.filterMap (lookup blocksTable)

theorem physical_eq : physical = map.physical := by
  exact congrArg (fun getter : Nat → Option Block => order.toList.filterMap getter)
    (funext blocks_lookup)

theorem inverse_eq (a b : Table Nat) (aa bb : Array Nat)
    (ha : ∀ i, lookup a i = aa[i]?) (hb : ∀ i, lookup b i = bb[i]?) (count : Nat) :
    (List.range count).all (fun i =>
      ((lookup a i).bind fun p => lookup b p) == some i) =
    (List.range count).all (fun i =>
      (aa[i]?.bind fun p => bb[p]?) == some i) := by
  simp only [ha, hb]

#print axioms physical_eq
#print axioms inverse_eq
end CheckCostLayout.PartitionBridge
