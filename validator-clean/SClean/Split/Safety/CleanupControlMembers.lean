import SClean.Split.Safety.CleanupOriginEdges

/-!
[inferred] Noncall nonreturn controls stay in the current source context.
Actual successor membership comes from the checked typed instruction rule.
-- @ref LLP 0002.003#34-producers — connect selected source PCs to the return-matched demand graph.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal Position.source

theorem noncall_successors (row : Demand.Row) (instruction : Arm64.Instr) (control : ControlRows.NonCall instruction)
    (notReturn : instruction ≠ .branchReg 30 true) :
    Demand.successors row instruction = (Demand.successorIndices row.index instruction).map (row.context,·) := by
  cases control <;> first | rfl | exact False.elim (notReturn rfl)

theorem cleanup_same_context_member (node : CleanupNode) (instruction : Arm64.Instr)
    (actual : Position.source node.index = instruction) (control : ControlRows.NonCall instruction)
    (notReturn : instruction ≠ .branchReg 30 true) (nextIndex : Nat)
    (indices : nextIndex ∈ Demand.successorIndices node.index instruction) :
    (node.context,nextIndex) ∈ node.row.successors := by
  rw [node.valid.successors,actual,noncall_successors node.row instruction control notReturn,node.coordinates.1,node.coordinates.2]
  exact List.mem_map.mpr ⟨nextIndex,indices,rfl⟩

theorem cleanup_branch_next (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target) (offset : Addr)
    (actual : Position.source node.index = .branch false offset)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec (.branch false offset) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    (node.context,nextIndex) ∈ node.row.successors ∧
      CleanupControl run node.context nextIndex (Word.exec (.branch false offset) source)
        (Word.exec (.branch false (Position.displacement node.index offset)) target) := by
  have destination := relative_destination _ source.machine node.index nextIndex offset nextBound control.sourcePC nextPC
  have member := cleanup_same_context_member node (.branch false offset) actual (.branch offset) (by intro equal; cases equal) nextIndex (by
    change nextIndex ∈ [(BitVec.ofNat 64 (4*node.index)+offset).toNat/4]
    apply List.mem_singleton.mpr
    rw [destination]
    omega)
  have targetPC : (Word.exec (.branch false (Position.displacement node.index offset)) target).machine.pc =
      run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex) := by
    change target.machine.pc+Position.displacement node.index offset = _
    rw [control.targetPC]
    exact ControlExecution.relative run.a.imageBase node.index nextIndex offset nextBound destination
  exact ⟨member,cleanup_noncall_origin_edge run node source target control (.branch false offset)
    (some (.branch false (Position.displacement node.index offset))) actual (.branch offset)
    (by intro candidate present; have same := List.mem_singleton.mp present; subst candidate; exact .branch _)
    node.context nextIndex member nextPC targetPC⟩

end SClean.Split.Safety
