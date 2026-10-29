import SClean.ImagePlacement
import SPromote.ShiftedRegions

/-!
[inferred] A larger reference image can be placed in a fresh code interval,
without changing the caller's public buffers or private frame base. This is
an entry-construction lemma, not a pool-relocation or execution proof.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve universal callers while placing the larger promoted reference.
-/
namespace SClean.Fresh
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem missing (values : List Nat) (length : values.length = 8) :
    ∃ index, index < 9 ∧ index ∉ values := by
  classical
  by_cases found : ∃ index, index < 9 ∧ index ∉ values
  · exact found
  · have subset : ∀ index ∈ List.range 9, index ∈ values := by
      intro index member
      by_cases present : index ∈ values
      · exact present
      · exact False.elim (found ⟨index,List.mem_range.mp member,present⟩)
    have count := (List.nodup_range (n := 9)).length_le_of_subset subset
    simp only [List.length_range,length] at count
    omega

theorem interval (regions : List Region) (length : regions.length = 8)
    (small : ∀ region ∈ regions, region.bytes ≤ 2^57) :
    ∃ base : Nat, base%16 = 0 ∧ base+2^33 < 2^64 ∧
      ∀ region ∈ regions, base+2^33 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ base := by
  obtain ⟨index,bound,unused⟩ := missing
    (regions.map (fun region => (region.base.toNat+region.bytes)/2^58)) (by simp [length])
  refine ⟨index*2^58,by omega,by omega,?_⟩
  intro region member
  have size := small region member
  have notIndex : (region.base.toNat+region.bytes)/2^58 ≠ index := by
    intro equal
    exact unused (List.mem_map.mpr ⟨region,member,equal⟩)
  omega

def hostRegion (host : Addr) : Region := ⟨"$host",.constant,host,1,1,false⟩

def forbidden (a : EntryInput) (host : Addr) : List Region :=
  SPromote.ShiftedRegions.fixedRegions lexerS3 a ++ [SPromote.ShiftedRegions.image a,hostRegion host]

theorem count (a : EntryInput) (host : Addr) : (forbidden a host).length = 8 := rfl

theorem small (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) (host : Addr) :
    ∀ region ∈ forbidden a host, region.bytes ≤ 2^57 := by
  have capacity := contract.2.2.1
  have input : a.n ≤ 16777214 := contract.1
  have extent : a.imageBytes = 24420 := by rw [entry.extent,DecodeFacts.word_count]
  intro region member
  change region ∈ [_ , _ , _ , _ , _ , _ , _ , _] at member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · change a.n+64 ≤ 2^57; omega
  · change a.tokenCapacity*16 ≤ 2^57; omega
  · change 240 ≤ 2^57; decide +kernel
  · change 92688 ≤ 2^57; decide +kernel
  · change 92688 ≤ 2^57; decide +kernel
  · change 25904 ≤ 2^57; decide +kernel
  · change a.imageBytes ≤ 2^57; rw [extent]; decide +kernel
  · change 1 ≤ 2^57; decide +kernel

theorem reference (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    ∃ base : Nat, base%16 = 0 ∧ base+2^33 < 2^64 ∧
      ∀ region ∈ forbidden a (target.machine.x 30),
        base+2^33 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ base :=
  interval (forbidden a (target.machine.x 30)) (count a _) (small a memory target contract entry _)

#print axioms interval
#print axioms reference
end SClean.Fresh
