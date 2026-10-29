import SClean.Split.Safety.CleanupNode
import SClean.Split.Safety.CleanupLinkCases

/-!
[inferred] Current return origins are promoted to successor-row facts only
through the checked origin edge. Data and noncall rules preserve the domain;
saved-LR copies use their actual copy semantics.
-- @ref LLP 0002.003#34-producers — compose return provenance at real graph edges.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Demand.proposal Links.proposal

theorem noncall_after_lookup (facts : Links.Facts) (row : Demand.Row) (instruction : Arm64.Instr)
    (control : ControlRows.NonCall instruction) (q : Nat) :
    Links.after facts row instruction q = SPromote.Abstract.lookup q facts.known := by
  cases control <;> rfl

theorem cleanup_unchanged_origin_edge (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target)
    (instruction : Arm64.Instr) (next : Option Arm64.Instr) (actual : Position.source node.index = instruction)
    (unchanged : ∀ q, Links.after node.facts node.row instruction q = SPromote.Abstract.lookup q node.facts.known)
    (nextContext nextIndex : Nat) (member : (nextContext,nextIndex) ∈ node.row.successors)
    (left : LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30))
      run.a.frames node.facts (Word.exec instruction source).machine)
    (right : LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30))
      run.a.frames node.facts (execOptional next target).machine)
    (sourcePC : (Word.exec instruction source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex))
    (targetPC : (execOptional next target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex)) :
    CleanupControl run nextContext nextIndex (Word.exec instruction source) (execOptional next target) := by
  have checked := node.edge control.reachable
  rw [actual] at checked
  apply cleanup_origin_edge run node.context node.index nextContext nextIndex source target instruction next checked member ?_ ?_ sourcePC targetPC
  · intro q tag known
    change Links.after node.facts node.row instruction q = some tag at known
    rw [unchanged] at known
    exact left q tag known
  · intro q tag known
    change Links.after node.facts node.row instruction q = some tag at known
    rw [unchanged] at known
    exact right q tag known

theorem cleanup_noncall_origin_edge (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target)
    (instruction : Arm64.Instr) (next : Option Arm64.Instr) (actual : Position.source node.index = instruction)
    (sourceControl : ControlRows.NonCall instruction)
    (targetControl : ∀ candidate ∈ next.toList, ControlRows.NonCall candidate)
    (nextContext nextIndex : Nat) (member : (nextContext,nextIndex) ∈ node.row.successors)
    (sourcePC : (Word.exec instruction source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex))
    (targetPC : (execOptional next target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex)) :
    CleanupControl run nextContext nextIndex (Word.exec instruction source) (execOptional next target) := by
  have left := noncall_origin_frame _ run.a.frames node.facts source.machine instruction
    (ControlRows.supported instruction sourceControl) control.sourceOrigins
  have right : LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30))
      run.a.frames node.facts (execOptional next target).machine := by
    cases next with
    | none => exact control.targetOrigins
    | some candidate =>
      exact noncall_origin_frame _ run.a.frames node.facts target.machine candidate
        (ControlRows.supported candidate (targetControl candidate (by simp))) control.targetOrigins
  exact cleanup_unchanged_origin_edge run node source target control instruction next actual
    (noncall_after_lookup node.facts node.row instruction sourceControl) nextContext nextIndex member left right sourcePC targetPC

theorem cleanup_saved_origin_edge (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target)
    (load : Bool) (slot : Fin 3238)
    (actual : Position.source node.index = .memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
    (sourceBase : source.machine.x 6 = run.a.frames) (targetBase : target.machine.x 6 = run.a.frames)
    (nextContext nextIndex : Nat) (member : (nextContext,nextIndex) ∈ node.row.successors)
    (sourcePC : (Word.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex))
    (targetPC : (Word.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target).machine.pc =
      run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex)) :
    CleanupControl run nextContext nextIndex
      (Word.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  have checked := node.edge control.reachable
  rw [actual] at checked
  cases load with
  | true =>
    have origins := JointOrigins.load _ _ run.a.frames node.facts node.row source.machine target.machine slot
        control.sourceOrigins control.targetOrigins sourceBase targetBase checked (nextContext,nextIndex) member
    exact ⟨sourcePC,targetPC,origins.2.1,origins.2.2,origins.1⟩
  | false =>
    have origins := JointOrigins.store _ _ run.a.frames node.facts node.row source.machine target.machine slot
        control.sourceOrigins control.targetOrigins sourceBase targetBase run.entry.frameNoWrap checked (nextContext,nextIndex) member
    exact ⟨sourcePC,targetPC,origins.2.1,origins.2.2,origins.1⟩

end SClean.Split.Safety
