import SClean.Split.Control.Relocated
import SClean.Split.Control.Predicates

/-!
[inferred] Retained branches select one actual checked successor, using
equal predicates on the real machines. Branch relocation alone is not used
to infer a predicate equality.
-- @ref LLP 0002.003#34-producers — connect branch selection, mapped PCs and return-matched graph membership.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal Position.source Position.target Position.point Position.kept

theorem branch_route (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (row : Demand.Row) (index : Nat) (bound : index < 8985)
    (pc : PCs run index sources target) (rowIndex : row.index = index) (offset : Addr)
    (source : Position.source index = .branch false offset)
    (valid : DemandSound.Valid row (.branch false offset)) :
    Routed run row (fun placement => Word.exec (.branch false offset) (sources placement))
      (optional (selected index) target) := by
  have selectedEq := (selected_branch index bound false offset source).2
  have destination := destination_checked index offset (branch_shape index bound false offset source).2
  let next := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  have mapped := fun placement => MappedControl.branch (BitVec.ofNat 64 placement.val) run.a.imageBase
    index next offset (sources placement).machine target.machine false (pc.1 placement) pc.2 destination.2 destination.1
  refine ⟨(row.context,next),?_,(fun placement => (mapped placement).1),?_⟩
  · apply checked_successor row _ valid
    change (row.context,next) ∈ [(row.context,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)]
    rw [rowIndex]
    exact List.mem_singleton_self _
  · rw [selectedEq]
    exact (mapped ⟨run.base,run.space⟩).2

theorem condition_route (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (row : Demand.Row) (index : Nat) (bound : index < 8985)
    (pc : PCs run index sources target) (rowIndex : row.index = index) (condition : BitVec 4) (offset : Addr)
    (source : Position.source index = .branchCond condition offset)
    (valid : DemandSound.Valid row (.branchCond condition offset))
    (flags : ∀ placement, (sources placement).machine.flags = target.machine.flags) :
    Routed run row (fun placement => Word.exec (.branchCond condition offset) (sources placement))
      (optional (selected index) target) := by
  have selectedEq := selected_condition index bound condition offset source
  have destination := destination_checked index offset (condition_shape index bound condition offset source).2
  let jump := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  let next := if Arm64.condition target.machine.flags condition then jump else index+1
  have mapped := fun placement => MappedControl.conditional (BitVec.ofNat 64 placement.val) run.a.imageBase
    index jump offset (sources placement).machine target.machine condition (pc.1 placement) pc.2 bound selectedEq.1 destination.2 destination.1 (flags placement)
  refine ⟨(row.context,next),?_,?_,?_⟩
  · apply checked_successor row _ valid
    change (row.context,next) ∈ [(row.context,row.index+1),(row.context,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)]
    rw [rowIndex]
    dsimp only [next]
    split
    · exact List.mem_cons_of_mem _ (List.mem_singleton_self _)
    · exact List.mem_cons_self
  · intro placement
    simpa only [next,Word.exec,optional,flags placement] using (mapped placement).1
  · rw [selectedEq.2]
    simpa only [next,Word.exec,optional,flags ⟨run.base,run.space⟩] using (mapped ⟨run.base,run.space⟩).2

theorem compare_route (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (row : Demand.Row) (index : Nat) (bound : index < 8985)
    (pc : PCs run index sources target) (rowIndex : row.index = index)
    (width : Arm64.Width) (nonzero : Bool) (register : Arm64.Reg) (offset : Addr)
    (source : Position.source index = .compareBranch width nonzero register offset)
    (valid : DemandSound.Valid row (.compareBranch width nonzero register offset))
    (selectedEq : selected index = some (.compareBranch width nonzero register (Position.displacement index offset)))
    (reads : ∀ placement, (sources placement).machine.read width register = target.machine.read width register) :
    Routed run row (fun placement => Word.exec (.compareBranch width nonzero register offset) (sources placement))
      (optional (selected index) target) := by
  have destination := destination_checked index offset (compare_shape index bound width nonzero register offset source).2.1
  let jump := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  let next := if ((target.machine.read width register != 0) == nonzero) then jump else index+1
  have mapped := fun placement => MappedControl.comparison (BitVec.ofNat 64 placement.val) run.a.imageBase
    index jump offset (sources placement).machine target.machine width nonzero register (pc.1 placement) pc.2 bound
    (kept_of_selected index _ selectedEq) destination.2 destination.1 (reads placement)
  refine ⟨(row.context,next),?_,?_,?_⟩
  · apply checked_successor row _ valid
    change (row.context,next) ∈ (if Position.kept row.index then
      [row.index+1,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4] else [row.index+1]).map (row.context,·)
    rw [rowIndex,kept_of_selected index _ selectedEq]
    simp only [↓reduceIte,List.map_cons,List.map_nil]
    dsimp only [next]
    split
    · exact List.mem_cons_of_mem _ (List.mem_singleton_self _)
    · exact List.mem_cons_self
  · intro placement
    simpa only [next,Word.exec,optional,reads placement] using (mapped placement).1
  · rw [selectedEq]
    simpa only [next,Word.exec,optional,reads ⟨run.base,run.space⟩] using (mapped ⟨run.base,run.space⟩).2

theorem test_route (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (row : Demand.Row) (index : Nat) (bound : index < 8985)
    (pc : PCs run index sources target) (rowIndex : row.index = index)
    (nonzero : Bool) (register : Arm64.Reg) (bit : Nat) (offset : Addr)
    (source : Position.source index = .testBranch nonzero register bit offset)
    (valid : DemandSound.Valid row (.testBranch nonzero register bit offset))
    (reads : ∀ placement, (sources placement).machine.readX register = target.machine.readX register) :
    Routed run row (fun placement => Word.exec (.testBranch nonzero register bit offset) (sources placement))
      (optional (selected index) target) := by
  have selectedEq := selected_test index bound nonzero register bit offset source
  have destination := destination_checked index offset (test_shape index bound nonzero register bit offset source).2.1
  let jump := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  let next := if ((target.machine.readX register).getLsbD bit == nonzero) then jump else index+1
  have mapped := fun placement => MappedControl.test (BitVec.ofNat 64 placement.val) run.a.imageBase
    index jump offset (sources placement).machine target.machine nonzero register bit (pc.1 placement) pc.2 bound
    selectedEq.1 destination.2 destination.1 (reads placement)
  refine ⟨(row.context,next),?_,?_,?_⟩
  · apply checked_successor row _ valid
    change (row.context,next) ∈ [(row.context,row.index+1),(row.context,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)]
    rw [rowIndex]
    dsimp only [next]
    split
    · exact List.mem_cons_of_mem _ (List.mem_singleton_self _)
    · exact List.mem_cons_self
  · intro placement
    simpa only [next,Word.exec,optional,reads placement] using (mapped placement).1
  · rw [selectedEq.2]
    simpa only [next,Word.exec,optional,reads ⟨run.base,run.space⟩] using (mapped ⟨run.base,run.space⟩).2

#print axioms condition_route
#print axioms compare_route
#print axioms test_route
end SClean.Split.Control
