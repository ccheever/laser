import SClean.Split.Control.Relocated
import SClean.Split.Control.Predicates

/-!
[inferred] Deleted comparisons actually fall through, while comparisons
replaced by unconditional branches actually take their source destination.
-- @ref LLP 0002.003#34-producers — discharge real selection for the two non-identity control rewrites.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal Position.source Position.target Position.point Position.kept

theorem erased_compare_route (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (values : Symbolic.Pair) (meaning : Meaning run row.live targetRow.live values sources target)
    (index : Nat) (bound : index < 8985) (pc : PCs run index sources target) (rowIndex : row.index = index)
    (width : Arm64.Width) (nonzero : Bool) (register : Fin 31) (offset : Addr) (ordinary : register.val ≠ 30)
    (source : Position.source index = .compareBranch width nonzero (Recipe.reg register) offset)
    (valid : DemandSound.Valid row (.compareBranch width nonzero (Recipe.reg register) offset))
    (selectedEq : selected index = none)
    (accepted : Symbolic.branchCheck index (.compareBranch width nonzero (Recipe.reg register) offset) none values = true) :
    Routed run row (fun placement => Word.exec (.compareBranch width nonzero (Recipe.reg register) offset) (sources placement))
      (optional (selected index) target) := by
  have removed := removed_of_selected index selectedEq
  have actual : ∀ placement, Arm64.exec (.compareBranch width nonzero (Recipe.reg register) offset) (sources placement).machine =
      {(sources placement).machine with pc := (sources placement).machine.pc+4} := by
    intro placement
    obtain ⟨environment,related,_bases⟩ := meaning placement
    exact ControlSelection.removed_compare (fun q => q ∈ row.live ∨ q = 33) values environment run.a.frames
      (sources placement).machine register width nonzero index offset related.1
      (Or.inl (compare_needed row width nonzero register offset ordinary valid.checked)) accepted
  refine ⟨(row.context,index+1),?_,?_,?_⟩
  · apply checked_successor row _ valid
    change (row.context,index+1) ∈ (if Position.kept row.index then
      [row.index+1,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4] else [row.index+1]).map (row.context,·)
    rw [rowIndex,removed]
    exact List.mem_singleton_self _
  · intro placement
    change (Arm64.exec (.compareBranch width nonzero (Recipe.reg register) offset) (sources placement).machine).pc = _
    rw [actual placement,pc.1 placement]
    exact MappedControl.source_next _ index
  · rw [selectedEq]
    change target.machine.pc = _
    rw [pc.2]
    exact ControlExecution.deleted run.a.imageBase index bound removed

theorem simplified_compare_route (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (values : Symbolic.Pair) (meaning : Meaning run row.live targetRow.live values sources target)
    (index : Nat) (bound : index < 8985) (pc : PCs run index sources target) (rowIndex : row.index = index)
    (width : Arm64.Width) (nonzero : Bool) (register : Fin 31) (offset : Addr) (ordinary : register.val ≠ 30)
    (source : Position.source index = .compareBranch width nonzero (Recipe.reg register) offset)
    (valid : DemandSound.Valid row (.compareBranch width nonzero (Recipe.reg register) offset))
    (selectedEq : selected index = some (.branch false (Position.displacement index offset)))
    (accepted : Symbolic.branchCheck index (.compareBranch width nonzero (Recipe.reg register) offset)
      (some (.branch false (Position.displacement index offset))) values = true) :
    Routed run row (fun placement => Word.exec (.compareBranch width nonzero (Recipe.reg register) offset) (sources placement))
      (optional (selected index) target) := by
  have kept := kept_of_selected index _ selectedEq
  have destination := destination_checked index offset (compare_shape index bound width nonzero (Recipe.reg register) offset source).2.1
  let jump := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  have actual : ∀ placement, Arm64.exec (.compareBranch width nonzero (Recipe.reg register) offset) (sources placement).machine =
      {(sources placement).machine with pc := (sources placement).machine.pc+offset} := by
    intro placement
    obtain ⟨environment,related,_bases⟩ := meaning placement
    exact ControlSelection.unconditional_compare (fun q => q ∈ row.live ∨ q = 33) values environment run.a.frames
      (sources placement).machine register width nonzero index offset (Position.displacement index offset) related.1
      (Or.inl (compare_needed row width nonzero register offset ordinary valid.checked)) accepted
  refine ⟨(row.context,jump),?_,?_,?_⟩
  · apply checked_successor row _ valid
    change (row.context,jump) ∈ (if Position.kept row.index then
      [row.index+1,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4] else [row.index+1]).map (row.context,·)
    rw [rowIndex,kept]
    exact List.mem_cons_of_mem _ (List.mem_singleton_self _)
  · intro placement
    change (Arm64.exec (.compareBranch width nonzero (Recipe.reg register) offset) (sources placement).machine).pc = _
    rw [actual placement,pc.1 placement]
    exact MappedControl.source_relative _ index jump offset destination.1
  · rw [selectedEq]
    change target.machine.pc+Position.displacement index offset = _
    rw [pc.2]
    exact ControlExecution.relative run.a.imageBase index jump offset destination.2 destination.1

#print axioms erased_compare_route
#print axioms simplified_compare_route
end SClean.Split.Control
