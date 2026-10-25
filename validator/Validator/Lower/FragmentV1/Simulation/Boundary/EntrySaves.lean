import Validator.Lower.FragmentV1.Simulation.Boundary.EntryPreservation

/-!
[inferred] All post-capture stores target a declared home or descriptor.
Allocation separation therefore preserves LR and the host-save header through
all descriptor setup, full-slot zeroing, and parameter reloads.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge saved-link and saved-host ingress obligations from raw ABI entry.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

theorem preparation_write_owner {ctx : Certificate.Context} (homes : EntryHomes ctx)
    (target : Nat) (hm : target ∈ preparationWrites homes) :
    ∃ slot ∈ ownedSlots ctx.frame, slot.1 ≠ .link ∧ target = ctx.frame.offset+slot.2 := by
  have ownedLength (home : DescriptorHome) (hm : home ∈ ctx.frame.descriptors) :
      ∃ slot ∈ ownedSlots ctx.frame, slot.1 ≠ .link ∧
        ctx.frame.offset+home.lengthOffset = ctx.frame.offset+slot.2 :=
    ⟨(.descriptorLength home.name,home.lengthOffset),descriptor_length_owned _ _ hm,by simp⟩
  simp only [preparationWrites,List.append_assoc,List.mem_append] at hm
  rcases hm with hm | hm | hm | hm
  · obtain ⟨op,hmem,rfl⟩ := List.mem_map.mp hm
    simp only [EntryHomes.beforeLevels,List.mem_cons,List.not_mem_nil,or_false] at hmem
    rcases hmem with rfl | rfl | rfl
    · exact ownedLength homes.source (descriptor_member _ _ _ homes.sourceLookup)
    · exact ownedLength homes.tokens (descriptor_member _ _ _ homes.tokensLookup)
    · exact ownedLength homes.refusals (descriptor_member _ _ _ homes.refusalsLookup)
  · obtain ⟨slot,hs,rfl⟩ := List.mem_map.mp hm
    simp only [EntryHomes.levelSlots,List.mem_cons,List.not_mem_nil,or_false] at hs
    rcases hs with rfl | rfl
    · exact ownedLength homes.levels (descriptor_member _ _ _ homes.levelsLookup)
    · exact ownedLength homes.saved (descriptor_member _ _ _ homes.savedLookup)
  · have he := List.mem_singleton.mp hm
    subst target
    exact ⟨(.descriptorBase homes.saved.name,homes.saved.baseOffset),
      descriptor_base_owned _ _ (descriptor_member _ _ _ homes.savedLookup),by simp [EntryHomes.savedBase,DescriptorInit.Op.target]⟩
  · obtain ⟨slot,hs,rfl⟩ := List.mem_map.mp hm
    obtain ⟨home,hh,rfl⟩ := List.mem_map.mp hs
    exact ⟨(.home home.name,home.offset),home_owned _ _ (List.mem_filter.mp hh).1,by simp⟩

theorem preparation_capture_initialized {ctx : Certificate.Context} (homes : EntryHomes ctx)
    (s : FragmentV1Machine.State) (slot : RegisterSlot)
    (hm : slot ∈ rawSaveSlots homes.arguments (ctx.frame.offset+ctx.frame.savedLink)) :
    SlotInitialized (Word.execute (preparationCode homes) s) (s.machine.x 6+BitVec.ofNat 64 slot.2) := by
  let tail := DescriptorInit.code homes.beforeLevels ++
    compactConstant 0 (BitVec.ofNat 64 ctx.program.entry.levelCount) ++ capture homes.levelSlots ++
    homes.savedBase.code ++ compactConstant 0 0 ++ capture (zeroSlots ctx.fn ctx.frame) ++
    reload (reloadHomeSlots ctx.frame homes.logicalLength ++ reloadHomeSlots ctx.frame homes.tokenCapacity)
  have hcode : preparationCode homes = capture (rawSaveSlots homes.arguments (ctx.frame.offset+ctx.frame.savedLink)) ++ tail := by
    simp only [preparationCode,EntryHomes.ingressCode,tail,List.append_assoc]
  rw [hcode,Word.execute_append]
  intro j hj
  exact Word.execute_initialized tail _ _ (capture_initialized _ s slot hm j hj)

attribute [local irreducible] preparationCode Word.execute capture Lower.execList DescriptorInit.Separate SlotInitialized

