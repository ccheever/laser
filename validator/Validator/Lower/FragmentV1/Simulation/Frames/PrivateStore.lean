import Validator.Lower.FragmentV1.Simulation.Frames.DataMemory
import Validator.Lower.FragmentV1.Simulation.Frames.ReloadExecution

/-!
[inferred] A full parameter-slot store changes only its eight private bytes.
Checked placement separates a newly called function from every active frame;
the source contract separates the private arena from every public region.
-- @ref LLP 0002.003#34-producers — preserve the caller data relation during actual argument stores.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem compactStore_outside (s : FragmentV1Machine.State) (rt base : Fin 31) (offset : Nat)
    (nonbase : base ≠ 17) (nonsource : rt ≠ 17) (addr : Addr)
    (outside : ∀ j, j < 8 → addr ≠ s.machine.x base + BitVec.ofNat 64 offset + BitVec.ofNat 64 j) :
    (Word.execute (compactMemoryAt false .x rt base offset) s).machine.mem addr = s.machine.mem addr ∧
    (Word.execute (compactMemoryAt false .x rt base offset) s).initialized addr = s.initialized addr := by
  refine ⟨?_, ?_⟩
  · rw [Word.execute_machine, compactMemoryAt_store _ _ _ _ _ (by decide) nonbase nonsource]
    exact Showcase.writeLE_frame _ _ _ _ _ outside
  · unfold compactMemoryAt
    split
    · change (Word.exec (.memory false .x (reg rt) (reg base) (.offset (BitVec.ofNat 64 offset))) s).initialized addr = _
      apply exec_initialized_outside
      intro start bytes member j bound
      obtain ⟨rfl, rfl⟩ := (List.mem_singleton.mp member)
      simpa only [Arm64.address, read_reg] using outside j bound
    · rw [Word.execute_append]
      let middle := Word.execute (compactAddress 17 base offset) s
      have address : middle.machine.x 17 = s.machine.x base + BitVec.ofNat 64 offset := by
        rw [Word.execute_machine]
        exact compactAddress_value _ _ _ _ nonbase
      have initialized : middle.initialized = s.initialized := execute_no_stores _ _ (compactAddress_no_stores 17 base offset)
      change (Word.exec (.memory false .x (reg rt) (reg 17) (.offset 0)) middle).initialized addr = _
      rw [← initialized]
      apply exec_initialized_outside
      intro start bytes member j bound
      obtain ⟨rfl, rfl⟩ := (List.mem_singleton.mp member)
      have zero (x : Addr) : x + (0 : Addr) = x := BitVec.add_zero x
      simpa only [Arm64.address, read_reg, address, zero, Arm64.Size.bytes] using outside j bound

theorem public_private_ne (p : Program) (a : EntryInput) (mem : Mem) (contract : InputContract p a mem)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64) (offset : Nat)
    (bound : offset + 8 ≤ p.entry.frameBytes) (region : Showcase.FragmentV1.Region) (member : region ∈ entryRegions p a)
    (role : region.role ≠ .frames) (addr : Addr) (inside : region.Contains addr) (j : Nat) (hj : j < 8) :
    addr ≠ a.frames + BitVec.ofNat 64 offset + BitVec.ofNat 64 j := by
  have separate := privateFrameRegion_disjoint contract member role
  intro same
  have address : addr.toNat = a.frames.toNat + (offset+j) := by
    rw [same, BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat a.frames (offset+j) (by omega)]
  dsimp only [Showcase.FragmentV1.Region.Disjoint, privateFrameRegion] at separate
  dsimp only [Showcase.FragmentV1.Region.Contains] at inside
  omega

theorem live_is_slot (layout : FunctionFrame) (offset : Nat) (member : offset ∈ liveSlots layout) :
    offset ∈ layout.slots := by
  simp only [liveSlots, List.mem_append, List.mem_singleton] at member
  rcases member with (home | descriptor) | link
  · exact List.mem_append_left _ (List.mem_append_left _ (List.mem_append_left _ (List.mem_append_left _ home)))
  · exact List.mem_append_left _ (List.mem_append_left _ (List.mem_append_left _ (List.mem_append_right _ descriptor)))
  · subst offset
    simp [FunctionFrame.slots]

theorem store_slotSame (a : EntryInput) (s : FragmentV1Machine.State) (rt : Fin 31) (offset protectedOffset : Nat)
    (base : s.machine.x 6 = a.frames) (nonScratch : rt ≠ 17)
    (separate : SlotSeparate a.frames protectedOffset offset) :
    SlotSame s (Word.execute (compactMemoryAt false .x rt 6 offset) s) (a.frames + BitVec.ofNat 64 protectedOffset) := by
  have bytes (j : Nat) (hj : j < 8) := compactStore_outside s rt 6 offset (by decide) nonScratch
    (a.frames + BitVec.ofNat 64 protectedOffset + BitVec.ofNat 64 j)
    (fun k hk => by simpa only [base] using separate j hj k hk)
  exact ⟨Lower.readLE_congr _ _ _ _ (fun j hj => (bytes j hj).1), fun j hj => (bytes j hj).2⟩

theorem placed_of_public_agreement (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (bytes : ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr →
      t.machine.mem addr = s.machine.mem addr) : FragmentV1Machine.Placed image.words a.imageBase t.machine.mem := by
  apply Word.placed_of_memory_frame image.words a.imageBase s.machine.mem t.machine.mem related.placed
  intro j hj k hk
  apply bytes ⟨"$image", .constant, a.imageBase, a.imageBytes, 4, false⟩
  · simp [entryRegions]
  · change BufferRole.constant ≠ BufferRole.frames
    decide
  · change a.imageBase.toNat ≤ (a.imageBase + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 k).toNat ∧
      (a.imageBase + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 k).toNat < a.imageBase.toNat + a.imageBytes
    have noWrap := related.artifactEntry.noWrap
    have extent := related.extent
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat a.imageBase (4*j+k) (by omega)]
    omega

theorem encoded_argument_store (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (offset : Nat) (slot : offset ∈ callee.slots)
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
    apply allocation_slot_separate p image.allocation static.allocation a.frames noWrap
      layout callee hl member ?_ protectedOffset offset (live_is_slot layout protectedOffset hp) slot
    intro equal
    exact fresh frame active ((congrArg FunctionFrame.function equal.symm).trans function)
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

#print axioms encoded_argument_store

end Validator.Lower.FragmentV1.Simulation.Frames
