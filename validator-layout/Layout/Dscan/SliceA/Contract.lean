import Layout.Dscan.SliceA.Entry
import SPromote.ShiftedCompatibility
import SPromote.ShiftedSourceBytes

/-!
[inferred] A fresh reference is an admitted caller, including source bytes,
region separation, canonical pools, and the actual initialized machine entry.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge the larger reference caller contract explicitly.
-/
namespace Layout.Dscan.SliceA.Contract
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SliceA
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

variable {a : EntryInput} {base : Nat} {target : MState}

def pool (base : Nat) : Region :=
  ⟨"$threshold",.constant,BitVec.ofNat 64 base+BitVec.ofNat 64 24108,309,1,false⟩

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

theorem pool_base (space : Space a base target) : (pool base).base.toNat = base+24108 := by
  change (BitVec.ofNat 64 base+BitVec.ofNat 64 24108).toNat = base+24108
  simp only [BitVec.toNat_add,SliceA.base_value space]
  rw [show (BitVec.ofNat 64 24108).toNat = 24108 from rfl,Nat.mod_eq_of_lt]
  have := space.bound
  omega

theorem image_pool (space : Space a base target) :
    (SPromote.ShiftedRegions.image (input a base)).ImagePool (pool base) := by
  refine ⟨rfl,rfl,rfl,rfl,rfl,?_,?_⟩
  · change (BitVec.ofNat 64 base).toNat ≤ (pool base).base.toNat
    rw [SliceA.base_value space,pool_base space]
    omega
  · change (pool base).base.toNat+309 ≤ (BitVec.ofNat 64 base).toNat+24420
    rw [pool_base space,SliceA.base_value space]
    omega

theorem separate (space : Space a base target) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a) :
    (SPromote.ShiftedRegions.image (input a base)).Disjoint region ∧ (pool base).Disjoint region := by
  have gap := space.separate region (List.mem_append_left _ member)
  constructor
  · change (BitVec.ofNat 64 base).toNat+24420 ≤ region.base.toNat ∨
      region.base.toNat+region.bytes ≤ (BitVec.ofNat 64 base).toNat
    rw [SliceA.base_value space]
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
    · change ((BitVec.ofNat 64 base).toNat+24420 ≤ 2^64) ∧ 4 > 0 ∧ (BitVec.ofNat 64 base).toNat%4 = 0
      rw [SliceA.base_value space]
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
  exact SliceA.preserve space source member _ (Hoare.CoreRules.region_offset_contains source noWrap index bound)

theorem admitted {c : Candidate} (e : Entry c) (base : Nat)
    (space : Space e.a base e.initial) :
    InputContract lexerS3 (input e.a base) (state e.a base e.initial).machine.mem := by
  have old := SPromote.ContractMemory.machine e.a e.memory e.initial e.contract e.machine
  have reference := SliceA.artifact e base space
  have poolFacts := SPromote.CanonicalPools.matched lexerS3 oldImage.toArtifact
    (input e.a base) (state e.a base e.initial) reference
    SPromote.CanonicalPools.lexer_distinct SPromote.CanonicalPools.lexer_unique
  rcases old with ⟨max,cap,capMax,scratch,utf8,padding,oldRegions,oldPairs,oldNames,oldPools⟩
  refine ⟨max,cap,capMax,scratch,?_,?_,regions e.a e.memory e.initial e.contract space,
    pairs e.a e.memory e.initial e.contract space,?_,poolFacts⟩
  · change Showcase.FragmentV1.utf8 ((List.range e.a.n).map (fun i =>
      (state e.a base e.initial).machine.mem (e.a.source+BitVec.ofNat 64 i))) = true
    have same : (List.range e.a.n).map (fun i =>
        (state e.a base e.initial).machine.mem (e.a.source+BitVec.ofNat 64 i)) =
        (List.range e.a.n).map (fun i => e.initial.machine.mem (e.a.source+BitVec.ofNat 64 i)) := by
      apply List.map_congr_left
      intro i member
      exact source_bytes e.a e.initial
        (SPromote.ContractMemory.machine e.a e.memory e.initial e.contract e.machine)
        space i (by have := List.mem_range.mp member; omega)
    rw [same]
    exact utf8
  · intro i bound
    change (state e.a base e.initial).machine.mem (e.a.source+BitVec.ofNat 64 (e.a.n+i)) = 10
    rw [source_bytes e.a e.initial
      (SPromote.ContractMemory.machine e.a e.memory e.initial e.contract e.machine)
      space (e.a.n+i) (by omega)]
    exact padding i bound
  · have names : (entryRegions lexerS3 (input e.a base)).map (·.name) =
        (entryRegions lexerS3 e.a).map (·.name) := by
      rw [split,SPromote.ShiftedRegions.split]
      unfold poolRegions
      rw [e.artifact.pools]
      rfl
    rw [names]
    exact oldNames

#print axioms admitted
end Layout.Dscan.SliceA.Contract
