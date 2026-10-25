import Validator.Lower.FragmentV1.Simulation.Boundary.DescriptorRecipe

/-!
[inferred] Tag each derived descriptor target by its allocation owner. The
five distinct public descriptor names and checked slot separation make all
six targets pairwise disjoint and separate them from captured sources.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge descriptor recipe separation from Static and successful source entry.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

def descriptorTargets {ctx : Certificate.Context} (homes : EntryHomes ctx) : List (SlotOwner × Nat) :=
  [(.descriptorLength homes.source.name,homes.source.lengthOffset),
   (.descriptorLength homes.tokens.name,homes.tokens.lengthOffset),
   (.descriptorLength homes.refusals.name,homes.refusals.lengthOffset),
   (.descriptorLength homes.levels.name,homes.levels.lengthOffset),
   (.descriptorLength homes.saved.name,homes.saved.lengthOffset),
   (.descriptorBase homes.saved.name,homes.saved.baseOffset)]

theorem descriptor_names_distinct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (entry : EntrySyntax p candidate image) (a : EntryInput) (mem : Mem) (ir : Config)
    (hir : entryStart p a mem = .ok ir) :
    [entry.homes.source.name,entry.homes.tokens.name,entry.homes.refusals.name,
      entry.homes.levels.name,entry.homes.saved.name].Nodup := by
  rw [lookup_descriptor_name _ _ _ entry.homes.sourceLookup,
    lookup_descriptor_name _ _ _ entry.homes.tokensLookup,
    lookup_descriptor_name _ _ _ entry.homes.refusalsLookup,
    lookup_descriptor_name _ _ _ entry.homes.levelsLookup,
    lookup_descriptor_name _ _ _ entry.homes.savedLookup,entry.program]
  have names := entryStart_distinct_buffers p a mem ir hir
  simp only [entryBuffers,List.map_append,List.map_cons,List.map_nil] at names
  have prefixNames := (List.nodup_append.mp names).1
  have truncated := prefixNames.sublist (List.take_sublist 5
    [p.entry.source,p.entry.tokens,p.entry.refusals,p.entry.levels,p.entry.saved,p.entry.frameArea])
  exact truncated

theorem descriptorTargets_owned {ctx : Certificate.Context} (homes : EntryHomes ctx) :
    ∀ slot ∈ descriptorTargets homes, slot ∈ ownedSlots ctx.frame := by
  intro slot hm
  simp only [descriptorTargets,List.mem_cons,List.not_mem_nil,or_false] at hm
  rcases hm with rfl | rfl | rfl | rfl | rfl | rfl
  · exact descriptor_length_owned _ _ (descriptor_member _ _ _ homes.sourceLookup)
  · exact descriptor_length_owned _ _ (descriptor_member _ _ _ homes.tokensLookup)
  · exact descriptor_length_owned _ _ (descriptor_member _ _ _ homes.refusalsLookup)
  · exact descriptor_length_owned _ _ (descriptor_member _ _ _ homes.levelsLookup)
  · exact descriptor_length_owned _ _ (descriptor_member _ _ _ homes.savedLookup)
  · exact descriptor_base_owned _ _ (descriptor_member _ _ _ homes.savedLookup)

theorem descriptorTargets_offsets {ctx : Certificate.Context} (homes : EntryHomes ctx) :
    (descriptorOps homes).map (·.target) =
      (descriptorTargets homes).map (fun slot => ctx.frame.offset+slot.2) := rfl

theorem descriptorTargets_distinct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (entry : EntrySyntax p candidate image) (a : EntryInput) (mem : Mem) (ir : Config)
    (hir : entryStart p a mem = .ok ir) :
    (descriptorTargets entry.homes).Pairwise (fun x y => x.1 ≠ y.1) := by
  have names := descriptor_names_distinct p candidate image entry a mem ir hir
  simp only [List.nodup_cons,List.mem_cons,List.not_mem_nil,not_false_eq_true,
    List.nodup_nil,and_true,not_or] at names
  simp [descriptorTargets,List.pairwise_cons,names.1.1,names.1.2.1,names.1.2.2.1,names.1.2.2.2,
    names.2.1.1,names.2.1.2.1,names.2.1.2.2,names.2.2.1.1,names.2.2.1.2,names.2.2.2]

