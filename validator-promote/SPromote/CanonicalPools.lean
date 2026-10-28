import SPromote.PlacedBytes
import SPromote.ShiftedEntry

/-!
[inferred] Artifact compatibility, canonical pool entries and actual placement
imply the source input's pool-byte check. The selected find? descriptor is
used explicitly, rather than substituting another same-name placement.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive canonical input pool bytes from complete artifact placement.
-/
namespace SPromote.CanonicalPools
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem corresponding (p : Program) (image : Artifact) (compatible : Compatible image p)
    (off : PoolOffset) (member : off ∈ image.poolOffsets) : ∃ pool ∈ p.constants, off.name = pool.name ∧ PoolBytes image off pool := by
  have names := compatible.2.2.2.2.2.1
  have length := congrArg List.length names
  simp only [List.length_map] at length
  obtain ⟨index,bound,equal⟩ := List.mem_iff_getElem.mp member
  have poolBound : index < p.constants.length := by omega
  let pool := p.constants[index]'poolBound
  have zipBound : index < (image.poolOffsets.zip p.constants).length := by simp only [List.length_zip]; omega
  have zipMember : (off,pool) ∈ image.poolOffsets.zip p.constants := by
    have actual := List.getElem_mem zipBound
    simpa only [List.getElem_zip,equal,pool] using actual
  have bytes := compatible.2.2.2.2.2.2.1 (off,pool) zipMember
  exact ⟨pool,List.getElem_mem poolBound,bytes.1,bytes⟩

theorem matched (p : Program) (image : Artifact) (a : EntryInput) (state : FragmentV1Machine.State)
    (entry : ArtifactEntryFor p image a state)
    (distinctNames : distinct (p.constants.map (·.name)) = true)
    (unique : ∀ left ∈ p.constants, ∀ right ∈ p.constants, left.name = right.name → left = right) :
    poolsMatch p a state.machine.mem = true := by
  have names := entry.compatible.2.2.2.2.2.1
  unfold poolsMatch
  simp only [Bool.and_eq_true]
  refine ⟨?_,List.all_eq_true.mpr ?_⟩
  · rw [entry.pools,List.map_map]
    change distinct (image.poolOffsets.map (·.name)) = true
    rw [names]
    exact distinctNames
  · intro pool poolMember
    have nameMember : pool.name ∈ image.poolOffsets.map (·.name) := by
      rw [names]
      exact List.mem_map.mpr ⟨pool,poolMember,rfl⟩
    obtain ⟨candidate,candidateMember,candidateName⟩ := List.mem_map.mp nameMember
    let proposed : PoolPlacement := ⟨candidate.name,a.imageBase+BitVec.ofNat 64 candidate.offset⟩
    have proposedMember : proposed ∈ a.pools := by
      rw [entry.pools]
      exact List.mem_map.mpr ⟨candidate,candidateMember,rfl⟩
    have existsFind : (a.pools.find? (·.name == pool.name)).isSome :=
      List.find?_isSome.mpr ⟨proposed,proposedMember,by change (candidate.name == pool.name) = true; exact beq_iff_eq.mpr candidateName⟩
    cases found : a.pools.find? (·.name == pool.name) with
    | none => simp only [found,Option.isSome_none,Bool.false_eq_true] at existsFind
    | some placement =>
      simp only [found]
      have actualMember := List.mem_of_find?_eq_some found
      rw [entry.pools] at actualMember
      obtain ⟨off,offMember,placementEq⟩ := List.mem_map.mp actualMember
      have selected := @List.find?_some PoolPlacement (fun candidate => candidate.name == pool.name) placement a.pools found
      have offName : off.name = pool.name := by
        have nameEq := beq_iff_eq.mp selected
        rw [←placementEq] at nameEq
        exact nameEq
      obtain ⟨actual,actualMember,actualName,bytes⟩ := corresponding p image entry.compatible off offMember
      have same : actual = pool := unique actual actualMember pool poolMember (actualName.symm.trans offName)
      subst actual
      have atBase := congrArg PoolPlacement.base placementEq
      apply List.all_eq_true.mpr
      intro pair pairMember
      obtain ⟨inside,atByte⟩ := List.mem_zipIdx' pairMember
      apply beq_iff_eq.mpr
      change state.machine.mem (placement.base+BitVec.ofNat 64 pair.2) = pair.1
      rw [←atBase,BitVec.add_assoc,←BitVec.ofNat_add]
      have bound : off.offset+pair.2 < 4*image.words.length := by
        have extent := bytes.2.2.1
        have count := bytes.2.1
        omega
      rw [PlacedBytes.byte image.words a.imageBase state.machine.mem entry.placed (off.offset+pair.2) bound]
      exact (bytes.2.2.2.2.2 pair.2 inside).trans ((getElem!_pos pool.bytes pair.2 inside).trans atByte.symm)

