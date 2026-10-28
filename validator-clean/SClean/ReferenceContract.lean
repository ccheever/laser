import SClean.ReferenceEntry
import SPromote.ShiftedContract

/-!
[inferred] A fresh reference is an admitted caller, including source bytes,
region separation, canonical pools, and the actual initialized machine entry.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge the larger reference caller contract explicitly.
-/
namespace SClean.ReferenceContract
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine ReferenceEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def pool (base : Nat) : Region :=
  ⟨"$threshold",.constant,BitVec.ofNat 64 base+BitVec.ofNat 64 35940,309,1,false⟩

theorem pool_list (a : EntryInput) (base : Nat) : poolRegions lexerS3 (input a base) = [pool base] := by rfl

theorem fixed_list (a : EntryInput) (base : Nat) :
    SPromote.ShiftedRegions.fixedRegions lexerS3 (input a base) = SPromote.ShiftedRegions.fixedRegions lexerS3 a := rfl

theorem split (a : EntryInput) (base : Nat) : entryRegions lexerS3 (input a base) =
    SPromote.ShiftedRegions.fixedRegions lexerS3 a ++ [SPromote.ShiftedRegions.image (input a base),pool base] := by
  rw [SPromote.ShiftedRegions.split,fixed_list,pool_list]

theorem fixed_member (a : EntryInput) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a) : region ∈ entryRegions lexerS3 a := by
  rw [SPromote.ShiftedRegions.split]
  exact List.mem_append_left _ member

theorem pool_base (space : Space a base target) : (pool base).base.toNat = base+35940 := by
  change (BitVec.ofNat 64 base+BitVec.ofNat 64 35940).toNat = base+35940
  simp only [BitVec.toNat_add,base_value space]
  rw [show (BitVec.ofNat 64 35940).toNat = 35940 from rfl,Nat.mod_eq_of_lt]
  have := space.bound
  omega

theorem image_pool (space : Space a base target) :
    (SPromote.ShiftedRegions.image (input a base)).ImagePool (pool base) := by
  refine ⟨rfl,rfl,rfl,rfl,rfl,?_,?_⟩
  · change (BitVec.ofNat 64 base).toNat ≤ (pool base).base.toNat
    rw [base_value space,pool_base space]
    omega
  · change (pool base).base.toNat+309 ≤ (BitVec.ofNat 64 base).toNat+36252
    rw [pool_base space,base_value space]
    omega

theorem separate (space : Space a base target) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a) :
    (SPromote.ShiftedRegions.image (input a base)).Disjoint region ∧ (pool base).Disjoint region := by
  have gap := space.separate region (List.mem_append_left _ member)
  constructor
  · change (BitVec.ofNat 64 base).toNat+36252 ≤ region.base.toNat ∨
      region.base.toNat+region.bytes ≤ (BitVec.ofNat 64 base).toNat
    rw [base_value space]
    omega
  · change (pool base).base.toNat+309 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ (pool base).base.toNat
    rw [pool_base space]
    omega

