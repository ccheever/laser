import SClean.Split.Safety.CleanupHeap

/-!
[inferred] Once the actual target head accesses have been proved safe,
readonly-region immutability carries both relocated pools to the next row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — propagate pool bytes using proved permissions at real stores.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] SPromote.promotedImage SClean.cleanImage

def OptionalSafe (instruction : Option Arm64.Instr) (target : FragmentV1Machine.State) : Prop :=
  ∀ candidate ∈ instruction.toList, ∀ event ∈ Lower.accesses candidate target.machine, AccessAllowed target event

theorem cleanup_pool_preserved (run : Run) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (instruction : Arm64.Instr) (next : Option Arm64.Instr)
    (sourceSafe : ∀ event ∈ Lower.accesses instruction source.machine, AccessAllowed source event)
    (targetSafe : OptionalSafe next target) :
    ∀ byte, byte < 309 →
      (Word.exec instruction source).machine.mem (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) =
        (execOptional next target).machine.mem (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 byte) := by
  have initial := Boundary.initial run.a run.base run.memory run.target run.contract run.machine run.entry run.space
  have sourceContract := ReferenceContract.admitted run.a run.memory run.target run.contract run.machine run.entry run.space
  have sourceCompatible : Word.CompatibleRegions source := by
    rw [Word.CompatibleRegions,heap.sourceRegions]
    exact sourceContract.2.2.2.2.2.2.2.1
  have targetCompatible : Word.CompatibleRegions target := by
    rw [Word.CompatibleRegions,heap.targetRegions]
    exact run.contract.2.2.2.2.2.2.2.1
  let leftRegion : Region := ⟨"$threshold",.constant,BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940,309,1,false⟩
  let rightRegion : Region := ⟨"$threshold",.constant,run.a.imageBase+BitVec.ofNat 64 24108,309,1,false⟩
  have leftMember : leftRegion ∈ source.entry.regions := by
    rw [heap.sourceRegions,ReferenceContract.split]
    exact List.mem_append_right _ (List.mem_cons_of_mem _ List.mem_cons_self)
  have rightMember : rightRegion ∈ target.entry.regions := by
    rw [heap.targetRegions,SPromote.ShiftedRegions.split,PoolGeometry.clean_pools run.a run.target run.entry]
    exact List.mem_append_right _ (List.mem_cons_of_mem _ List.mem_cons_self)
  have leftImmutable := Word.exec_immutable instruction source sourceCompatible sourceSafe
  intro byte bound
  have leftInside := Hoare.CoreRules.region_offset_contains leftRegion initial.sourcePoolNoWrap byte bound
  have left := leftImmutable leftRegion leftMember rfl _ leftInside
  change (Word.exec instruction source).machine.mem
      (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) = source.machine.mem
      (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) at left
  rw [left]
  cases next with
  | none => exact heap.pool byte bound
  | some candidate =>
    have rightImmutable := Word.exec_immutable candidate target targetCompatible (targetSafe candidate (by simp))
    have rightInside := Hoare.CoreRules.region_offset_contains rightRegion initial.targetPoolNoWrap byte bound
    have right := rightImmutable rightRegion rightMember rfl _ rightInside
    change (Word.exec candidate target).machine.mem
        (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 byte) = target.machine.mem
        (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 byte) at right
    change source.machine.mem _ = (Word.exec candidate target).machine.mem _
    rw [right]
    exact heap.pool byte bound

theorem cleanup_heap_advance (run : Run) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (instruction : Arm64.Instr) (next : Option Arm64.Instr)
    (sourceBase : (Word.exec instruction source).machine.x 6 = run.a.frames)
    (targetBase : (execOptional next target).machine.x 6 = run.a.frames)
    (memory : MachineMemory.EqualOn (MachineMemory.Visible run.a) (Word.exec instruction source) (execOptional next target))
    (ghosts : ∀ address, MachineMemory.Ordinary run.a address →
      (Word.exec instruction source).initialized address = (execOptional next target).initialized address)
    (sourceSafe : ∀ event ∈ Lower.accesses instruction source.machine, AccessAllowed source event)
    (targetSafe : OptionalSafe next target) : CleanupHeap run (Word.exec instruction source) (execOptional next target) := by
  refine ⟨heap.sourceRegions,?_,sourceBase,targetBase,memory,ghosts,
    cleanup_pool_preserved run source target heap instruction next sourceSafe targetSafe,
    optional_pool_initialized run target next heap.poolInitialized⟩
  rw [execOptional_entry]
  exact heap.targetRegions

theorem optional_no_stores_frame (domain : Addr → Prop) (target : FragmentV1Machine.State)
    (next : Option Arm64.Instr) (empty : ∀ candidate ∈ next.toList, Arm64.Conformance.stores candidate target.machine = []) :
    ∀ address, domain address → (execOptional next target).machine.mem address = target.machine.mem address ∧
      (execOptional next target).initialized address = target.initialized address := by
  cases next with
  | none => intro _ _; exact ⟨rfl,rfl⟩
  | some instruction => exact SPromote.MemoryFrame.no_stores domain instruction target (empty instruction (by simp))

end SClean.Split.Safety
