import Validator.Lower.FragmentV1.Simulation.Frames.BufferArgument
import Validator.Lower.FragmentV1.Simulation.Frames.Ownership

/-!
[inferred] The exact spill-all recipe saves every allocated register at its
own full home slot, including large materialized offsets. Later spills do
not overwrite earlier homes, and only x17 is architectural scratch.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — establish the inactive caller's actual saved register values.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem registerCode_store_other (layout : FunctionFrame) (homes : List Home) (s : Arm64.State)
    (r : Fin 31) (scratch : r ≠ 17) :
    (Lower.execList (registerCode layout false homes) s).x r = s.x r := by
  induction homes generalizing s with
  | nil => rfl
  | cons home homes ih =>
    rw [registerCode_cons]
    cases register : home.register with
    | none => simpa only [List.nil_append] using ih s
    | some q =>
      rw [Lower.execList_append, ih]
      exact compactMemoryAt_store_other _ _ _ _ _ _ (by decide) scratch

theorem allocated_not_scratch (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (home : Home) (hm : home ∈ layout.homes) (r : Fin 31) (register : home.register = some r) : r ≠ 17 := by
  have bounds := (allocated_register_bounds p image.allocation static.allocation layout member home hm r register).1
  intro same
  have val := congrArg Fin.val same
  change r.val = 17 at val
  omega

theorem registerCode_store_slotSame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (homes : List Home)
    (subset : ∀ home ∈ homes, home ∈ layout.homes) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = a.frames) (offset : Nat)
    (separate : ∀ home ∈ homes, ∀ r, home.register = some r →
      SlotSeparate a.frames offset (layout.offset + home.offset)) :
    SlotSame s (Word.execute (registerCode layout false homes) s) (a.frames + BitVec.ofNat 64 offset) := by
  induction homes generalizing s with
  | nil => exact ⟨rfl, by intros; rfl⟩
  | cons home homes ih =>
    rw [registerCode_cons]
    cases register : home.register with
    | none =>
      simpa only [List.nil_append] using ih (fun h hh => subset h (by simp [hh])) s base
        (fun h hh r hr => separate h (by simp [hh]) r hr)
    | some r =>
      rw [Word.execute_append]
      let middle := Word.execute (compactMemoryAt false .x r 6 (layout.offset + home.offset)) s
      have scratch := allocated_not_scratch p candidate image static layout member home (subset home (by simp)) r register
      have first := store_slotSame a s r (layout.offset + home.offset) offset base scratch (separate home (by simp) r register)
      have nextBase : middle.machine.x 6 = a.frames := by
        rw [Word.execute_machine]
        exact (compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (by decide)).trans base
      have tail := ih (fun h hh => subset h (by simp [hh])) middle nextBase
        (fun h hh r hr => separate h (by simp [hh]) r hr)
      exact slotSame_trans s middle _ _ first tail

