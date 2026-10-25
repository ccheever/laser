import Validator.Lower.FragmentV1.Simulation.Frames.PrivateStore
import Validator.Lower.FragmentV1.Simulation.Frames.ExpressionProtection

/-!
[inferred] A return writes its own result slots while retaining all live homes,
descriptors and links. Allocation separates results from those live slots.
-- @ref LLP 0002.003#34-producers — preserve callee DataRel across canonical eight-byte result stores.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem result_live_separate (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (a : EntryInput)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (layout : FunctionFrame) (member : layout ∈ allocation.frames)
    (offset : Nat) (result : offset ∈ layout.results)
    (protectedOffset : Nat) (live : protectedOffset ∈ liveSlots layout) :
    SlotSeparate a.frames (layout.offset + protectedOffset) (layout.offset + offset) := by
  have checked := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  have shape : layout.slots =
      (layout.homes.map (·.offset) ++ layout.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset])) ++
      (layout.results ++ (layout.temporaries ++ [layout.savedLink])) := by
    simp only [FunctionFrame.slots, List.append_assoc]
  rw [shape] at checked
  have separate : protectedOffset + 8 ≤ offset ∨ offset + 8 ≤ protectedOffset := by
    simp only [liveSlots, List.mem_append, List.mem_singleton] at live
    rcases live with (home | descriptor) | link
    · exact (List.pairwise_append.mp checked).2.2 protectedOffset (List.mem_append_left _ home)
        offset (List.mem_append_left _ result)
    · exact (List.pairwise_append.mp checked).2.2 protectedOffset (List.mem_append_right _ descriptor)
        offset (List.mem_append_left _ result)
    · subst protectedOffset
      exact ((List.pairwise_append.mp (List.pairwise_append.mp checked).2.1).2.2
        offset result layout.savedLink (List.mem_append_right _ (by simp))).symm
  exact slot_separate a.frames p.entry.frameBytes _ _ noWrap
    (allocation_slot_bound p allocation valid layout member protectedOffset (live_is_slot layout protectedOffset live))
    (allocation_slot_bound p allocation valid layout member offset (result_is_slot layout offset result))
    (by rcases separate with h | h <;> omega)

theorem encoded_result_store (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (offset : Nat) (result : offset ∈ callee.results)
    (located : Word.Located image (compactMemoryAt false .x 0 6 (callee.offset + offset)) s) :
    ∃ t, t = Word.execute (compactMemoryAt false .x 0 6 (callee.offset + offset)) s ∧
      Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x 0 ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) := by
  obtain ⟨pc, related⟩ := data
  have base : s.machine.x 6 = a.frames := related.frameBase
  have noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64 := related.artifactEntry.frameNoWrap
  have region : frameRegion p a ∈ s.entry.regions := by
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  have slot := result_is_slot callee offset result
  have bound := allocation_slot_bound p image.allocation static.allocation callee member offset slot
  let code := compactMemoryAt false .x 0 6 (callee.offset + offset)
  let t := Word.execute code s
  have publicBytes (r : Showcase.FragmentV1.Region) (hr : r ∈ entryRegions p a) (role : r.role ≠ .frames)
      (addr : Addr) (inside : r.Contains addr) : t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr :=
    compactStore_outside s 0 6 _ (by decide) (by decide) addr
      (fun j hj => by simpa only [base] using (public_private_ne p a s.entry.machine.mem related.entryContract
        noWrap _ bound r hr role addr inside j hj))
  have same : LiveSlotsSame image a ir s t := by
    intro frame active layout hl function protectedOffset hp
    apply store_slotSame a s 0 _ (layout.offset + protectedOffset) base (by decide)
    by_cases equal : layout = callee
    · subst layout
      exact result_live_separate p image.allocation static.allocation a noWrap callee member
        offset result protectedOffset hp
    · exact allocation_slot_separate p image.allocation static.allocation a.frames noWrap
        layout callee hl member equal protectedOffset offset (live_is_slot layout protectedOffset hp) slot
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  refine ⟨t, rfl, ⟨code, rfl, located, compactSlot_safe p a s 0 _ false base region noWrap bound (by simp)⟩,
    ?_, ?_, ?_⟩
  · apply dataRel_memoryFrame p candidate image static a ir (withPC s pc) t related same (Word.execute_entry code s)
      (placed_of_public_agreement p image a ir (withPC s pc) t related
        (fun r hr role addr inside => (publicBytes r hr role addr inside).1)) publicBytes ?_ ?_
      reserved.2.1 reserved.1 reserved.2.2
    · intro j hj
      apply store_slotSame a s 0 _ (8*j) base (by decide)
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
      exact compactMemoryAt_store_other s.machine .x 0 6 r _ (by decide) scratch
  · rw [Word.execute_machine, compactMemoryAt_store _ _ _ _ _ (by decide) (by decide) (by decide), base]
    exact readLE_writeLE _ _ 8 _ (by decide)
  · simpa only [base] using compactMemoryAt_initializes s 0 6 (callee.offset + offset) (by decide)

#print axioms encoded_result_store

end Validator.Lower.FragmentV1.Simulation.Frames
