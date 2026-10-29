import SClean.DemandSound

/-!
[inferred] Constructor equations avoid unfolding literal graph snapshots
while reasoning about source call and return successors.
-- @ref LLP 0002.003#34-producers — expose generic graph syntax independently of concrete certificate arrays.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000

theorem call_successors (row : Demand.Row) (offset : Addr) :
    Demand.successors row (.branch true offset) =
      (match Demand.child row.context row.index with
      | some child => [(child,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)]
      | none => []) := by rfl

theorem return_successors (row : Demand.Row) :
    Demand.successors row (.branchReg 30 true) =
      (match (Demand.frame row.context).parent with
      | some (context,index) => [(context,index+1)] | none => []) := by rfl

end SClean.Split.Memory.Cleanup