theorem regions (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (space : Space a base target) :
    ∀ region ∈ entryRegions lexerS3 (input a base),
      region.NoWrap ∧ region.alignment > 0 ∧ region.base.toNat%region.alignment = 0 := by
  intro region member
  rw [split] at member
  rcases List.mem_append.mp member with common | special
  · exact contract.2.2.2.2.2.2.1 region (fixed_member a region common)
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at special
    rcases special with rfl | rfl
    · change ((BitVec.ofNat 64 base).toNat+36252 ≤ 2^64) ∧ 4 > 0 ∧ (BitVec.ofNat 64 base).toNat%4 = 0
      rw [base_value space]
      have := space.bound
      have := space.aligned
      exact ⟨by omega,by decide,by omega⟩
    · change ((pool base).base.toNat+309 ≤ 2^64) ∧ 1 > 0 ∧ (pool base).base.toNat%1 = 0
      rw [pool_base space]
      have := space.bound
      exact ⟨by omega,by decide,Nat.mod_one _⟩

theorem pairs (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (space : Space a base target) :
    ∀ left ∈ entryRegions lexerS3 (input a base), ∀ right ∈ entryRegions lexerS3 (input a base),
      left ≠ right → left.Compatible right := by
  intro left leftMember right rightMember different
  rw [split] at leftMember rightMember
  rcases List.mem_append.mp leftMember with leftCommon | leftSpecial
  · rcases List.mem_append.mp rightMember with rightCommon | rightSpecial
    · exact contract.2.2.2.2.2.2.2.1 left (fixed_member a left leftCommon) right (fixed_member a right rightCommon) different
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at rightSpecial
      apply SPromote.ShiftedCompatibility.compatible_symm
      rcases rightSpecial with rfl | rfl
      · exact Or.inl (separate space left leftCommon).1
      · exact Or.inl (separate space left leftCommon).2
  · rcases List.mem_append.mp rightMember with rightCommon | rightSpecial
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at leftSpecial
      rcases leftSpecial with rfl | rfl
      · exact Or.inl (separate space right rightCommon).1
      · exact Or.inl (separate space right rightCommon).2
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at leftSpecial rightSpecial
      rcases leftSpecial with rfl | rfl <;> rcases rightSpecial with rfl | rfl
      · exact False.elim (different rfl)
      · exact Or.inr (Or.inl (image_pool space))
      · exact Or.inr (Or.inr (image_pool space))
      · exact False.elim (different rfl)

theorem source_bytes (a : EntryInput) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a target.machine.mem) (space : Space a base target)
    (index : Nat) (bound : index < a.n+64) :
    (state a base target).machine.mem (a.source+BitVec.ofNat 64 index) = target.machine.mem (a.source+BitVec.ofNat 64 index) := by
  let source := SPromote.ShiftedSourceBytes.region a
  have member : source ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := List.mem_cons_self
  have regionMember : source ∈ entryRegions lexerS3 a := fixed_member a source member
  have noWrap := (contract.2.2.2.2.2.2.1 source regionMember).1
  exact preserve a base target space source member _ (Hoare.CoreRules.region_offset_contains source noWrap index bound)

theorem admitted (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) (space : Space a base target) :
    InputContract lexerS3 (input a base) (state a base target).machine.mem := by
  have old := SPromote.ContractMemory.machine a memory target contract machine
  have reference := artifact a base target space entry
  have poolFacts := SPromote.CanonicalPools.matched lexerS3 SPromote.promotedImage.toArtifact (input a base) (state a base target)
    reference SPromote.CanonicalPools.lexer_distinct SPromote.CanonicalPools.lexer_unique
  rcases old with ⟨max,cap,capMax,scratch,utf8,padding,oldRegions,oldPairs,oldNames,oldPools⟩
  refine ⟨max,cap,capMax,scratch,?_,?_,regions a memory target contract space,pairs a memory target contract space,?_,poolFacts⟩
  · change Showcase.FragmentV1.utf8 ((List.range a.n).map (fun i => (state a base target).machine.mem (a.source+BitVec.ofNat 64 i))) = true
    have same : (List.range a.n).map (fun i => (state a base target).machine.mem (a.source+BitVec.ofNat 64 i)) =
        (List.range a.n).map (fun i => target.machine.mem (a.source+BitVec.ofNat 64 i)) := by
      apply List.map_congr_left
      intro i member
      exact source_bytes a target (SPromote.ContractMemory.machine a memory target contract machine) space i (by have := List.mem_range.mp member; omega)
    rw [same]
    exact utf8
  · intro i bound
    change (state a base target).machine.mem (a.source+BitVec.ofNat 64 (a.n+i)) = 10
    rw [source_bytes a target (SPromote.ContractMemory.machine a memory target contract machine) space (a.n+i) (by omega)]
    exact padding i bound
  · have names : (entryRegions lexerS3 (input a base)).map (·.name) = (entryRegions lexerS3 a).map (·.name) := by
      rw [split,SPromote.ShiftedRegions.split]
      unfold poolRegions
      rw [entry.pools]
      rfl
    rw [names]
    exact oldNames

#print axioms admitted
end SClean.ReferenceContract
