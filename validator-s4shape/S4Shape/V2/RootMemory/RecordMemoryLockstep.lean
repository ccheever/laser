import S4Shape.V2.RootMemory.SuccessAssembly

-- @ref LLP 0002.003#118-s4-the-route — transport record accesses across identical literal layouts/entry geometry without a caller cell map.
namespace S4Shape.V2.RootMemory.RecordMemoryLockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit.Recovery
set_option maxRecDepth 32768
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {c d : Config} {b : Buffer} {l : Layout} {r : Region}

theorem facts_at_frame (h : RecordFacts a c b l r) (descriptor : d.frame.buffer b.name = .ok b) :
    RecordFacts a d b l r :=
  ⟨descriptor,h.layout,h.valid,h.stride,h.fieldBound,h.fieldPositive,h.member,h.regionName,h.role,h.base,
    h.bytes,h.writable,h.regionWritable,h.notSource,h.notConstant,h.nowrap,h.align,h.compatible⟩

theorem program_transport (h : LookupSound lexerS3 a frame lookup0) : LookupSound shapeProgram a frame lookup0 :=
  ⟨⟨h.stores.address,h.stores.allowed,h.stores.immutable⟩,h.readAddress,h.readAllowed⟩

theorem source_lookup_at_variant_frame (buffers : RootBuffers a c)
    (descriptors : ∀ area, d.frame.buffer (areaBuffer a area).name = .ok (areaBuffer a area)) :
    LookupSound lexerS3 a d.frame (lookup a) := by
  have levels := recordLookup_sound (facts_at_frame (area_facts buffers .levels) (descriptors .levels))
  have saved := recordLookup_sound (facts_at_frame (area_facts buffers .saved) (descriptors .saved))
  have refs := recordLookup_sound (facts_at_frame (area_facts buffers .refs) (descriptors .refs))
  refine ⟨⟨?_,?_,?_⟩,?_,?_⟩
  · intro s name
    by_cases hl : name = "levels"
    · simpa [lookup,hl,areaLayout] using levels.stores.address s name
    · by_cases hs : name = "saved"
      · simpa [lookup,hl,hs,areaLayout] using saved.stores.address s name
      · simpa [lookup,hl,hs,areaLayout] using refs.stores.address s name
  · intro s name
    by_cases hl : name = "levels"
    · simpa [lookup,hl,areaLayout] using levels.stores.allowed s name
    · by_cases hs : name = "saved"
      · simpa [lookup,hl,hs,areaLayout] using saved.stores.allowed s name
      · simpa [lookup,hl,hs,areaLayout] using refs.stores.allowed s name
  · intro s name
    by_cases hl : name = "levels"
    · simpa [lookup,hl,areaLayout] using levels.stores.immutable s name
    · by_cases hs : name = "saved"
      · simpa [lookup,hl,hs,areaLayout] using saved.stores.immutable s name
      · simpa [lookup,hl,hs,areaLayout] using refs.stores.immutable s name
  · intro s name
    by_cases hl : name = "levels"
    · simpa [lookup,hl,areaLayout] using levels.readAddress s name
    · by_cases hs : name = "saved"
      · simpa [lookup,hl,hs,areaLayout] using saved.readAddress s name
      · simpa [lookup,hl,hs,areaLayout] using refs.readAddress s name
  · intro s name
    by_cases hl : name = "levels"
    · simpa [lookup,hl,areaLayout] using levels.readAllowed s name
    · by_cases hs : name = "saved"
      · simpa [lookup,hl,hs,areaLayout] using saved.readAllowed s name
      · simpa [lookup,hl,hs,areaLayout] using refs.readAllowed s name

theorem variant_lookup (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c d) :
    LookupSound shapeProgram a d.frame (lookup a) := by
  apply program_transport
  apply source_lookup_at_variant_frame buffers
  intro area
  have source := (area_facts buffers area).descriptor
  cases area
  all_goals exact (pair.buffers _ (by simp [areaBuffer])).symm.trans source

#print axioms program_transport
#print axioms variant_lookup
end S4Shape.V2.RootMemory.RecordMemoryLockstep
