import SShape.Split.Control.CoordinateFacts

/-! [inferred] Sequential ISA execution advances each side by four bytes;
the checked map identifies the next boundary after the shrink.
-- @ref LLP 0002.003#34-producers — compose concrete PCs with the boundary invariant.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem sequential_boundary (run : Run) (index : Nat) (source target nextSource nextTarget : FragmentV1Machine.State)
    (normal : Normal run index source target) (ordinary : ordinary index = true) (heap : Heap run nextSource nextTarget)
    (successor : index+1 ∈ realNext liveData.calls index) (growth : point (index+1) = point index+1)
    (left : nextSource.machine.pc = source.machine.pc+4) (right : nextTarget.machine.pc = target.machine.pc+4)
    (data : Agree (live (index+1)) nextSource.machine nextTarget.machine) : Boundary run nextSource nextTarget := by
  have targetAt := normal.target_point ordinary
  have nextMap := ordinary_successor_coordinate index normal.bound ordinary (index+1) successor
  refine ⟨heap,Or.inl ⟨index+1,successor_bound index normal.bound _ successor,
    successor_boundary index normal.bound normal.boundary _ successor,?_,?_,data⟩⟩
  · rw [left,normal.sourcePC]
    bv_omega
  · rw [nextMap,right,targetAt,growth]
    bv_omega

end SShape.Split.Control
