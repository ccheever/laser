import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.MemoryFrame

/-!
[observed] Adapted from S3's frame proof, omitting unconditional home storage.
-- @ref LLP 0002.003#118-s4-the-route — store a full slot in a fresh callee while retaining caller data.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
set_option backward.isDefEq.respectTransparency false

theorem encoded_argument_store (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (offset : Nat) (slot : offset ∈ callee.slots)
    (rt : Fin 31) (scratch : rt ≠ 17)
    (located : Word.Located image (compactMemoryAt false .x rt 6 (callee.offset + offset)) s) :
    ∃ t, t = Word.execute (compactMemoryAt false .x rt 6 (callee.offset + offset)) s ∧
      Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x rt ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) := by
  obtain ⟨pc, related⟩ := data
  have base : s.machine.x 6 = a.frames := related.frameBase
  have noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64 := related.artifactEntry.frameNoWrap
  have region : frameRegion p a ∈ s.entry.regions := by
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  have bound := allocation_slot_bound p image.allocation static.allocation callee member offset slot
  let code := compactMemoryAt false .x rt 6 (callee.offset + offset)
  let t := Word.execute code s
  have publicBytes (r : Showcase.FragmentV1.Region) (hr : r ∈ entryRegions p a) (role : r.role ≠ .frames)
      (addr : Addr) (inside : r.Contains addr) : t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr :=
    compactStore_outside s rt 6 _ (by decide) scratch addr
      (fun j hj => by simpa only [base] using (public_private_ne p a s.entry.machine.mem related.entryContract
        noWrap _ bound r hr role addr inside j hj))
  have same : LiveSlotsSame image a ir s t := by
    intro frame active layout hl function protectedOffset hp
    apply store_slotSame a s rt _ (layout.offset + protectedOffset) base scratch
    apply allocation_slot_separate p image.allocation static.allocation a.frames noWrap
      layout callee hl member ?_ protectedOffset offset (live_is_slot layout protectedOffset hp) slot
    intro equal
    exact fresh frame active ((congrArg FunctionFrame.function equal.symm).trans function)
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  refine ⟨t, rfl, ⟨code, rfl, located, compactSlot_safe p a s rt _ false base region noWrap bound (by simp)⟩,
    ?_, ?_, ?_⟩
  · apply dataRel_memoryFrame p candidate image static a ir (withPC s pc) t related same (Word.execute_entry code s)
      (placed_of_public_agreement p image a ir (withPC s pc) t related
        (fun r hr role addr inside => (publicBytes r hr role addr inside).1)) publicBytes ?_ ?_
      reserved.2.1 reserved.1 reserved.2.2
    · intro j hj
      apply store_slotSame a s rt _ (8*j) base scratch
      have lower : 80 ≤ callee.offset := (static.allocation.2.2.1 callee member).1
      exact slot_separate a.frames p.entry.frameBytes (8*j) (callee.offset+offset) noWrap
        (by omega) bound (Or.inl (by omega))
    · intro layout hl home hm r hr
      have bounds := (allocated_register_bounds p image.allocation static.allocation layout hl home hm r hr).1
      have scratch : r ≠ (17 : Fin 31) := by
        intro equal
        have val := congrArg Fin.val equal
        change r.val = 17 at val
        omega
      rw [Word.execute_machine]
      exact compactMemoryAt_store_other s.machine .x rt 6 r _ (by decide) scratch
  · rw [Word.execute_machine, compactMemoryAt_store _ _ _ _ _ (by decide) (by decide) scratch, base]
    exact readLE_writeLE _ _ 8 _ (by decide)
  · simpa only [base] using compactMemoryAt_initializes s rt 6 (callee.offset + offset) (by decide)

#print axioms encoded_argument_store
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
