/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallStoreRegister.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedCallStore
import S4Homes.Recipe.CallRows.CallEntry.StoreRegister

/-!
[inferred] Strengthen actual call-entry storage paths with public scope while
retaining the configured source, allocation and complete home-relation proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through private call setup and callee ingress.
-/
namespace SClean.Split.Values.Source.ScopedCall
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.CallEntry
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.CallEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem register_store_window (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (whole : FragmentV1Alloc.BuildState) (labels all : FragmentV1Alloc.Labels) (bytes : Nat)
    (gathered : FragmentV1Alloc.gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : FragmentV1Alloc.withPools labels image.poolOffsets = .ok all)
    (resolved : FragmentV1Alloc.resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (rt : Fin 31) (nonScratch : rt ≠ 17) (offset : Nat) (slot : offset ∈ callee.slots) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (FragmentV1Alloc.slot false rt callee offset) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x rt ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) ∧
      (∀ previous ∈ callee.slots, previous ≠ offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t ∧ (∀ r : Fin 31, r ≠ 17 → t.machine.x r = s.machine.x r) := by
  have slice := S4Homes.Recipe.CallRows.CallEntry.window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
  obtain ⟨finishAt, aligned, _, instructions⟩ := S4Homes.Recipe.CallRows.CallEntry.ActionSliceAt.code image labels all _ start finish _
    (R3.action_memoryAt false .x rt 6 (callee.offset + offset)) slice
  obtain ⟨ghostPC, original⟩ := data
  have located := Simulation.Expressions.located_slice image a s start _ (compactMemoryAt_linear _ _ _ _ _)
    instructions aligned original.snapshot.1 pc
  obtain ⟨t, same, segment, tData, stored, initialized⟩ := encoded_argument_store scopeFrame codeBase p candidate image static smallFrame smallImage a ir s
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
    exact S4Homes.Recipe.CallRows.CallEntry.argument_store_liveSlotsSame p candidate image static a ir s ⟨ghostPC, original⟩
      callee member fresh offset slot rt nonScratch
  · intro r different
    rw [same, Word.execute_machine]
    exact compactMemoryAt_store_other s.machine .x rt 6 r _ (by decide) different

#print axioms register_store_window
end SClean.Split.Values.Source.ScopedCall
