import Validator.Showcase.LexerCore.RootRecovery.Lookup

/-!
[inferred] Concrete root descriptors retain their entry-region separation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — scratch and refusal capacity.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

inductive Area where | levels | saved | refs
  deriving DecidableEq

def levelLayout : Layout := ⟨"Level",16,8,
  [⟨"indent",0,.int .w64 .unsigned .size⟩,⟨"attributes",8,.bool⟩]⟩
def refusalLayout : Layout := ⟨"Refusal",12,4,
  [⟨"id",0,.int .w32 .unsigned .machine⟩,⟨"line",4,.int .w32 .unsigned .machine⟩,
   ⟨"col",8,.int .w32 .unsigned .machine⟩]⟩
def areaBuffer (a : EntryInput) : Area → Buffer
  | .levels => ⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩
  | .saved => ⟨"saved","saved",.saved,savedBase a,5793,"Level",true⟩
  | .refs => ⟨"refs","refs",.refusals,a.refusals,20,"Refusal",true⟩
def areaLayout : Area → Layout | .levels | .saved => levelLayout | .refs => refusalLayout

def areaRegion (a : EntryInput) : Area → Region
  | .levels => ⟨"levels",.levels,a.scratch,5793*16,8,true⟩
  | .saved => ⟨"saved",.saved,savedBase a,5793*16,8,true⟩
  | .refs => ⟨"refs",.refusals,a.refusals,20*12,4,true⟩

theorem area_member (a : EntryInput) (area : Area) : areaRegion a area ∈ entryRegions lexerS3 a := by
  cases area with
  | levels => exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self))
  | saved => exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self)))
  | refs => exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self)

theorem area_facts (buffers : RootBuffers a c) (area : Area) :
    RecordFacts a c (areaBuffer a area) (areaLayout area) (areaRegion a area) := by
  have contract := buffers.1.1
  have region := contract.2.2.2.2.2.2.1 _ (area_member a area)
  refine ⟨?_,?_,?_,?_,?_,?_,area_member a area,?_,?_,?_,?_,?_,?_,?_,?_,region.1,?_,
    contract.2.2.2.2.2.2.2.1⟩
  · cases area <;> unfold Frame.buffer <;> rw [buffers.2] <;> rfl
  · cases area <;> rfl
  · cases area <;> rfl
  · cases area <;> decide
  · cases area <;> intro fld member <;>
      simp only [areaLayout,levelLayout,refusalLayout,List.mem_cons,List.not_mem_nil,or_false] at member <;>
      rcases member with rfl | rfl | rfl <;> decide
  · cases area <;> intro fld member <;>
      simp only [areaLayout,levelLayout,refusalLayout,List.mem_cons,List.not_mem_nil,or_false] at member <;>
      rcases member with rfl | rfl | rfl <;> decide
  · cases area <;> rfl
  · cases area <;> rfl
  · cases area <;> rfl
  · cases area <;> rfl
  · cases area <;> rfl
  · cases area <;> rfl
  · cases area <;> simp [areaBuffer]
  · cases area <;> simp [areaBuffer]
  · cases area <;> exact region.2.2

def lookup (a : EntryInput) (name : Name) : Nat → Name → EvalM (Buffer × Field × Addr) :=
  if name = "levels" then recordLookup (areaBuffer a .levels) levelLayout name
  else if name = "saved" then recordLookup (areaBuffer a .saved) levelLayout name
  else recordLookup (areaBuffer a .refs) refusalLayout name

theorem lookup_sound (buffers : RootBuffers a c) : LookupSound lexerS3 a c.frame (lookup a) := by
  have levels := recordLookup_sound (area_facts buffers .levels)
  have saved := recordLookup_sound (area_facts buffers .saved)
  have refs := recordLookup_sound (area_facts buffers .refs)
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

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
