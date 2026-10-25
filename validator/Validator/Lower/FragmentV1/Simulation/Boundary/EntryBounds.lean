import Validator.Lower.FragmentV1.Simulation.Boundary.EntrySyntax

/-!
[inferred] Bounds and read-source identities for every physical prologue
block. These are consequences of allocation validity and concrete lookups;
they include no machine execution premise.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — authorize every ingress access within the private frame.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Certificate Recipe
set_option Elab.async false

theorem home_member (frame : FunctionFrame) (name : Name) (location : Home)
    (h : home frame name = .ok location) : location ∈ frame.homes := by
  unfold home requireSome at h
  cases hf : frame.homes.find? (·.name == name) with
  | none => simp [hf] at h
  | some actual =>
    have he : actual = location := by simpa [hf] using h
    subst actual
    exact List.mem_of_find?_eq_some hf

theorem descriptor_member (frame : FunctionFrame) (name : Name) (location : DescriptorHome)
    (h : descriptor frame name = .ok location) : location ∈ frame.descriptors := by
  unfold descriptor requireSome at h
  cases hf : frame.descriptors.find? (·.name == name) with
  | none => simp [hf] at h
  | some actual =>
    have he : actual = location := by simpa [hf] using h
    subst actual
    exact List.mem_of_find?_eq_some hf

structure PreparationLaws (p : Program) {candidate : AllocationCandidate} {image : Image}
    (entry : EntrySyntax p candidate image) : Prop where
  captureBounds : ∀ slot ∈ rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink),
    slot.2+8 ≤ p.entry.frameBytes
  beforeBounds : ∀ op ∈ entry.homes.beforeLevels, op.target+8 ≤ p.entry.frameBytes
  beforeSources : ∀ op ∈ entry.homes.beforeLevels, ∀ source, op.source = some source →
    ∃ r, (r,source) ∈ rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink)
  levelBounds : ∀ slot ∈ entry.homes.levelSlots, slot.2+8 ≤ p.entry.frameBytes
  savedBounds : entry.homes.savedBase.target+8 ≤ p.entry.frameBytes
  savedSource : ∀ source, entry.homes.savedBase.source = some source →
    ∃ r, (r,source) ∈ rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink)
  zeroBounds : ∀ slot ∈ zeroSlots entry.ctx.fn entry.ctx.frame, slot.2+8 ≤ p.entry.frameBytes
  reloadSources : ∀ slot ∈ reloadHomeSlots entry.ctx.frame entry.homes.logicalLength ++
      reloadHomeSlots entry.ctx.frame entry.homes.tokenCapacity,
    ∃ r, (r,slot.2) ∈ rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink)
  reloadRegisters : ∀ slot ∈ reloadHomeSlots entry.ctx.frame entry.homes.logicalLength ++
      reloadHomeSlots entry.ctx.frame entry.homes.tokenCapacity, slot.1 ≠ 6

