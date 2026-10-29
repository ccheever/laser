import SClean.Split.Safety.CleanupOrdinarySafety
import SClean.Split.Safety.ProjectedResources

/-!
[inferred] The frozen cleanup keeps the actual store schedule. Equal public
bytes survive different private payloads; caller initialization follows the
actual written-byte set independently of payload demand.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — propagate real initialized ghosts through the fixed projection.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem cleanup_store_kept (index : Nat) (bound : index < 8985)
    (writes : SafetyShape.writes (Position.source index) = true) :
    Position.kept index = true ∧ targetOption index = some (Position.source index) := by
  have checked := InstructionRows.safety index bound
  simp only [SafetyShape.rowCheck,writes,↓reduceIte,Bool.and_eq_true,decide_eq_true_eq] at checked
  refine ⟨checked.1,?_⟩
  simp only [targetOption,checked.1,↓reduceIte,checked.2]

theorem cleanup_no_store_target (index : Nat) (bound : index < 8985)
    (writes : SafetyShape.writes (Position.source index) = false) :
    ∀ candidate ∈ (targetOption index).toList, SafetyShape.writes candidate = false := by
  intro candidate member
  cases selected : targetOption index with
  | none => rw [selected] at member; contradiction
  | some instruction =>
    rw [selected] at member
    have same : candidate = instruction := List.mem_singleton.mp member
    subst candidate
    have chosen := target_option_some index instruction selected
    have checked := InstructionRows.safety index bound
    simpa only [SafetyShape.rowCheck,writes,Bool.false_eq_true,↓reduceIte,chosen.1,Bool.not_true,
      Bool.false_or,chosen.2,Bool.not_eq_true'] using checked

theorem cleanup_no_stores_memory (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (bound : index < 8985)
    (noWrites : SafetyShape.writes (Position.source index) = false) :
    MachineMemory.EqualOn (MachineMemory.Visible run.a) (Word.exec (Position.source index) source) (execOptional (targetOption index) target) ∧
      (∀ address, MachineMemory.Ordinary run.a address →
        (Word.exec (Position.source index) source).initialized address = (execOptional (targetOption index) target).initialized address) := by
  have left := SafetyShape.no_stores _ noWrites source.machine
  have right : ∀ candidate ∈ (targetOption index).toList, Arm64.Conformance.stores candidate target.machine = [] :=
    fun candidate member => SafetyShape.no_stores candidate (cleanup_no_store_target index bound noWrites candidate member) target.machine
  constructor
  · exact SPromote.MemoryFrame.pair_frame _ source target _ _ heap.memory
      (SPromote.MemoryFrame.no_stores _ _ source left) (optional_no_stores_frame _ target _ right)
  · intro address member
    have sourceFrame := (SPromote.MemoryFrame.no_stores (MachineMemory.Ordinary run.a) _ source left address member).2
    have targetFrame := (optional_no_stores_frame (MachineMemory.Ordinary run.a) target _ right address member).2
    exact sourceFrame.trans ((heap.ghosts address member).trans targetFrame.symm)

theorem cleanup_private_store_memory (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (bound : index < 8985) (input : Fin 31) (slot : Fin 3238)
    (actual : Position.source index = .memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) :
    MachineMemory.EqualOn (MachineMemory.Visible run.a) (Word.exec (Position.source index) source) (execOptional (targetOption index) target) ∧
      (∀ address, MachineMemory.Ordinary run.a address →
        (Word.exec (Position.source index) source).initialized address = (execOptional (targetOption index) target).initialized address) := by
  have kept := cleanup_store_kept index bound (by rw [actual]; rfl)
  rw [kept.2]
  change MachineMemory.EqualOn _ (Word.exec _ source) (Word.exec _ target) ∧ _
  rw [actual]
  constructor
  · exact PrivateFrame.pair run.a run.memory run.contract source target (.store input slot) (.store input slot)
      heap.sourceBase heap.targetBase run.entry.frameNoWrap heap.memory
  · apply ghosts_step (MachineMemory.Ordinary run.a) source target _ _ heap.ghosts
    exact SPromote.MemoryResources.stores source.machine target.machine false .x input 6 _
      (heap.sourceBase.trans heap.targetBase.symm)

theorem cleanup_row_bases (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (bound : index < 8985) :
    (Word.exec (Position.source index) source).machine.x 6 = run.a.frames ∧
      (execOptional (targetOption index) target).machine.x 6 = run.a.frames := by
  constructor
  · exact (ReservedRows.source index bound source.machine).2.1.trans heap.sourceBase
  · cases selected : targetOption index with
    | none => exact heap.targetBase
    | some instruction =>
      have chosen := target_option_some index instruction selected
      have reserved := selected_reserved index bound chosen.1 target.machine
      rw [chosen.2] at reserved
      exact reserved.2.1.trans heap.targetBase

end SClean.Split.Safety