theorem preparation_saves (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    let body := Word.execute (preparationCode entry.homes) (lift p a raw)
    SavedLinkRel p image a body [ir.frame] [] ∧
    (∀ (j : Nat) (_hj : j < 10),
      SlotInitialized body (a.frames+BitVec.ofNat 64 (8*j)) ∧
      body.machine.mem.readLE (a.frames+BitVec.ofNat 64 (8*j)) 8 = body.entry.machine.x ⟨19+j,by omega⟩) := by
  let body := Word.execute (preparationCode entry.homes) (lift p a raw)
  change SavedLinkRel p image a body [ir.frame] [] ∧
    (∀ (j : Nat) (_hj : j < 10), SlotInitialized body (a.frames+BitVec.ofNat 64 (8*j)) ∧
      body.machine.mem.readLE (a.frames+BitVec.ofNat 64 (8*j)) 8 = body.entry.machine.x ⟨19+j,by omega⟩)
  have hentry : body.entry.machine = raw := congrArg Snapshot.machine (Word.execute_entry _ _)
  have hb : raw.x 6 = a.frames := he.2.2.2.2.2.2.2.2
  let slots := rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink)
  obtain ⟨h80,_,_,hbound,_,hslots,hgap,_⟩ := h.allocation.2.2.1 entry.ctx.frame entry.frameMember
  have hwrap : a.frames.toNat+entry.ctx.frame.offset+entry.ctx.frame.bytes ≤ 2^64 := by
    have nowrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64 := ha.frameNoWrap
    omega
  have hbounds : ∀ offset ∈ entry.ctx.frame.slots, offset+8 ≤ entry.ctx.frame.bytes :=
    fun offset hm => (hslots offset hm).2
  have hdisjoint := raw_capture_disjoint p candidate image h entry a raw.mem ir ha.frameNoWrap hir
  have captured (slot : RegisterSlot) (hm : slot ∈ slots) :
      (Lower.execList (capture slots) raw).mem.readLE (a.frames+BitVec.ofNat 64 slot.2) 8 = raw.x slot.1 :=
    capture_value slots raw a.frames hb hdisjoint (rawSaveSlots_no_scratch _ _) slot hm
  have initialized (slot : RegisterSlot) (hm : slot ∈ slots) :
      SlotInitialized body (a.frames+BitVec.ofNat 64 slot.2) := by
    simpa only [show (lift p a raw).machine.x 6 = a.frames from hb] using
      preparation_capture_initialized entry.homes (lift p a raw) slot hm
  have linkMember : (SlotOwner.link,entry.ctx.frame.savedLink) ∈ ownedSlots entry.ctx.frame := by simp [ownedSlots]
  have linkFrame : ∀ target ∈ preparationWrites entry.homes,
      DescriptorInit.Separate a.frames (entry.ctx.frame.offset+entry.ctx.frame.savedLink) target := by
    intro target hm
    obtain ⟨slot,hs,hn,rfl⟩ := preparation_write_owner entry.homes target hm
    exact ownedSlots_separate entry.ctx.frame a.frames hwrap hbounds hgap (.link,entry.ctx.frame.savedLink) slot linkMember hs (Ne.symm hn)
  have hostFrame (host : Fin 10) : ∀ target ∈ preparationWrites entry.homes,
      DescriptorInit.Separate a.frames (8*host.val) target := by
    intro target hm
    obtain ⟨slot,hs,_,rfl⟩ := preparation_write_owner entry.homes target hm
    have sm : slot.2 ∈ entry.ctx.frame.slots := by
      rw [← ownedSlots_offsets]
      exact List.mem_map.mpr ⟨slot,hs,rfl⟩
    have bound := hbounds slot.2 sm
    unfold DescriptorInit.Separate
    intro i hi j hj heq
    have hn := host.isLt
    have hl : (a.frames+BitVec.ofNat 64 (8*host.val)+BitVec.ofNat 64 i).toNat =
        a.frames.toNat+(8*host.val+i) := by
      rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat _ _ (by omega)]
    have hr : (a.frames+BitVec.ofNat 64 (entry.ctx.frame.offset+slot.2)+BitVec.ofNat 64 j).toNat =
        a.frames.toNat+(entry.ctx.frame.offset+slot.2+j) := by
      rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat _ _ (by omega)]
    have heq' := congrArg BitVec.toNat heq
    rw [hl,hr] at heq'
    omega
  have value (slot : RegisterSlot) (hm : slot ∈ slots)
      (hs : ∀ target ∈ preparationWrites entry.homes, DescriptorInit.Separate a.frames slot.2 target) :
      body.machine.mem.readLE (a.frames+BitVec.ofNat 64 slot.2) 8 = raw.x slot.1 := by
    change (Word.execute (preparationCode entry.homes) (lift p a raw)).machine.mem.readLE _ 8 = _
    rw [Word.execute_machine]
    exact (preparation_capture_frame p candidate image h entry a raw slot.2 hb hs).trans (captured slot hm)
  obtain ⟨fn,hfn,hfnName,_,_,_,_,_,_⟩ := entryStart_shape p a raw.mem ir hir
  have fnEq : fn = entry.ctx.fn := Except.ok.inj (hfn.symm.trans entry.root)
  subst fn
  have linkSlot : (30,entry.ctx.frame.offset+entry.ctx.frame.savedLink) ∈ slots := by simp [slots,rawSaveSlots]
  have linkValue := value (30,entry.ctx.frame.offset+entry.ctx.frame.savedLink) linkSlot linkFrame
  have linkInit := initialized (30,entry.ctx.frame.offset+entry.ctx.frame.savedLink) linkSlot
  constructor
  · refine ⟨hfnName.trans entry.rootName,entry.ctx.frame,entry.frameMember,
      entry.frameName.trans hfnName.symm,linkInit,?_⟩
    rw [hentry]
    exact linkValue
  · intro j hj
    have hm := rawSave_host entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink) ⟨j,hj⟩
    have hostValue := value (⟨19+j,by omega⟩,8*j) hm (hostFrame ⟨j,hj⟩)
    have hostInit := initialized (⟨19+j,by omega⟩,8*j) hm
    refine ⟨hostInit,?_⟩
    rw [hentry]
    exact hostValue

#print axioms preparation_capture_initialized
#print axioms preparation_saves
end Validator.Lower.FragmentV1.Simulation.Boundary
