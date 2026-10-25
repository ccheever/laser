import S4Homes.R4.EntryState
import Validator.Lower.FragmentV1.Simulation.Boundary.EntryCaptures

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/EntryCaptures.lean`; S3 source stays unchanged.
[inferred] Successful source entry makes public descriptor names and scalar
input names distinct. Combined with allocation separation, every raw capture
slot is disjoint before the first private store executes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — capture actual ABI values without a private initialization premise.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false

theorem argumentSlot_member (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image) (j : Fin 7) :
    entry.homes.argumentSlot j ∈ ownedSlots entry.ctx.frame := by
  have hj : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 := by omega
  rcases hj with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact descriptor_base_owned _ _ (descriptor_member _ _ _ entry.homes.sourceLookup)
  · exact home_owned _ _ (home_member _ _ _ entry.homes.logicalLengthLookup)
  · exact descriptor_base_owned _ _ (descriptor_member _ _ _ entry.homes.tokensLookup)
  · exact home_owned _ _ (home_member _ _ _ entry.homes.tokenCapacityLookup)
  · exact descriptor_base_owned _ _ (descriptor_member _ _ _ entry.homes.refusalsLookup)
  · exact descriptor_base_owned _ _ (descriptor_member _ _ _ entry.homes.levelsLookup)
  · have ht := (h.allocation.2.2.1 entry.ctx.frame entry.frameMember).2.2.2.2.1
    have hi : 63 < entry.ctx.frame.temporaries.length := by omega
    have hm : (entry.ctx.frame.temporaries[63]!,63) ∈ entry.ctx.frame.temporaries.zipIdx := by
      have hm := List.mk_mem_zipIdx_iff_getElem?.mpr (List.getElem?_eq_getElem hi)
      simpa only [List.getElem!_eq_getElem?_getD,List.getElem?_eq_getElem hi,Option.getD_some] using hm
    simp only [EntryHomes.argumentSlot,ownedSlots,List.append_assoc,List.mem_append]
    exact Or.inr (Or.inr (Or.inr (Or.inl (List.mem_map.mpr ⟨_,hm,rfl⟩))))

theorem argumentSlot_distinct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (entry : EntrySyntax p candidate image) (a : EntryInput) (mem : Mem) (ir : Config)
    (hir : entryStart p a mem = .ok ir) (j k : Fin 7) (hjk : j < k) :
    (entry.homes.argumentSlot j).1 ≠ (entry.homes.argumentSlot k).1 := by
  have hb := entryStart_distinct_buffers p a mem ir hir
  simp only [entryBuffers,List.map_append,List.map_cons,List.map_nil] at hb
  have names := (List.nodup_append.mp hb).1
  simp only [List.nodup_cons,List.mem_cons,List.not_mem_nil,not_false_eq_true,
    List.nodup_nil,and_true,not_or] at names
  have hn := entryStart_input_names p a mem ir hir
  have hs := lookup_descriptor_name _ _ _ entry.homes.sourceLookup
  have ht := lookup_descriptor_name _ _ _ entry.homes.tokensLookup
  have hr := lookup_descriptor_name _ _ _ entry.homes.refusalsLookup
  have hl := lookup_descriptor_name _ _ _ entry.homes.levelsLookup
  have hlen := lookup_home_name _ _ _ entry.homes.logicalLengthLookup
  have hcap := lookup_home_name _ _ _ entry.homes.tokenCapacityLookup
  have hj : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 := by omega
  have hk : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 ∨ k = 5 ∨ k = 6 := by omega
  rcases hj with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    rcases hk with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals try omega
  all_goals dsimp only [EntryHomes.argumentSlot]
  all_goals simp_all [entry.program,show (3 : Fin 7).val = 3 from rfl,show (4 : Fin 7).val = 4 from rfl,
    show (5 : Fin 7).val = 5 from rfl,show (6 : Fin 7).val = 6 from rfl]

theorem raw_capture_disjoint (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (mem : Mem) (ir : Config) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (hir : entryStart p a mem = .ok ir) :
    SlotsDisjoint a.frames (rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink)) := by
  obtain ⟨h80,_,_,hb,_,hbounds,hgap,_⟩ := h.allocation.2.2.1 entry.ctx.frame entry.frameMember
  have hlink : (SlotOwner.link,entry.ctx.frame.savedLink) ∈ ownedSlots entry.ctx.frame := by simp [ownedSlots]
  have argGap : (captureSlots entry.homes.arguments).Pairwise
      (fun x y => x.2+8 ≤ y.2 ∨ y.2+8 ≤ x.2) := by
    apply List.pairwise_map.mpr
    apply (List.pairwise_lt_finRange 7).imp
    intro j k hjk
    have gap := ownedSlots_gap entry.ctx.frame hgap _ _
      (argumentSlot_member p candidate image h entry j) (argumentSlot_member p candidate image h entry k)
      (argumentSlot_distinct p candidate image entry a mem ir hir j k hjk)
    simp only [argumentSlot_offset]
    rcases gap with gap | gap
    · exact Or.inl (by omega)
    · exact Or.inr (by omega)
  have privateGap : (captureSlots entry.homes.arguments ++ [((30 : Fin 31),entry.ctx.frame.offset+entry.ctx.frame.savedLink)]).Pairwise
      (fun x y => x.2+8 ≤ y.2 ∨ y.2+8 ≤ x.2) := by
    apply List.pairwise_append.mpr
    refine ⟨argGap,by simp,?_⟩
    intro arg harg link hm
    have he := List.mem_singleton.mp hm
    subst link
    obtain ⟨j,_,rfl⟩ := List.mem_map.mp harg
    have ne : (entry.homes.argumentSlot j).1 ≠ .link := by
      unfold EntryHomes.argumentSlot
      split <;> simp
    have gap := ownedSlots_gap entry.ctx.frame hgap _ _ (argumentSlot_member p candidate image h entry j) hlink ne
    simp only [argumentSlot_offset]
    rcases gap with gap | gap
    · exact Or.inl (by omega)
    · exact Or.inr (by omega)
  apply slotsDisjoint_of_offsets a.frames _ p.entry.frameBytes hn (preparation_laws p candidate image h entry).captureBounds
  apply List.pairwise_append.mpr
  refine ⟨privateGap,?_,?_⟩
  · apply List.pairwise_map.mpr
    apply (List.pairwise_lt_finRange 10).imp
    intro j k hjk
    have hjk' : j.val < k.val := hjk
    exact Or.inl (by omega)
  · intro privateSlot hp host hh
    obtain ⟨j,_,rfl⟩ := List.mem_map.mp hh
    have upper := j.isLt
    have lower : 80 ≤ privateSlot.2 := by
      rcases List.mem_append.mp hp with hp | hp
      · obtain ⟨k,_,rfl⟩ := List.mem_map.mp hp
        rw [argumentSlot_offset]
        omega
      · have he := List.mem_singleton.mp hp
        subst privateSlot
        change 80 ≤ entry.ctx.frame.offset+entry.ctx.frame.savedLink
        omega
    exact Or.inr (by change 8*j.val+8 ≤ privateSlot.2; omega)

#print axioms raw_capture_disjoint
end Validator.Lower.FragmentV1.S4Homes.R4
