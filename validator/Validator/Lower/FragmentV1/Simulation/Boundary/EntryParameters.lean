import Validator.Lower.FragmentV1.Simulation.Boundary.EntrySaves

/-!
[inferred] Post-capture stores exclude the two scalar parameter homes. Their
full slots retain the actual ABI values through descriptor initialization,
nonparameter zeroing and final register reloads.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — relate source entry parameters to their captured machine homes.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

theorem zero_parameter_names (p : Program) (candidate : AllocationCandidate) (image : Image)
    (entry : EntrySyntax p candidate image) (home : Home)
    (hm : home ∈ entry.ctx.frame.homes.filter (fun home => !isParameter entry.ctx.fn home)) :
    home.name ≠ entry.homes.logicalLength.name ∧ home.name ≠ entry.homes.tokenCapacity.name := by
  have hn := lookup_home_name _ _ _ entry.homes.logicalLengthLookup
  have hc := lookup_home_name _ _ _ entry.homes.tokenCapacityLookup
  have guard := (List.mem_filter.mp hm).2
  unfold isParameter at guard
  rw [entry.parameters] at guard
  simp only [List.any_cons,List.any_nil,Bool.false_or,Bool.or_false,
    Bool.not_eq_true,Bool.or_eq_false_iff,beq_eq_false_iff_ne] at guard
  simp at guard
  rw [hn,hc]
  exact ⟨Ne.symm guard.1,Ne.symm guard.2⟩

theorem preparation_write_parameter_owner (p : Program) (candidate : AllocationCandidate) (image : Image)
    (entry : EntrySyntax p candidate image) (target : Nat) (hm : target ∈ preparationWrites entry.homes) :
    ∃ slot ∈ ownedSlots entry.ctx.frame,
      slot.1 ≠ .home entry.homes.logicalLength.name ∧ slot.1 ≠ .home entry.homes.tokenCapacity.name ∧
      target = entry.ctx.frame.offset+slot.2 := by
  have ownedLength (home : DescriptorHome) (hm : home ∈ entry.ctx.frame.descriptors) :
      ∃ slot ∈ ownedSlots entry.ctx.frame,
        slot.1 ≠ .home entry.homes.logicalLength.name ∧ slot.1 ≠ .home entry.homes.tokenCapacity.name ∧
        entry.ctx.frame.offset+home.lengthOffset = entry.ctx.frame.offset+slot.2 :=
    ⟨(.descriptorLength home.name,home.lengthOffset),descriptor_length_owned _ _ hm,by simp⟩
  simp only [preparationWrites,List.append_assoc,List.mem_append] at hm
  rcases hm with hm | hm | hm | hm
  · obtain ⟨op,hmem,rfl⟩ := List.mem_map.mp hm
    simp only [EntryHomes.beforeLevels,List.mem_cons,List.not_mem_nil,or_false] at hmem
    rcases hmem with rfl | rfl | rfl
    · exact ownedLength _ (descriptor_member _ _ _ entry.homes.sourceLookup)
    · exact ownedLength _ (descriptor_member _ _ _ entry.homes.tokensLookup)
    · exact ownedLength _ (descriptor_member _ _ _ entry.homes.refusalsLookup)
  · obtain ⟨slot,hs,rfl⟩ := List.mem_map.mp hm
    simp only [EntryHomes.levelSlots,List.mem_cons,List.not_mem_nil,or_false] at hs
    rcases hs with rfl | rfl
    · exact ownedLength _ (descriptor_member _ _ _ entry.homes.levelsLookup)
    · exact ownedLength _ (descriptor_member _ _ _ entry.homes.savedLookup)
  · have he := List.mem_singleton.mp hm
    subst target
    exact ⟨(.descriptorBase entry.homes.saved.name,entry.homes.saved.baseOffset),
      descriptor_base_owned _ _ (descriptor_member _ _ _ entry.homes.savedLookup),
      by simp [EntryHomes.savedBase,DescriptorInit.Op.target]⟩
  · obtain ⟨slot,hs,rfl⟩ := List.mem_map.mp hm
    obtain ⟨home,hh,rfl⟩ := List.mem_map.mp hs
    obtain ⟨hn,hc⟩ := zero_parameter_names p candidate image entry home hh
    exact ⟨(.home home.name,home.offset),home_owned _ _ (List.mem_filter.mp hh).1,by simpa using And.intro hn hc⟩

