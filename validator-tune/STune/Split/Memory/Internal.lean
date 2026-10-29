import STune.Split.Memory.InternalChecks
import STune.Split.Memory.PC
import STune.Split.Memory.ControlShape

-- @ref LLP 0002.003#34-producers — map actual straight-line steps and expose the retained pool ADR.
namespace STune.Split.Memory.Internal
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem selected (index : Nat) (bound : index < 6027) (internal : Checker.internal (Certificate.source index) = true) :
    (Certificate.selected index).toList.all Checker.internal = true := by
  have checked := InternalChecks.checked index bound
  unfold InternalChecks.check at checked
  simp only [Bool.and_eq_true] at checked
  simpa only [internal,Bool.not_true,Bool.false_or] using checked.1

theorem adr_retained (index : Nat) (bound : index < 6027) (page : Bool) (rd : Reg) (offset : Addr)
    (source : Certificate.source index = .adr page rd offset) :
    ∃ word, Certificate.selected index = some word := by
  have checked := InternalChecks.checked index bound
  unfold InternalChecks.check at checked
  simp only [Bool.and_eq_true] at checked
  have retained := checked.2
  rw [source] at retained
  cases actual : Certificate.selected index with
  | none => simp only [actual,Option.isSome_none,Bool.false_eq_true] at retained
  | some word => exact ⟨word,rfl⟩

theorem optional_pc (index : Nat) (bound : index < 6027) (target : FragmentV1Machine.State)
    (internal : Checker.internal (Certificate.source index) = true) :
    (nextState (Certificate.selected index) target).machine.pc =
      target.machine.pc+(if Certificate.kept index then 4 else 0) := by
  have all := selected index bound internal
  cases choice : Certificate.selected index with
  | none =>
    have erased : Certificate.kept index = false := by
      unfold Certificate.selected at choice
      cases kept : Certificate.kept index with
      | false => rfl
      | true => simp only [kept,↓reduceIte] at choice; contradiction
    rw [erased]
    change target.machine.pc = target.machine.pc+0
    bv_omega
  | some word =>
    have present : word ∈ (Certificate.selected index).toList := by simp only [choice,Option.toList_some,List.mem_singleton]
    have wordInternal := List.all_eq_true.mp all word present
    have kept := ControlShape.kept index word choice
    rw [kept]
    exact PC.internal_pc word target.machine wordInternal

theorem next (run : Run) (index next : Nat) (source target : FragmentV1Machine.State)
    (bound : index < 6027) (nextBound : next < 6027) (pair : Machine run index source target)
    (internal : Checker.internal (Certificate.source index) = true)
    (actual : (Word.exec (Certificate.source index) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next)) :
    next = index+1 ∧
    (nextState (Certificate.selected index) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next) ∧
    next ∈ (ScalarReplay.site index).next := by
  obtain ⟨same,mapped⟩ := PC.sequential run.a.imageBase index next bound nextBound source.machine target.machine
    (Arm64.exec (Certificate.source index) source.machine) (nextState (Certificate.selected index) target).machine pair.sourcePC pair.targetPC
    (PC.internal_pc _ _ internal) (optional_pc index bound target internal) actual
  refine ⟨same,mapped,?_⟩
  rw [Edges.checked index bound,PC.internal_successors index _ internal (by omega),same]
  exact List.mem_singleton_self _

end STune.Split.Memory.Internal
