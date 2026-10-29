import SShape.Split.Control.PCOnly
import SShape.Split.Control.CoordinateFacts

/-! [inferred] RET consumes the paired actual LR origin, either the external
host or one of the checked source call continuations.
-- @ref LLP 0002.003#34-producers — discharge actual returns independently of other rows.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem row_return (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (actual : Certificate.source index = .branchReg 30 true) :
    Boundary run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.target (point index)) target) := by
  have chosen : Certificate.target (point index) = .branchReg 30 true := by
    rw [(ordinary_facts index normal.bound ordinary).2.2.2]
    simp only [Checker.relocated,actual]
  have left : pcOnly (Certificate.source index) = true := by rw [actual]; rfl
  have right : pcOnly (Certificate.target (point index)) = true := by rw [chosen]; rfl
  refine ⟨pc_only_heap run index source target heap normal ordinary left right,?_⟩
  rcases heap.link with ⟨leftPC,rightPC⟩ | ⟨call,bound,⟨off,callFound⟩,leftPC,rightPC⟩
  · right
    rw [actual,chosen]
    exact ⟨(STune.Split.Control.return_pc source.machine).trans leftPC,
      (STune.Split.Control.return_pc target.machine).trans rightPC⟩
  · left
    have member : call+1 ∈ realNext liveData.calls index := by
      rw [ordinary_next index ordinary,actual]
      exact List.mem_map.mpr ⟨call,call_member call bound off callFound,rfl⟩
    have map := continuation_coordinate call (call_member call bound off callFound)
    refine ⟨call+1,successor_bound index normal.bound _ member,
      successor_boundary index normal.bound normal.boundary _ member,?_,?_,
      pc_only_data run index (call+1) source target normal ordinary member left right⟩
    · rw [actual]
      exact (STune.Split.Control.return_pc source.machine).trans leftPC
    · rw [chosen,map]
      exact (STune.Split.Control.return_pc target.machine).trans rightPC

end SShape.Split.Control