theorem registerCode_spilled (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (homes : List Home) (subset : ∀ home ∈ homes, home ∈ layout.homes)
    (distinct : homes.Pairwise (fun x y => ∀ r, x.register = some r → y.register ≠ some r))
    (s : FragmentV1Machine.State) (base : s.machine.x 6 = a.frames)
    (home : Home) (hm : home ∈ homes) (r : Fin 31) (register : home.register = some r) :
    (Word.execute (registerCode layout false homes) s).machine.mem.readLE (homeAddress a layout home) 8 = s.machine.x r ∧
      SlotInitialized (Word.execute (registerCode layout false homes) s) (homeAddress a layout home) := by
  induction homes generalizing s with
  | nil => cases hm
  | cons head homes ih =>
    rcases List.mem_cons.mp hm with same | inTail
    · subst head
      rw [registerCode_cons, register, Word.execute_append]
      let middle := Word.execute (compactMemoryAt false .x r 6 (layout.offset + home.offset)) s
      have nextBase : middle.machine.x 6 = a.frames := by
        rw [Word.execute_machine]
        exact (compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (by decide)).trans base
      have tailFrame := registerCode_store_slotSame p candidate image static a layout member homes
        (fun h hh => subset h (by simp [hh])) middle nextBase (layout.offset + home.offset) (by
          intro other ho q hq
          have notSame : other ≠ home := by
            intro equal
            have different := (List.pairwise_cons.mp distinct).1 other ho r register
            exact different (equal ▸ register)
          have offsets : home.offset ≠ other.offset := by
            intro equal
            exact notSame (home_offset_unique p image.allocation static.allocation layout member
              other home (subset other (by simp [ho])) (subset home (by simp)) equal.symm)
          exact allocation_local_slot_separate p image.allocation static.allocation a.frames noWrap layout member
            home.offset other.offset (home_is_slot layout home (subset home (by simp)))
            (home_is_slot layout other (subset other (by simp [ho]))) offsets)
      have saved : middle.machine.mem.readLE (homeAddress a layout home) 8 = s.machine.x r := by
        rw [Word.execute_machine, compactMemoryAt_store _ _ _ _ _ (by decide) (by decide)
          (allocated_not_scratch p candidate image static layout member home (subset home (by simp)) r register), base]
        exact readLE_writeLE _ _ 8 _ (by decide)
      have initialized : SlotInitialized middle (homeAddress a layout home) := by
        simpa only [homeAddress, base] using compactMemoryAt_initializes s r 6 (layout.offset + home.offset) (by decide)
      exact ⟨tailFrame.1.trans saved, slotSame_initialized middle _ _ tailFrame initialized⟩
    · rw [registerCode_cons]
      cases headRegister : head.register with
      | none =>
        simpa only [List.nil_append] using ih (fun h hh => subset h (by simp [hh])) distinct.tail s base inTail
      | some q =>
        rw [Word.execute_append]
        let middle := Word.execute (compactMemoryAt false .x q 6 (layout.offset + head.offset)) s
        have nextBase : middle.machine.x 6 = a.frames := by
          rw [Word.execute_machine]
          exact (compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (by decide)).trans base
        have tail := ih (fun h hh => subset h (by simp [hh])) distinct.tail middle nextBase inTail
        have value : middle.machine.x r = s.machine.x r := by
          rw [Word.execute_machine]
          exact compactMemoryAt_store_other _ _ _ _ _ _ (by decide)
            (allocated_not_scratch p candidate image static layout member home (subset home (by simp [inTail])) r register)
        exact ⟨tail.1.trans value, tail.2⟩

theorem spilled_register_values (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) :
    ∀ home ∈ layout.homes, ∀ r, home.register = some r →
      (Word.execute (registerCode layout false layout.homes) s).machine.mem.readLE (homeAddress a layout home) 8 = s.machine.x r ∧
      SlotInitialized (Word.execute (registerCode layout false layout.homes) s) (homeAddress a layout home) := by
  obtain ⟨_, related⟩ := data
  exact registerCode_spilled p candidate image static a related.artifactEntry.frameNoWrap layout member layout.homes
    (fun _ h => h) (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.2.2 s related.frameBase

theorem registerCode_store_safe (p : Program) (a : EntryInput) (layout : FunctionFrame)
    (homes : List Home) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = a.frames) (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (bound : ∀ home ∈ homes, layout.offset + home.offset + 8 ≤ p.entry.frameBytes) :
    Word.Safe (registerCode layout false homes) s := by
  induction homes generalizing s with
  | nil => trivial
  | cons home homes ih =>
    rw [registerCode_cons]
    cases register : home.register with
    | none => simpa only [List.nil_append] using ih s base region (fun h hh => bound h (by simp [hh]))
    | some r =>
      apply (Word.safe_append _ _ s).mpr
      refine ⟨compactSlot_safe p a s r _ false base region noWrap (bound home (by simp)) (by simp), ?_⟩
      apply ih (Word.execute (compactMemoryAt false .x r 6 (layout.offset + home.offset)) s) ?_ ?_
        (fun h hh => bound h (by simp [hh]))
      · rw [Word.execute_machine]
        exact (compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (by decide)).trans base
      · simpa only [Word.execute_entry] using region

theorem encoded_spill (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (located : Word.Located image (registerCode layout false layout.homes) s) :
    ∃ t, t = Word.execute (registerCode layout false layout.homes) s ∧ Word.Segment image s t ∧
      (∀ home ∈ layout.homes, ∀ r, home.register = some r →
        t.machine.mem.readLE (homeAddress a layout home) 8 = s.machine.x r ∧ SlotInitialized t (homeAddress a layout home)) ∧
      (∀ r, r ≠ (17 : Fin 31) → t.machine.x r = s.machine.x r) ∧
      ∀ other ∈ image.allocation.frames, other ≠ layout → ∀ offset ∈ other.slots,
        SlotSame s t (a.frames + BitVec.ofNat 64 (other.offset + offset)) := by
  obtain ⟨pc, related⟩ := data
  have base : s.machine.x 6 = a.frames := related.frameBase
  refine ⟨Word.execute (registerCode layout false layout.homes) s, rfl, ⟨_, rfl, located, ?_⟩,
    spilled_register_values p candidate image static a ir s ⟨pc, related⟩ layout member, ?_, ?_⟩
  · refine registerCode_store_safe p a layout layout.homes s base ?_ related.artifactEntry.frameNoWrap ?_
    · rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
      exact privateFrameRegion_mem p a
    · intro home hm
      exact allocation_slot_bound p image.allocation static.allocation layout member home.offset (home_is_slot layout home hm)
  · intro r scratch
    rw [Word.execute_machine]
    exact registerCode_store_other layout layout.homes s.machine r scratch
  · intro other ho different offset slot
    apply registerCode_store_slotSame p candidate image static a layout member layout.homes
      (fun _ h => h) s base (other.offset + offset)
    intro home hm r hr
    exact allocation_slot_separate p image.allocation static.allocation a.frames related.artifactEntry.frameNoWrap
      other layout ho member different offset home.offset slot (home_is_slot layout home hm)

#print axioms registerCode_spilled
#print axioms spilled_register_values
#print axioms encoded_spill

end Validator.Lower.FragmentV1.Simulation.Frames
