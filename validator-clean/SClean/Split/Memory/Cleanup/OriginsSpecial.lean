import SClean.Split.Memory.Cleanup.OriginsPaired
import SClean.Split.Memory.Cleanup.PositionFacts

/-!
[inferred] Calls and retained LR spills update pointer origins explicitly.
-- @ref LLP 0002.003#34-producers — preserve return provenance through the two pointer-producing cases.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem special_origin_cases (instruction : Instr) (checked : specialOrigin instruction = true) :
    (∃ offset, instruction = .branch true offset) ∨
      ∃ load offset, instruction = .memory load .x 30 6 (.offset offset) := by
  unfold specialOrigin at checked
  split at checked
  · simp_all
  · simp_all
  · contradiction

theorem call_origins (run : Run) (source target : FragmentV1Machine.State) (context index : Nat)
    (pair : MachinePair run context index source target) (row : Demand.Row) (offset : Addr) (next : Option Instr)
    (coordinate : row.index = index) (bound : index < 8985)
    (sourceShape : Position.source index = .branch true offset)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (form : formCheck (.branch true offset) next = true)
    (edge : Links.edgeCheck (Links.atRow context index) row (.branch true offset) = true)
    (successor : Nat × Nat) (member : successor ∈ (Demand.Row.successors row)) :
    (Links.atRow successor.1 successor.2).reachable = true ∧
      LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30)) run.a.frames
        (Links.atRow successor.1 successor.2) (Arm64.exec (.branch true offset) source.machine) ∧
      LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames
        (Links.atRow successor.1 successor.2) (JointInterpretation.optional next target.machine) := by
  obtain ⟨targetOffset,rfl⟩ := call_form offset next form
  have retained := (rigid_shape index bound _ _ sourceShape targetShape rfl).1
  apply JointOrigins.call _ _ run.a.frames _ row source.machine target.machine offset targetOffset
    pair.sourceOrigins pair.targetOrigins ?_ ?_ edge successor member
  · rw [coordinate]
    exact ControlExecution.source_link _ _ source.machine index pair.sourcePC
  · rw [coordinate]
    exact ControlExecution.target_link _ _ target.machine index bound retained pair.targetPC

theorem saved_link_origins (run : Run) (source target : FragmentV1Machine.State) (context index : Nat)
    (pair : MachinePair run context index source target) (row : Demand.Row) (load : Bool) (offset : Addr) (next : Option Instr)
    (values result : Symbolic.Pair)
    (sourceShape : Position.source index = .memory load .x 30 6 (.offset offset))
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (forms : Links.forms index = true)
    (edge : Links.edgeCheck (Links.atRow context index) row (.memory load .x 30 6 (.offset offset)) = true)
    (checked : Symbolic.step index row.out (.memory load .x 30 6 (.offset offset)) next values = some result)
    (successor : Nat × Nat) (member : successor ∈ (Demand.Row.successors row)) :
    (Links.atRow successor.1 successor.2).reachable = true ∧
      LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30)) run.a.frames
        (Links.atRow successor.1 successor.2) (Arm64.exec (.memory load .x 30 6 (.offset offset)) source.machine) ∧
      LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames
        (Links.atRow successor.1 successor.2) (JointInterpretation.optional next target.machine) := by
  have sourceForm := LinkForms.source index load offset sourceShape forms
  have nextEq : next = some (.memory load .x 30 6 (.offset offset)) := by
    rw [targetShape,sourceForm.1,sourceForm.2.1,sourceShape]
    rfl
  rw [nextEq] at checked ⊢
  obtain ⟨left,right,leftRun,_rightRun⟩ := paired_runs _ _ values result checked
  obtain ⟨register,slot,_size,_rt,offsetEq⟩ := private_operation load .x 30 offset values.source left leftRun
  rw [offsetEq] at edge ⊢
  simp only [JointInterpretation.optional]
  cases load with
  | true =>
    exact JointOrigins.load _ _ run.a.frames _ row source.machine target.machine slot pair.sourceOrigins pair.targetOrigins
      pair.sourceBase pair.targetBase edge successor member
  | false =>
    exact JointOrigins.store _ _ run.a.frames _ row source.machine target.machine slot pair.sourceOrigins pair.targetOrigins
      pair.sourceBase pair.targetBase run.entry.frameNoWrap edge successor member

#print axioms call_origins
#print axioms saved_link_origins
end SClean.Split.Memory.Cleanup