theorem descriptor_separation (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (mem : Mem) (ir : Config)
    (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64) (hir : entryStart p a mem = .ok ir) :
    (descriptorOps entry.homes).Pairwise (fun x y => DescriptorInit.Separate a.frames x.target y.target) ∧
    (∀ op ∈ descriptorOps entry.homes, ∀ previous ∈ descriptorOps entry.homes,
      ∀ source, op.source = some source → DescriptorInit.Separate a.frames source previous.target) := by
  obtain ⟨_,_,_,hbound,_,hslots,hgap,_⟩ := h.allocation.2.2.1 entry.ctx.frame entry.frameMember
  have hwrap : a.frames.toNat+entry.ctx.frame.offset+entry.ctx.frame.bytes ≤ 2^64 := by omega
  have separate (x y : SlotOwner × Nat) (hx : x ∈ ownedSlots entry.ctx.frame) (hy : y ∈ ownedSlots entry.ctx.frame)
      (hne : x.1 ≠ y.1) : DescriptorInit.Separate a.frames (entry.ctx.frame.offset+x.2) (entry.ctx.frame.offset+y.2) :=
    ownedSlots_separate entry.ctx.frame a.frames hwrap (fun off hm => (hslots off hm).2) hgap x y hx hy hne
  have targets : (descriptorTargets entry.homes).Pairwise (fun x y => DescriptorInit.Separate a.frames
      (entry.ctx.frame.offset+x.2) (entry.ctx.frame.offset+y.2)) := by
    apply (descriptorTargets_distinct p candidate image entry a mem ir hir).imp_of_mem
    intro x y hx hy hne
    exact separate x y (descriptorTargets_owned entry.homes x hx) (descriptorTargets_owned entry.homes y hy) hne
  constructor
  · have mapped := List.pairwise_map.mpr targets
    rw [← descriptorTargets_offsets entry.homes] at mapped
    exact List.pairwise_map.mp mapped
  · intro op hop previous hprevious source hsource
    have hm : previous.target ∈ (descriptorTargets entry.homes).map (fun slot => entry.ctx.frame.offset+slot.2) := by
      rw [← descriptorTargets_offsets]
      exact List.mem_map.mpr ⟨previous,hprevious,rfl⟩
    obtain ⟨target,htarget,he⟩ := List.mem_map.mp hm
    rw [← he]
    have targetMember := descriptorTargets_owned entry.homes target htarget
    have sourceN := home_owned _ _ (home_member _ _ _ entry.homes.logicalLengthLookup)
    have sourceC := home_owned _ _ (home_member _ _ _ entry.homes.tokenCapacityLookup)
    have sourceL := descriptor_base_owned _ _ (descriptor_member _ _ _ entry.homes.levelsLookup)
    have distinct := (public_base_names p candidate image entry a mem ir hir).2.2.2
    have allNe (name : Name) : SlotOwner.home name ≠ target.1 := by
      simp only [descriptorTargets,List.mem_cons,List.not_mem_nil,or_false] at htarget
      rcases htarget with rfl | rfl | rfl | rfl | rfl | rfl <;> simp
    have baseNe : SlotOwner.descriptorBase entry.homes.levels.name ≠ target.1 := by
      simp only [descriptorTargets,List.mem_cons,List.not_mem_nil,or_false] at htarget
      rcases htarget with rfl | rfl | rfl | rfl | rfl | rfl <;> simp [distinct]
    simp only [descriptorOps,DescriptorInit.ingress,List.mem_cons,List.not_mem_nil,or_false] at hop
    rcases hop with rfl | rfl | rfl | rfl | rfl | rfl
    · have heq := Option.some.inj hsource
      subst source
      exact separate (.home entry.homes.logicalLength.name,entry.homes.logicalLength.offset) target sourceN targetMember (allNe _)
    · have heq := Option.some.inj hsource
      subst source
      exact separate (.home entry.homes.tokenCapacity.name,entry.homes.tokenCapacity.offset) target sourceC targetMember (allNe _)
    · contradiction
    · contradiction
    · contradiction
    · have heq := Option.some.inj hsource
      subst source
      exact separate (.descriptorBase entry.homes.levels.name,entry.homes.levels.baseOffset) target sourceL targetMember baseNe

#print axioms descriptor_separation
end Validator.Lower.FragmentV1.Simulation.Boundary