theorem selected (p : Program) (image : Artifact) (a : EntryInput) (state : FragmentV1Machine.State)
    (entry : ArtifactEntryFor p image a state)
    (unique : ∀ left ∈ p.constants, ∀ right ∈ p.constants, left.name = right.name → left = right)
    (pool : Constant) (poolMember : pool ∈ p.constants) (placement : PoolPlacement)
    (found : a.pools.find? (·.name == pool.name) = some placement) :
    ∃ off ∈ image.poolOffsets, placement.base = a.imageBase+BitVec.ofNat 64 off.offset ∧ PoolBytes image off pool := by
  have actualMember := List.mem_of_find?_eq_some found
  rw [entry.pools] at actualMember
  obtain ⟨off,offMember,placementEq⟩ := List.mem_map.mp actualMember
  have selected := @List.find?_some PoolPlacement (fun candidate => candidate.name == pool.name) placement a.pools found
  have offName : off.name = pool.name := by
    have nameEq := beq_iff_eq.mp selected
    rw [←placementEq] at nameEq
    exact nameEq
  obtain ⟨actual,actualMember,actualName,bytes⟩ := corresponding p image entry.compatible off offMember
  have same : actual = pool := unique actual actualMember pool poolMember (actualName.symm.trans offName)
  subst actual
  exact ⟨off,offMember,(congrArg PoolPlacement.base placementEq).symm,bytes⟩

theorem region_bounds (p : Program) (image : Artifact) (a : EntryInput) (state : FragmentV1Machine.State)
    (entry : ArtifactEntryFor p image a state)
    (unique : ∀ left ∈ p.constants, ∀ right ∈ p.constants, left.name = right.name → left = right)
    (region : Region) (member : region ∈ poolRegions p a) :
    a.imageBase.toNat ≤ region.base.toNat ∧ region.base.toNat+region.bytes ≤ a.imageBase.toNat+a.imageBytes := by
  obtain ⟨pool,poolMember,matched⟩ := List.mem_filterMap.mp member
  cases found : a.pools.find? (·.name == pool.name) with
  | none => simp only [found,Option.map_none] at matched; contradiction
  | some placement =>
    have same : (⟨pool.name,.constant,placement.base,pool.bytes.length,pool.alignment,false⟩ : Region) = region := by
      exact Option.some.inj (by simpa only [found,Option.map_some] using matched)
    obtain ⟨off,offMember,base,bytes⟩ := selected p image a state entry unique pool poolMember placement found
    have nowrap := entry.pool_noWrap off offMember
    rw [←same]
    change a.imageBase.toNat ≤ placement.base.toNat ∧ placement.base.toNat+pool.bytes.length ≤ a.imageBase.toNat+a.imageBytes
    rw [base,nowrap.1,entry.extent]
    have bounds := bytes.2.2.1
    have length := bytes.2.1
    omega


theorem lexer_distinct : distinct (lexerS3.constants.map (·.name)) = true := by decide +kernel

theorem lexer_single : lexerS3.constants.length = 1 := by decide +kernel

theorem lexer_unique : ∀ left ∈ lexerS3.constants, ∀ right ∈ lexerS3.constants, left.name = right.name → left = right := by
  intro left leftMember right rightMember _
  obtain ⟨pool,equal⟩ := List.length_eq_one_iff.mp lexer_single
  rw [equal] at leftMember rightMember
  exact (List.mem_singleton.mp leftMember).trans (List.mem_singleton.mp rightMember).symm

#print axioms matched
end SPromote.CanonicalPools
