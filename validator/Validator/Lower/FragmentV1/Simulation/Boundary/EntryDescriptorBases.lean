import Validator.Lower.FragmentV1.Simulation.Boundary.EntryAssemble

/-!
[inferred] Descriptor derivation writes only the saved-stack base. The four
other public bases retain their captured ABI values throughout the exact
prologue, including wide address materialization and final reloads.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve captured public descriptor bases.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

theorem preparation_write_base_owner {ctx : Certificate.Context} (homes : EntryHomes ctx)
    (name : Name) (hn : name ≠ homes.saved.name)
    (target : Nat) (hm : target ∈ preparationWrites homes) :
    ∃ slot ∈ ownedSlots ctx.frame, SlotOwner.descriptorBase name ≠ slot.1 ∧ target = ctx.frame.offset+slot.2 := by
  have ownedLength (home : DescriptorHome) (hm : home ∈ ctx.frame.descriptors) :
      ∃ slot ∈ ownedSlots ctx.frame, SlotOwner.descriptorBase name ≠ slot.1 ∧
        ctx.frame.offset+home.lengthOffset = ctx.frame.offset+slot.2 :=
    ⟨(.descriptorLength home.name,home.lengthOffset),descriptor_length_owned _ _ hm,by simp⟩
  simp only [preparationWrites,List.append_assoc,List.mem_append] at hm
  rcases hm with hm | hm | hm | hm
  · obtain ⟨op,hmem,rfl⟩ := List.mem_map.mp hm
    simp only [EntryHomes.beforeLevels,List.mem_cons,List.not_mem_nil,or_false] at hmem
    rcases hmem with rfl | rfl | rfl
    · exact ownedLength _ (descriptor_member _ _ _ homes.sourceLookup)
    · exact ownedLength _ (descriptor_member _ _ _ homes.tokensLookup)
    · exact ownedLength _ (descriptor_member _ _ _ homes.refusalsLookup)
  · obtain ⟨slot,hs,rfl⟩ := List.mem_map.mp hm
    simp only [EntryHomes.levelSlots,List.mem_cons,List.not_mem_nil,or_false] at hs
    rcases hs with rfl | rfl
    · exact ownedLength _ (descriptor_member _ _ _ homes.levelsLookup)
    · exact ownedLength _ (descriptor_member _ _ _ homes.savedLookup)
  · have he := List.mem_singleton.mp hm
    subst target
    exact ⟨(.descriptorBase homes.saved.name,homes.saved.baseOffset),
      descriptor_base_owned _ _ (descriptor_member _ _ _ homes.savedLookup),
      by simp [hn,EntryHomes.savedBase,DescriptorInit.Op.target]⟩
  · obtain ⟨slot,hs,rfl⟩ := List.mem_map.mp hm
    obtain ⟨home,hh,rfl⟩ := List.mem_map.mp hs
    exact ⟨(.home home.name,home.offset),home_owned _ _ (List.mem_filter.mp hh).1,by simp⟩

attribute [local irreducible] preparationCode Word.execute capture Lower.execList DescriptorInit.Separate SlotInitialized

theorem preparation_descriptor_base (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir)
    (home : DescriptorHome) (hm : home ∈ entry.ctx.frame.descriptors)
    (hn : home.name ≠ entry.homes.saved.name) (r : Fin 31)
    (hcap : (r,entry.ctx.frame.offset+home.baseOffset) ∈
      rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink)) :
    let body := Word.execute (preparationCode entry.homes) (lift p a raw)
    SlotInitialized body (a.frames+BitVec.ofNat 64 (entry.ctx.frame.offset+home.baseOffset)) ∧
      body.machine.mem.readLE (a.frames+BitVec.ofNat 64 (entry.ctx.frame.offset+home.baseOffset)) 8 = raw.x r := by
  have hb : raw.x 6 = a.frames := he.2.2.2.2.2.2.2.2
  have disjoint := raw_capture_disjoint p candidate image h entry a raw.mem ir ha.frameNoWrap hir
  obtain ⟨_,_,_,hbound,_,hslots,hgap,_⟩ := h.allocation.2.2.1 entry.ctx.frame entry.frameMember
  have hwrap : a.frames.toNat+entry.ctx.frame.offset+entry.ctx.frame.bytes ≤ 2^64 := by
    have nowrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64 := ha.frameNoWrap
    omega
  have protect : ∀ target ∈ preparationWrites entry.homes,
      DescriptorInit.Separate a.frames (entry.ctx.frame.offset+home.baseOffset) target := by
    intro target ht
    obtain ⟨slot,hs,hn',rfl⟩ := preparation_write_base_owner entry.homes home.name hn target ht
    exact ownedSlots_separate entry.ctx.frame a.frames hwrap (fun offset hm => (hslots offset hm).2) hgap
      (.descriptorBase home.name,home.baseOffset) slot (descriptor_base_owned _ _ hm) hs hn'
  have init := preparation_capture_initialized entry.homes (lift p a raw) (r,entry.ctx.frame.offset+home.baseOffset) hcap
  have captured := capture_value _ raw a.frames hb disjoint (rawSaveSlots_no_scratch _ _)
    (r,entry.ctx.frame.offset+home.baseOffset) hcap
  have frame := preparation_capture_frame p candidate image h entry a raw (entry.ctx.frame.offset+home.baseOffset) hb protect
  refine ⟨?_,?_⟩
  · simpa only [show (lift p a raw).machine.x 6 = a.frames from hb] using init
  · rw [Word.execute_machine]
    exact frame.trans captured

theorem public_base_names (p : Program) (candidate : AllocationCandidate) (image : Image)
    (entry : EntrySyntax p candidate image) (a : EntryInput) (mem : Mem) (ir : Config)
    (hir : entryStart p a mem = .ok ir) :
    entry.homes.source.name ≠ entry.homes.saved.name ∧
    entry.homes.tokens.name ≠ entry.homes.saved.name ∧
    entry.homes.refusals.name ≠ entry.homes.saved.name ∧
    entry.homes.levels.name ≠ entry.homes.saved.name := by
  have names := entryStart_distinct_buffers p a mem ir hir
  simp only [entryBuffers,List.map_append,List.map_cons,List.map_nil] at names
  have publicNames := (List.nodup_append.mp names).1
  simp only [List.nodup_cons,List.mem_cons,List.not_mem_nil,not_false_eq_true,
    List.nodup_nil,and_true,not_or] at publicNames
  rw [lookup_descriptor_name _ _ _ entry.homes.sourceLookup,
    lookup_descriptor_name _ _ _ entry.homes.tokensLookup,
    lookup_descriptor_name _ _ _ entry.homes.refusalsLookup,
    lookup_descriptor_name _ _ _ entry.homes.levelsLookup,
    lookup_descriptor_name _ _ _ entry.homes.savedLookup,entry.program]
  exact ⟨publicNames.1.2.2.2.1,publicNames.2.1.2.2.1,publicNames.2.2.1.2.1,publicNames.2.2.2.1.1⟩

#print axioms preparation_descriptor_base
#print axioms public_base_names
end Validator.Lower.FragmentV1.Simulation.Boundary
