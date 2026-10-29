import SClean.Split.Safety.CleanupFacts

/-!
[inferred] Cleanup carries byte equality only on public caller memory,
initialized ghosts on all caller regions, and bytes at separately relocated
readonly pools. Dead private payloads remain unconstrained.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain exactly the memory facts needed for real target accesses.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] SPromote.promotedImage SClean.cleanImage

structure CleanupHeap (run : Run) (source target : FragmentV1Machine.State) : Prop where
  sourceRegions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base)
  targetRegions : target.entry.regions = entryRegions lexerS3 run.a
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  memory : MachineMemory.EqualOn (MachineMemory.Visible run.a) source target
  ghosts : ∀ address, MachineMemory.Ordinary run.a address → source.initialized address = target.initialized address
  pool : ∀ byte, byte < 309 →
    source.machine.mem (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) =
      target.machine.mem (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 byte)
  poolInitialized : ∀ byte, byte < 309 → target.initialized (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 byte) = true

theorem cleanup_heap_initial (run : Run) : CleanupHeap run (ReferenceEntry.state run.a run.base run.target) run.target := by
  have initial := Boundary.initial run.a run.base run.memory run.target run.contract run.machine run.entry run.space
  exact ⟨initial.sourceRegions,initial.targetRegions,initial.sourceBase,initial.targetBase,initial.memory,initial_ghosts run,
    fun byte bound => (initial.pool byte bound).1,fun byte bound => (initial.pool byte bound).2.2⟩

theorem cleanup_frame_ghosts (run : Run) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target) :
    ∀ offset, offset < 25904 → source.initialized (run.a.frames+BitVec.ofNat 64 offset) = target.initialized (run.a.frames+BitVec.ofNat 64 offset) := by
  intro offset bound
  apply heap.ghosts
  refine ⟨privateFrameRegion lexerS3 run.a,by simp [SPromote.ShiftedRegions.fixedRegions],?_⟩
  change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
    (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.frames.toNat+25904
  have nowrap : run.a.frames.toNat+25904 ≤ 2^64 := run.entry.frameNoWrap
  rw [Lower.add_toNat _ offset (by omega)]
  omega

theorem caller_visible (a : EntryInput) (address : Addr) (ordinary : MachineMemory.Ordinary a address)
    (outside : ¬(a.frames.toNat ≤ address.toNat ∧ address.toNat < a.frames.toNat+25904)) :
    MachineMemory.Visible a address := by
  obtain ⟨region,member,inside⟩ := ordinary
  refine ⟨region,member,?_,inside⟩
  intro frames
  simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first | contradiction | exact outside inside

theorem cleanup_data_read (run : Run) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (event : Lower.Access) (range : FixedRange run.a event)
    (data : ∀ byte, byte < event.bytes → SPromote.Boundary.DataByte run.a.frames (BitVec.ofNat 64 run.base) (event.addr+BitVec.ofNat 64 byte)) :
    source.machine.mem.readLE event.addr event.bytes = target.machine.mem.readLE event.addr event.bytes := by
  apply Lower.readLE_congr
  intro byte bound
  exact (heap.memory _ (caller_visible run.a _ (fixed_bytes run.a event range byte bound) (data byte bound).1)).1

theorem optional_pool_initialized (run : Run) (target : FragmentV1Machine.State) (instruction : Option Arm64.Instr)
    (initialized : ∀ byte, byte < 309 → target.initialized (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 byte) = true) :
    ∀ byte, byte < 309 → (execOptional instruction target).initialized (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 byte) = true := by
  intro byte bound
  cases instruction with
  | none => exact initialized byte bound
  | some instruction => exact Word.execute_initialized [instruction] target _ (initialized byte bound)

end SClean.Split.Safety