attribute [local irreducible] preparationCode Word.execute capture Lower.execList DescriptorInit.Separate SlotInitialized

theorem preparation_parameter_values (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    let body := Word.execute (preparationCode entry.homes) (lift p a raw)
    (SlotInitialized body (homeAddress a entry.ctx.frame entry.homes.logicalLength) ∧
      body.machine.mem.readLE (homeAddress a entry.ctx.frame entry.homes.logicalLength) 8 = BitVec.ofNat 64 a.n) ∧
    (SlotInitialized body (homeAddress a entry.ctx.frame entry.homes.tokenCapacity) ∧
      body.machine.mem.readLE (homeAddress a entry.ctx.frame entry.homes.tokenCapacity) 8 = BitVec.ofNat 64 a.tokenCapacity) := by
  have hb : raw.x 6 = a.frames := he.2.2.2.2.2.2.2.2
  have disjoint := raw_capture_disjoint p candidate image h entry a raw.mem ir ha.frameNoWrap hir
  obtain ⟨_,_,_,hbound,_,hslots,hgap,_⟩ := h.allocation.2.2.1 entry.ctx.frame entry.frameMember
  have hwrap : a.frames.toNat+entry.ctx.frame.offset+entry.ctx.frame.bytes ≤ 2^64 := by
    have nowrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64 := ha.frameNoWrap
    omega
  have hbounds : ∀ offset ∈ entry.ctx.frame.slots, offset+8 ≤ entry.ctx.frame.bytes :=
    fun offset hm => (hslots offset hm).2
  have param (home : Home) (hm : home ∈ entry.ctx.frame.homes)
      (hn : home.name = entry.homes.logicalLength.name ∨ home.name = entry.homes.tokenCapacity.name)
      (r : Fin 31) (hcap : (r,entry.ctx.frame.offset+home.offset) ∈
        rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink)) :
      SlotInitialized (Word.execute (preparationCode entry.homes) (lift p a raw)) (homeAddress a entry.ctx.frame home) ∧
      (Word.execute (preparationCode entry.homes) (lift p a raw)).machine.mem.readLE
        (homeAddress a entry.ctx.frame home) 8 = raw.x r := by
    have protect : ∀ target ∈ preparationWrites entry.homes,
        DescriptorInit.Separate a.frames (entry.ctx.frame.offset+home.offset) target := by
      intro target ht
      obtain ⟨slot,hs,hn',hc',rfl⟩ := preparation_write_parameter_owner p candidate image entry target ht
      have ne : (SlotOwner.home home.name,home.offset).1 ≠ slot.1 := by
        rcases hn with hn | hn
        · simpa only [hn] using Ne.symm hn'
        · simpa only [hn] using Ne.symm hc'
      exact ownedSlots_separate entry.ctx.frame a.frames hwrap hbounds hgap (.home home.name,home.offset) slot
        (home_owned _ _ hm) hs ne
    have init := preparation_capture_initialized entry.homes (lift p a raw) (r,entry.ctx.frame.offset+home.offset) hcap
    have captured := capture_value _ raw a.frames hb disjoint (rawSaveSlots_no_scratch _ _)
      (r,entry.ctx.frame.offset+home.offset) hcap
    have frame := preparation_capture_frame p candidate image h entry a raw (entry.ctx.frame.offset+home.offset) hb protect
    refine ⟨?_,?_⟩
    · simpa only [homeAddress,show (lift p a raw).machine.x 6 = a.frames from hb] using init
    · rw [Word.execute_machine]
      exact frame.trans captured
  have hn := param entry.homes.logicalLength (home_member _ _ _ entry.homes.logicalLengthLookup)
    (Or.inl rfl) 1 (rawSave_arg entry.homes.arguments _ 1)
  have hc := param entry.homes.tokenCapacity (home_member _ _ _ entry.homes.tokenCapacityLookup)
    (Or.inr rfl) 3 (rawSave_arg entry.homes.arguments _ 3)
  exact ⟨⟨hn.1,hn.2.trans he.2.2.2.1⟩,⟨hc.1,hc.2.trans he.2.2.2.2.2.1⟩⟩

#print axioms preparation_parameter_values
end Validator.Lower.FragmentV1.Simulation.Boundary