theorem preparation_laws (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image) : PreparationLaws p entry := by
  obtain ⟨_,_,hframes,_⟩ := h.allocation
  obtain ⟨h80,_,_,hbound,htemps,hslots,_,_,hregs,_⟩ := hframes entry.ctx.frame entry.frameMember
  have bound (offset : Nat) (hm : offset ∈ entry.ctx.frame.slots) :
      entry.ctx.frame.offset+offset+8 ≤ p.entry.frameBytes := by
    have := (hslots offset hm).2
    omega
  have homeBound (location : Home) (hm : location ∈ entry.ctx.frame.homes) :
      entry.ctx.frame.offset+location.offset+8 ≤ p.entry.frameBytes :=
    bound location.offset (by
      simp only [FunctionFrame.slots,List.append_assoc,List.mem_append]
      exact Or.inl (List.mem_map.mpr ⟨location,hm,rfl⟩))
  have baseBound (location : DescriptorHome) (hm : location ∈ entry.ctx.frame.descriptors) :
      entry.ctx.frame.offset+location.baseOffset+8 ≤ p.entry.frameBytes :=
    bound location.baseOffset (by
      simp only [FunctionFrame.slots,List.append_assoc,List.mem_append]
      exact Or.inr (Or.inl (List.mem_flatMap.mpr ⟨location,hm,by simp⟩)))
  have lengthBound (location : DescriptorHome) (hm : location ∈ entry.ctx.frame.descriptors) :
      entry.ctx.frame.offset+location.lengthOffset+8 ≤ p.entry.frameBytes :=
    bound location.lengthOffset (by
      simp only [FunctionFrame.slots,List.append_assoc,List.mem_append]
      exact Or.inr (Or.inl (List.mem_flatMap.mpr ⟨location,hm,by simp⟩)))
  have hn := home_member _ _ _ entry.homes.logicalLengthLookup
  have hc := home_member _ _ _ entry.homes.tokenCapacityLookup
  have hs := descriptor_member _ _ _ entry.homes.sourceLookup
  have ht := descriptor_member _ _ _ entry.homes.tokensLookup
  have hr := descriptor_member _ _ _ entry.homes.refusalsLookup
  have hl := descriptor_member _ _ _ entry.homes.levelsLookup
  have hv := descriptor_member _ _ _ entry.homes.savedLookup
  have argBound : ∀ j, entry.homes.arguments j+8 ≤ p.entry.frameBytes := by
    intro j
    have hj : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 := by omega
    rcases hj with rfl | rfl | rfl | rfl | rfl | rfl | rfl
    · exact baseBound _ hs
    · exact homeBound _ hn
    · exact baseBound _ ht
    · exact homeBound _ hc
    · exact baseBound _ hr
    · exact baseBound _ hl
    · apply bound
      have hi : 63 < entry.ctx.frame.temporaries.length := by omega
      have hm : entry.ctx.frame.temporaries[63]'hi ∈ entry.ctx.frame.temporaries := List.getElem_mem hi
      have hm' : entry.ctx.frame.temporaries[63]! ∈ entry.ctx.frame.temporaries := by
        simpa only [List.getElem!_eq_getElem?_getD,List.getElem?_eq_getElem hi,Option.getD_some] using hm
      simp only [FunctionFrame.slots,List.append_assoc,List.mem_append]
      exact Or.inr (Or.inr (Or.inr (Or.inl hm')))
  have linkBound : entry.ctx.frame.offset+entry.ctx.frame.savedLink+8 ≤ p.entry.frameBytes :=
    bound _ (by simp [FunctionFrame.slots])
  have capBound := rawSave_bound p entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink)
    (by omega) argBound linkBound
  have arg1 : (1,entry.ctx.frame.offset+entry.homes.logicalLength.offset) ∈
      rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink) :=
    rawSave_arg entry.homes.arguments _ 1
  have arg3 : (3,entry.ctx.frame.offset+entry.homes.tokenCapacity.offset) ∈
      rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink) :=
    rawSave_arg entry.homes.arguments _ 3
  have arg5 : (5,entry.ctx.frame.offset+entry.homes.levels.baseOffset) ∈
      rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink) :=
    rawSave_arg entry.homes.arguments _ 5
  refine ⟨capBound, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro op hm
    simp only [EntryHomes.beforeLevels,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · exact lengthBound _ hs
    · exact lengthBound _ ht
    · exact lengthBound _ hr
  · intro op hm source hsource
    simp only [EntryHomes.beforeLevels,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · have he : _ = source := Option.some.inj hsource
      subst source
      exact ⟨1,arg1⟩
    · have he : _ = source := Option.some.inj hsource
      subst source
      exact ⟨3,arg3⟩
    · contradiction
  · intro slot hm
    simp only [EntryHomes.levelSlots,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact lengthBound _ hl
    · exact lengthBound _ hv
  · exact baseBound _ hv
  · intro source hsource
    have he : _ = source := Option.some.inj hsource
    subst source
    exact ⟨5,arg5⟩
  · intro slot hm
    obtain ⟨location,hloc,rfl⟩ := List.mem_map.mp hm
    exact homeBound location (List.mem_filter.mp hloc).1
  · intro slot hm
    rcases List.mem_append.mp hm with hm | hm
    · obtain ⟨r,_,rfl⟩ := List.mem_map.mp hm
      exact ⟨1,arg1⟩
    · obtain ⟨r,_,rfl⟩ := List.mem_map.mp hm
      exact ⟨3,arg3⟩
  · intro slot hm
    rcases List.mem_append.mp hm with hm | hm
    · obtain ⟨r,hr,rfl⟩ := List.mem_map.mp hm
      have hreg : entry.homes.logicalLength.register = some r := by simpa using hr
      have := (hregs _ hn r hreg).1
      change r ≠ (6 : Fin 31)
      intro he
      have hval : r.val = 6 := congrArg Fin.val he
      omega
    · obtain ⟨r,hr,rfl⟩ := List.mem_map.mp hm
      have hreg : entry.homes.tokenCapacity.register = some r := by simpa using hr
      have := (hregs _ hc r hreg).1
      change r ≠ (6 : Fin 31)
      intro he
      have hval : r.val = 6 := congrArg Fin.val he
      omega

#print axioms preparation_laws
end Validator.Lower.FragmentV1.Simulation.Boundary
