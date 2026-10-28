import SPromote.ControlBoundary
import SPromote.CheckedEdges
import SPromote.ControlLocations

/-!
[inferred] Actual branch predicates choose an edge accepted by the source
constant certificate, including compare-branch pruning.
-- @ref LLP 0002.003#118-s4-the-route — derive dynamic branch successors from real flags/registers.
-/
namespace SPromote.BranchSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def destination (index : Nat) (offset : Addr) : Nat := (BitVec.ofNat 64 (4*index)+offset).toNat/4

def next (index : Nat) (state : Arm64.State) : Arm64.Instr → Nat
  | .branch false offset => destination index offset
  | .branchCond condition offset => if Arm64.condition state.flags condition then destination index offset else index+1
  | .compareBranch width nonzero register offset => if (state.read width register != 0) == nonzero then destination index offset else index+1
  | .testBranch nonzero register bit offset => if (state.readX register).getLsbD bit == nonzero then destination index offset else index+1
  | _ => index

theorem aligned (index : Nat) (offset : Addr) (alignment : offset.toNat%4 = 0) :
    BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*destination index offset) := by
  have remainder : (BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0 := by
    simp only [BitVec.toNat_add,BitVec.toNat_ofNat]
    omega
  have value : 4*destination index offset = (BitVec.ofNat 64 (4*index)+offset).toNat := by
    unfold destination
    omega
  rw [value]
  simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq]

theorem selected (facts : Abstract.Facts) (raw : Static.Row) (state : Arm64.State) (instruction : Arm64.Instr)
    (eligible : ControlBoundary.supported instruction = true)
    (shape : raw.successors = Static.successorIndices raw.index instruction)
    (holds : AbstractSound.Holds facts state) : next raw.index state instruction ∈ Abstract.selected facts raw instruction := by
  cases instruction with
  | branch link offset =>
    cases link with
    | true => contradiction
    | false =>
      change destination raw.index offset ∈ raw.successors
      have singleton : raw.successors = [destination raw.index offset] := shape
      rw [singleton]
      exact List.mem_cons_self
  | branchCond condition offset =>
    change (if Arm64.condition state.flags condition then destination raw.index offset else raw.index+1) ∈ raw.successors
    have edges : raw.successors = [raw.index+1,destination raw.index offset] := shape
    rw [edges]
    split <;> simp
  | compareBranch width nonzero register offset =>
    exact AbstractSound.compare_selected facts raw state width nonzero register offset holds shape
  | testBranch nonzero register bit offset =>
    change (if (state.readX register).getLsbD bit == nonzero then destination raw.index offset else raw.index+1) ∈ raw.successors
    have edges : raw.successors = [raw.index+1,destination raw.index offset] := shape
    rw [edges]
    split <;> simp
  | _ => contradiction

theorem selected_keys (facts : Abstract.Facts) (left right : Static.Row) (instruction : Arm64.Instr)
    (key : left.index = right.index) (edges : left.successors = right.successors) :
    Abstract.selected facts left instruction = Abstract.selected facts right instruction := by
  cases instruction with
  | compareBranch width nonzero register offset => simp only [Abstract.selected,key,edges]
  | _ => exact edges

theorem context_edges (row : Context.Row) (raw : Static.Row) (instruction : Arm64.Instr)
    (eligible : ControlBoundary.supported instruction = true) (key : raw.index = row.index)
    (shape : raw.successors = Static.successorIndices raw.index instruction) :
    Context.successors row instruction = (Abstract.selected (Abstract.atIndex row.index) raw instruction).map (row.context,·) := by
  have expression : Context.successors row instruction =
      (Abstract.selected (Abstract.atIndex row.index)
        (⟨row.index,[],[],[],Static.successorIndices row.index instruction,[],false⟩ : Static.Row) instruction).map (row.context,·) := by
    cases instruction with
    | branch link offset => cases link <;> first | rfl | contradiction
    | branchCond condition offset => rfl
    | compareBranch width nonzero register offset => rfl
    | testBranch nonzero register bit offset => rfl
    | _ => contradiction
  rw [expression,selected_keys _ _ raw instruction key.symm (by simpa only [key] using shape.symm)]

theorem source_pc (state : Arm64.State) (code : Addr) (index : Nat) (instruction : Arm64.Instr)
    (eligible : ControlBoundary.supported instruction = true)
    (alignment : ∀ offset, (∃ link, instruction = .branch link offset) ∨
      (∃ condition, instruction = .branchCond condition offset) ∨
      (∃ width nonzero register, instruction = .compareBranch width nonzero register offset) ∨
      (∃ nonzero register bit, instruction = .testBranch nonzero register bit offset) → offset.toNat%4 = 0)
    (pc : state.pc = (code+72)+BitVec.ofNat 64 (4*index)) :
    (Arm64.exec instruction state).pc = (code+72)+BitVec.ofNat 64 (4*next index state instruction) := by
  cases instruction with
  | branch link offset =>
    cases link with
    | true => contradiction
    | false =>
      simp only [next]
      change state.pc+offset = _
      rw [pc,BitVec.add_assoc,aligned index offset (alignment offset (Or.inl ⟨false,rfl⟩))]
  | branchCond condition offset =>
    change (if Arm64.condition state.flags condition then state.pc+offset else state.pc+4) = _
    simp only [next]
    split
    · rw [pc,BitVec.add_assoc,aligned index offset (alignment offset (Or.inr (Or.inl ⟨condition,rfl⟩)))]
    · rw [pc]; simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  | compareBranch width nonzero register offset =>
    change (if (state.read width register != 0) == nonzero then state.pc+offset else state.pc+4) = _
    simp only [next]
    split
    · rw [pc,BitVec.add_assoc,aligned index offset (alignment offset (Or.inr (Or.inr (Or.inl ⟨width,nonzero,register,rfl⟩))))]
    · rw [pc]; simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  | testBranch nonzero register bit offset =>
    change (if (state.readX register).getLsbD bit == nonzero then state.pc+offset else state.pc+4) = _
    simp only [next]
    split
    · rw [pc,BitVec.add_assoc,aligned index offset (alignment offset (Or.inr (Or.inr (Or.inr ⟨nonzero,register,bit,rfl⟩))))]
    · rw [pc]; simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  | _ => contradiction

#print axioms selected
#print axioms source_pc
end SPromote.BranchSound
