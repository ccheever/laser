import SClean.Split.Safety.CleanupOriginEdges

/-!
[inferred] Calls enter an existing checked child context and create the same
call-site tag at the two separately mapped return addresses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain actual call and continuation provenance in the safety induction.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal Links.proposal

theorem cleanup_call_next (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target) (offset : Addr)
    (actual : Position.source node.index = .branch true offset)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec (.branch true offset) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    ∃ nextContext, (nextContext,nextIndex) ∈ node.row.successors ∧
      CleanupControl run nextContext nextIndex (Word.exec (.branch true offset) source)
        (Word.exec (.branch true (Position.displacement node.index offset)) target) := by
  have mapping := cleanup_control_mapping node.index node.codeBound (.branch true offset) actual
  have shape : Position.kept node.index = true ∧
      Position.target (Position.point node.index) = .branch true (Position.displacement node.index offset) := by
    change (Position.kept node.index && decide (Position.target (Position.point node.index) =
      .branch true (Position.displacement node.index offset))) = true at mapping
    have parts : Position.kept node.index = true ∧ decide (Position.target (Position.point node.index) =
      .branch true (Position.displacement node.index offset)) = true := by simpa only [Bool.and_eq_true] using mapping
    exact ⟨parts.1,of_decide_eq_true parts.2⟩
  obtain ⟨child,childFound⟩ := cleanup_call_child node.context node.index node.contextBound node.lower node.upper offset actual
  have sourceNext : source.machine.pc+offset = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) := nextPC
  have destination := relative_destination _ source.machine node.index nextIndex offset nextBound control.sourcePC sourceNext
  have destinationIndex : (BitVec.ofNat 64 (4*node.index)+offset).toNat/4 = nextIndex := by rw [destination]; omega
  have member : (child,nextIndex) ∈ node.row.successors := by
    rw [node.valid.successors,actual]
    change (child,nextIndex) ∈ (match Demand.child node.row.context node.row.index with
      | some child => [(child,(BitVec.ofNat 64 (4*node.row.index)+offset).toNat/4)] | none => [])
    rw [node.coordinates.1,node.coordinates.2,childFound,destinationIndex]
    exact List.mem_cons_self
  have targetPC : (Word.exec (.branch true (Position.displacement node.index offset)) target).machine.pc =
      run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex) := by
    change target.machine.pc+Position.displacement node.index offset = _
    rw [control.targetPC]
    exact ControlExecution.relative run.a.imageBase node.index nextIndex offset nextBound destination
  have checked := node.edge control.reachable
  rw [actual] at checked
  have leftPointer : source.machine.pc+4 = ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30) (node.row.index+1) := by
    rw [node.coordinates.2]
    exact ControlExecution.source_link _ _ source.machine node.index control.sourcePC
  have rightPointer : target.machine.pc+4 = ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30) (node.row.index+1) := by
    rw [node.coordinates.2]
    exact ControlExecution.target_link _ _ target.machine node.index node.codeBound shape.1 control.targetPC
  have origins := JointOrigins.call _ _ run.a.frames node.facts node.row source.machine target.machine offset (Position.displacement node.index offset)
    control.sourceOrigins control.targetOrigins leftPointer rightPointer checked (child,nextIndex) member
  exact ⟨child,member,⟨nextPC,targetPC,origins.2.1,origins.2.2,origins.1⟩⟩

end SClean.Split.Safety
