import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.PrivateStore
import S4Homes.Recipe.CallRows.CallEntry.Ready

/-!
[observed] Port of S3 store-window framing, using the configured builder and full slots.
-- @ref LLP 0002.003#118-s4-the-route — capture the callee's incoming link without touching callers.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
set_option backward.isDefEq.respectTransparency false

theorem argument_store_liveSlotsSame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (offset : Nat) (slot : offset ∈ callee.slots) (rt : Fin 31) (scratch : rt ≠ 17) :
    LiveSlotsSame image a ir s (Word.execute (compactMemoryAt false .x rt 6 (callee.offset + offset)) s) := by
  obtain ⟨_, related⟩ := data
  intro frame active layout lm function protectedOffset protectedSlot
  apply store_slotSame a s rt _ _ related.frameBase scratch
  apply allocation_slot_separate p image.allocation static.allocation a.frames related.artifactEntry.frameNoWrap
    layout callee lm member ?_ protectedOffset offset (live_is_slot layout protectedOffset protectedSlot) slot
  intro equal
  exact fresh frame active ((congrArg FunctionFrame.function equal.symm).trans function)
theorem register_store_window (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (whole : FragmentV1Alloc.BuildState) (labels all : FragmentV1Alloc.Labels) (bytes : Nat)
    (gathered : FragmentV1Alloc.gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : FragmentV1Alloc.withPools labels image.poolOffsets = .ok all)
    (resolved : FragmentV1Alloc.resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (rt : Fin 31) (nonScratch : rt ≠ 17) (offset : Nat) (slot : offset ∈ callee.slots) (start finish : Nat)
    (window : Window whole (FragmentV1Alloc.slot false rt callee offset) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x rt ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) ∧
      (∀ previous ∈ callee.slots, previous ≠ offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t ∧ (∀ r : Fin 31, r ≠ 17 → t.machine.x r = s.machine.x r) := by
  have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
  obtain ⟨finishAt, aligned, _, instructions⟩ := ActionSliceAt.code image labels all _ start finish _
    (R3.action_memoryAt false .x rt 6 (callee.offset + offset)) slice
  obtain ⟨ghostPC, original⟩ := data
  have located := Simulation.Expressions.located_slice image a s start _ (compactMemoryAt_linear _ _ _ _ _)
    instructions aligned original.snapshot.1 pc
  obtain ⟨t, same, segment, tData, stored, initialized⟩ := encoded_argument_store p candidate image static a ir s
    ⟨ghostPC, original⟩ callee member fresh offset slot rt nonScratch located
  refine ⟨t, segment, tData, ?_, stored, initialized, ?_, ?_, ?_⟩
  · rw [same, Word.execute_machine, linear_pc _ _ (compactMemoryAt_linear _ _ _ _ _), pc, finishAt]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  · intro previous hp different
    rw [same]
    exact store_slotSame a s rt _ _ original.frameBase nonScratch
      (allocation_local_slot_separate p image.allocation static.allocation a.frames original.artifactEntry.frameNoWrap
        callee member previous offset hp slot different)
  · rw [same]
    exact argument_store_liveSlotsSame p candidate image static a ir s ⟨ghostPC, original⟩
      callee member fresh offset slot rt nonScratch
  · intro r different
    rw [same, Word.execute_machine]
    exact compactMemoryAt_store_other s.machine .x rt 6 r _ (by decide) different

#print axioms register_store_window
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
