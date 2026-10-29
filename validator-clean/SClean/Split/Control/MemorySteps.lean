import SClean.Split.Control.Invariant
import SClean.JointStore

/-!
[inferred] Common stores preserve the visible bytes needed by later branch
operands. The relation says nothing about dead private payloads.
-- @ref LLP 0002.003#34-producers — retain actual memory equality along control's own execution invariant.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem no_stores_memory (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target)
    (instruction : Arm64.Instr) (targetInstruction : Option Arm64.Instr)
    (sourceNone : ∀ state, Arm64.Conformance.stores instruction state = [])
    (targetNone : ∀ candidate ∈ targetInstruction.toList, ∀ state, Arm64.Conformance.stores candidate state = []) :
    ∀ placement, MachineMemory.EqualOn (MachineMemory.Visible run.a)
      (Word.exec instruction (sources placement)) (optional targetInstruction target) := by
  intro placement
  apply SPromote.MemoryFrame.pair_frame _ _ _ _ _ (heap.memory placement)
    (SPromote.MemoryFrame.no_stores _ instruction (sources placement) (sourceNone _))
  cases targetInstruction with
  | none => intro address _; exact ⟨rfl,rfl⟩
  | some candidate => exact SPromote.MemoryFrame.no_stores _ candidate target (targetNone candidate (List.mem_singleton_self _) _)

theorem store_operands (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair)
    (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (nonframe : base.val ≠ 6) (ordinary : input.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (targetEffects : DemandSound.CheckedEffects targetRow (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (addressEqual : Symbolic.same (values.source base.val) (values.target base.val) = true)
    (valueEqual : Symbolic.same (values.source input.val) (values.target input.val) = true) :
    ∀ placement, (sources placement).machine.x base = target.machine.x base ∧
      (sources placement).machine.x input = target.machine.x input := by
  have sourceNeeds := UnknownDemand.store sourceRow size input base offset nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.store targetRow size input base offset nonframe ordinary targetEffects
  intro placement
  obtain ⟨environment,related,_bases⟩ := meaning placement
  exact ⟨JointValues.register sourceRow.live targetRow.live values environment run.a.frames
    (sources placement).machine target.machine related base sourceNeeds.1 targetNeeds.1 addressEqual,
    JointValues.register sourceRow.live targetRow.live values environment run.a.frames
      (sources placement).machine target.machine related input sourceNeeds.2.1 targetNeeds.2.1 valueEqual⟩

theorem store_memory (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (operands : ∀ placement, (sources placement).machine.x base = target.machine.x base ∧
      (sources placement).machine.x input = target.machine.x input) :
    ∀ placement, MachineMemory.EqualOn (MachineMemory.Visible run.a)
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) (sources placement))
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target) := by
  intro placement
  exact SPromote.MemoryFrame.common_store _ (sources placement) target size input base offset scalar
    (operands placement).1 (operands placement).2 (heap.memory placement)

#print axioms store_memory
end SClean.Split.Control
