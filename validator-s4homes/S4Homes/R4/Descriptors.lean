import S4Homes.R4.DescriptorInitialized
import Validator.Lower.FragmentV1.Simulation.Boundary.Descriptors

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/Descriptors.lean`; S3 source stays unchanged.
[inferred] Assemble the five public descriptor pairs from actual captured
bases, derived values and initialized full slots. Pool buffers cannot alias a
public descriptor name because successful source entry rejects duplicates.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge the final raw-entry StateRel obligation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false
attribute [local irreducible] preparationCode Word.execute SlotInitialized

theorem preparation_descriptorRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    DescriptorRel a ir.frame entry.ctx.frame (Word.execute (preparationCode entry.homes) (lift p a raw)) := by
  have hn := public_base_names p candidate image entry a raw.mem ir hir
  have baseS := preparation_descriptor_base p candidate image h entry a raw ir he ha hir entry.homes.source
    (descriptor_member _ _ _ entry.homes.sourceLookup) hn.1 0 (rawSave_arg entry.homes.arguments _ 0)
  have baseT := preparation_descriptor_base p candidate image h entry a raw ir he ha hir entry.homes.tokens
    (descriptor_member _ _ _ entry.homes.tokensLookup) hn.2.1 2 (rawSave_arg entry.homes.arguments _ 2)
  have baseR := preparation_descriptor_base p candidate image h entry a raw ir he ha hir entry.homes.refusals
    (descriptor_member _ _ _ entry.homes.refusalsLookup) hn.2.2.1 4 (rawSave_arg entry.homes.arguments _ 4)
  have baseL := preparation_descriptor_base p candidate image h entry a raw ir he ha hir entry.homes.levels
    (descriptor_member _ _ _ entry.homes.levelsLookup) hn.2.2.2 5 (rawSave_arg entry.homes.arguments _ 5)
  have values := preparation_derived_values p candidate image h entry a raw ir he ha hir
  unfold DerivedValues at values
  simp only [entry.program] at values
  have initialized := preparation_derived_initialized p candidate image entry a raw he.2.2.2.2.2.2.2.2
  obtain ⟨fn,hfn,_,_,_,buffers,_⟩ := entryStart_shape p a raw.mem ir hir
  have fnEq : fn = entry.ctx.fn := Except.ok.inj (hfn.symm.trans entry.root)
  subst fn
  have metaInfo := (h.allocation.2.2.1 entry.ctx.frame entry.frameMember).2.2.2.2.2.2.2.1
    entry.ctx.fn (function_member _ _ _ entry.root) entry.frameName.symm
  have descriptorNames := metaInfo.2.1
  rw [entry.parameters] at descriptorNames
  simp only [List.filterMap_cons,List.filterMap_nil,entry.program] at descriptorNames
  intro buffer hm role needs
  rw [buffers] at hm
  simp only [entryBuffers,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hm
  rcases hm with (rfl | rfl | rfl | rfl | rfl | rfl) | hm
  · refine ⟨entry.homes.source,descriptor_member _ _ _ entry.homes.sourceLookup,?_,?_⟩
    · simpa only [entry.program] using lookup_descriptor_name _ _ _ entry.homes.sourceLookup
    · simpa only [BitVec.add_assoc,← BitVec.ofNat_add] using
        And.intro (baseS.2.trans he.2.2.1) (And.intro values.1 (And.intro baseS.1 initialized.1))
  · refine ⟨entry.homes.tokens,descriptor_member _ _ _ entry.homes.tokensLookup,?_,?_⟩
    · simpa only [entry.program] using lookup_descriptor_name _ _ _ entry.homes.tokensLookup
    · simpa only [BitVec.add_assoc,← BitVec.ofNat_add] using
        And.intro (baseT.2.trans he.2.2.2.2.1) (And.intro values.2.1 (And.intro baseT.1 initialized.2.1))
  · refine ⟨entry.homes.refusals,descriptor_member _ _ _ entry.homes.refusalsLookup,?_,?_⟩
    · simpa only [entry.program] using lookup_descriptor_name _ _ _ entry.homes.refusalsLookup
    · simpa only [BitVec.add_assoc,← BitVec.ofNat_add,show (20 : Addr) = (20#64) from rfl] using
        And.intro (baseR.2.trans he.2.2.2.2.2.2.1) (And.intro values.2.2.1 (And.intro baseR.1 initialized.2.2.1))
  · refine ⟨entry.homes.levels,descriptor_member _ _ _ entry.homes.levelsLookup,?_,?_⟩
    · simpa only [entry.program] using lookup_descriptor_name _ _ _ entry.homes.levelsLookup
    · simpa only [BitVec.add_assoc,← BitVec.ofNat_add] using
        And.intro (baseL.2.trans he.2.2.2.2.2.2.2.1) (And.intro values.2.2.2.1 (And.intro baseL.1 initialized.2.2.2.1))
  · refine ⟨entry.homes.saved,descriptor_member _ _ _ entry.homes.savedLookup,?_,?_⟩
    · simpa only [entry.program] using lookup_descriptor_name _ _ _ entry.homes.savedLookup
    · simpa only [BitVec.add_assoc,← BitVec.ofNat_add] using
        And.intro values.2.2.2.2.2 (And.intro values.2.2.2.2.1 (And.intro initialized.2.2.2.2.2 initialized.2.2.2.2.1))
  · exact False.elim (role rfl)
  · obtain ⟨region,hr,rfl⟩ := List.mem_map.mp hm
    have nameMember : region.name ∈ entry.ctx.frame.descriptors.map (·.name) :=
      needs.resolve_left (fun hne => hne rfl)
    rw [descriptorNames] at nameMember
    have prefixMember : region.name ∈ [p.entry.source,p.entry.tokens,p.entry.refusals,p.entry.levels,p.entry.saved,p.entry.frameArea] := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at nameMember ⊢
      rcases nameMember with he | he | he | he | he <;> simp [he]
    have names := entryStart_distinct_buffers p a raw.mem ir hir
    simp only [entryBuffers,List.map_append,List.map_cons,List.map_nil,List.map_map,Function.comp_def] at names
    have poolMember : region.name ∈ (poolRegions p a).map (fun r => r.name) := List.mem_map.mpr ⟨region,hr,rfl⟩
    exact False.elim ((List.nodup_append.mp names).2.2 region.name prefixMember region.name poolMember rfl)

#print axioms preparation_descriptorRel
end Validator.Lower.FragmentV1.S4Homes.R4
