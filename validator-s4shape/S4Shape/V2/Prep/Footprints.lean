import S4Shape.V2.Prep.Resources
import S4Shape.Callee.Frozen

/-!
[inferred] Every parent write footprint is contained in a writable caller
region. Original scan credit supplies the token bound; root geometry supplies
the refusal and two fixed Level partitions.
-- @ref LLP 0002.003#118-s4-the-route — retain input contracts and inherited pool bytes at nested preparation.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem token_writable_footprint (ordered : first+count ≤ a.tokenCapacity) :
    WritableFootprint p a (TokenRange a first count) := by
  intro addr inside
  refine ⟨⟨p.entry.tokens,.tokens,a.tokens,a.tokenCapacity*16,4,true⟩,?_,rfl,?_⟩
  · simp only [entryRegions,List.mem_append,List.mem_cons]
    exact Or.inl (Or.inr (Or.inl True.intro))
  · change a.tokens.toNat ≤ addr.toNat ∧ addr.toNat < a.tokens.toNat+a.tokenCapacity*16
    dsimp [TokenRange,ByteRange] at inside
    constructor <;> omega

theorem scan_writable_footprint (pre : ScanPre a c) :
    WritableFootprint p a (scanWritesFor a c) := by
  obtain ⟨s,start,finish,available,_,ready,inputs⟩ := pre
  rw [V2.ScanMemory.scan_writes_eq ready inputs]
  obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,credit,room⟩ := ready
  apply token_writable_footprint
  have bound := credit.1
  have capacity := credit.2
  omega

theorem root_writable_footprint (interface : SameInterface p)
    (capacity : 2*a.n+1 ≤ a.tokenCapacity) : WritableFootprint p a (rootWrites a) := by
  intro addr written
  rcases written with token | refusal | level | saved
  · exact token_writable_footprint (first := 0) (by omega) addr token
  · refine ⟨⟨"refs",.refusals,a.refusals,20*12,4,true⟩,?_,rfl,?_⟩
    · rw [interface.regions]
      simp only [entryRegions,List.mem_append,List.mem_cons]
      exact Or.inl (Or.inr (Or.inr (Or.inl rfl)))
    · exact refusal
  · refine ⟨⟨"levels",.levels,a.scratch,5793*16,8,true⟩,?_,rfl,?_⟩
    · rw [interface.regions]
      simp only [entryRegions,List.mem_append,List.mem_cons]
      exact Or.inl (Or.inr (Or.inr (Or.inr (Or.inl rfl))))
    · obtain ⟨index,bound,lower,upper⟩ := level
      change a.scratch.toNat ≤ addr.toNat ∧ addr.toNat < a.scratch.toNat+5793*16
      constructor <;> omega
  · refine ⟨⟨"saved",.saved,savedBase a,5793*16,8,true⟩,?_,rfl,?_⟩
    · rw [interface.regions]
      simp only [entryRegions,List.mem_append,List.mem_cons]
      exact Or.inl (Or.inr (Or.inr (Or.inr (Or.inr (Or.inl rfl)))))
    · obtain ⟨index,bound,lower,upper⟩ := saved
      change (savedBase a).toNat ≤ addr.toNat ∧ addr.toNat < (savedBase a).toNat+5793*16
      constructor <;> omega

theorem root_writes_sameCaller
    (same : FragmentV1Machine.SameCaller lexerS3 af av m n) : rootWrites af = rootWrites av := by
  unfold rootWrites TokenRange savedBase
  rw [same.2.1,same.2.2.1,same.2.2.2.1,same.2.2.2.2.1]

theorem root_variant_footprint
    (interface : SameInterface q) (i : Invocation q caller caller P) :
    WritableFootprint q i.av (rootWrites i.af) := by
  rw [root_writes_sameCaller i.same]
  exact root_writable_footprint interface i.contract.2.1

theorem scan_variant_footprint
    (i : Invocation q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre) :
    WritableFootprint q i.av (scanWritesFor i.af i.frozen) := by
  obtain ⟨s,start,finish,available,_,ready,inputs⟩ := i.pre
  rw [V2.ScanMemory.scan_writes_eq ready inputs]
  change WritableFootprint q i.av (TokenRange i.af s.ntok (finish-start))
  have sameTokens : TokenRange i.af s.ntok (finish-start) = TokenRange i.av s.ntok (finish-start) := by
    simp only [TokenRange,ByteRange,i.same.2.1]
  rw [sameTokens]
  obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,credit,room⟩ := ready
  apply token_writable_footprint
  have capacity : i.af.tokenCapacity = i.av.tokenCapacity := i.same.2.2.2.2.2.1
  have bound := credit.1
  have enough := credit.2
  omega

theorem sync_scan_resources
    (i : Invocation q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre)
    (paired : Sync scanWritesFor scanMutable i c d) : Source i.af c ∧ Tokens i.af c ∧ Pool i.af c := by
  obtain ⟨_,_,_,_,_,ready,_⟩ := i.pre
  have footprint := scan_writable_footprint (p := lexerS3) i.pre
  refine ⟨source_of_effect ready.1 footprint paired.frozenEffect,
    tokens_of_effect ready.2.1 footprint paired.frozenEffect,?_,?_⟩
  · exact context_of_effect ready.2.2.1.1 footprint paired.frozenEffect
  · simpa only [paired.frozenEffect.1] using ready.2.2.1.2

#print axioms token_writable_footprint
#print axioms scan_writable_footprint
#print axioms root_writable_footprint
end S4Shape.Callee
