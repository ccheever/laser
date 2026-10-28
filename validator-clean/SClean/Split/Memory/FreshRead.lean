import SClean.Split.Memory.Invariant

/-!
[inferred] Universal source safety can be queried at a fresh placement that
also avoids a chosen access address. Replaying a prefix at this placement
would force a common-address read to use a caller region.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive source provenance from genuine admitted copies, not an invented read permission.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem missing_index (values : List Nat) :
    ∃ index, index < values.length+1 ∧ index ∉ values := by
  classical
  by_cases found : ∃ index, index < values.length+1 ∧ index ∉ values
  · exact found
  · have subset : ∀ index ∈ List.range (values.length+1), index ∈ values := by
      intro index member
      by_cases present : index ∈ values
      · exact present
      · exact False.elim (found ⟨index,List.mem_range.mp member,present⟩)
    have count := (List.nodup_range (n := values.length+1)).length_le_of_subset subset
    simp only [List.length_range] at count
    omega

def readPoint (address : Addr) : Region := ⟨"$read",.constant,address,1,1,false⟩

theorem fresh_avoiding (run : Run) (address : Addr) :
    ∃ base, ReferenceEntry.Space run.a base run.target ∧
      ¬ InsideImage SPromote.promotedImage.words (BitVec.ofNat 64 base) address := by
  let regions := Fresh.forbidden run.a (run.target.machine.x 30) ++ [readPoint address]
  have length : regions.length = 9 := by
    simp only [regions,List.length_append,Fresh.count,List.length_singleton]
  have small : ∀ region ∈ regions, region.bytes ≤ 2^57 := by
    intro region member
    rcases List.mem_append.mp member with common | point
    · exact Fresh.small run.a run.memory run.target run.contract run.entry _ region common
    · have same := List.mem_singleton.mp point
      rw [same]
      change (1 : Nat) ≤ 2^57
      decide
  obtain ⟨index,bound,unused⟩ := missing_index
    (regions.map (fun region => (region.base.toNat+region.bytes)/2^58))
  have indexBound : index < 10 := by simpa only [List.length_map,length] using bound
  let base := index*2^58
  have separate : ∀ region ∈ regions,
      base+2^33 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ base := by
    intro region member
    have size := small region member
    have notIndex : (region.base.toNat+region.bytes)/2^58 ≠ index := by
      intro same
      exact unused (List.mem_map.mpr ⟨region,member,same⟩)
    dsimp only [base]
    omega
  have space : ReferenceEntry.Space run.a base run.target :=
    ⟨by dsimp only [base]; omega,by dsimp only [base]; omega,
      fun region member => separate region (List.mem_append_left _ member)⟩
  refine ⟨base,space,?_⟩
  have gap := separate (readPoint address) (List.mem_append_right _ List.mem_cons_self)
  change base+2^33 ≤ address.toNat ∨ address.toNat+1 ≤ base at gap
  intro inside
  change (BitVec.ofNat 64 base).toNat ≤ address.toNat ∧
    address.toNat < (BitVec.ofNat 64 base).toNat+4*SPromote.promotedImage.words.length at inside
  rw [ReferenceEntry.base_value space,SPromote.DecodeFacts.word_count] at inside
  omega

theorem safe_copy_avoiding (run : Run) (address : Addr) :
    ∃ base, ReferenceEntry.Space run.a base run.target ∧
      ¬ InsideImage SPromote.promotedImage.words (BitVec.ofNat 64 base) address ∧
      ∃ instructions,
        Word.Located SPromote.promotedImage instructions (ReferenceEntry.state run.a base run.target) ∧
        Word.Safe instructions (ReferenceEntry.state run.a base run.target) ∧
        (Word.execute instructions (ReferenceEntry.state run.a base run.target)).machine.pc =
          run.target.machine.x 30 := by
  obtain ⟨base,space,outside⟩ := fresh_avoiding run address
  have admitted := ReferenceContract.admitted run.a run.memory run.target
    run.contract run.machine run.entry space
  have machine := ReferenceEntry.machine run.a base run.memory run.target run.machine
  have entry := ReferenceEntry.artifact run.a base run.target space run.entry
  obtain ⟨ir,fuel,result,observation,instructions,started,ran,observed,located,safe,
    scope,returned,machineObserved,abi⟩ :=
    PromotionWitness.paired (ReferenceEntry.input run.a base)
      (ReferenceEntry.state run.a base run.target).machine.mem
      (ReferenceEntry.state run.a base run.target) admitted machine entry
  exact ⟨base,space,outside,instructions,located,safe,returned⟩

theorem run_avoiding (run : Run) (address : Addr) :
    ∃ copy : Run, copy.a = run.a ∧ copy.target = run.target ∧
      ¬ InsideImage SPromote.promotedImage.words (BitVec.ofNat 64 copy.base) address := by
  obtain ⟨base,space,outside⟩ := fresh_avoiding run address
  have admitted := ReferenceContract.admitted run.a run.memory run.target
    run.contract run.machine run.entry space
  have machine := ReferenceEntry.machine run.a base run.memory run.target run.machine
  have entry := ReferenceEntry.artifact run.a base run.target space run.entry
  obtain ⟨ir,fuel,result,observation,instructions,started,ran,observed,located,safe,
    scope,returned,machineObserved,abi⟩ :=
    PromotionWitness.paired (ReferenceEntry.input run.a base)
      (ReferenceEntry.state run.a base run.target).machine.mem
      (ReferenceEntry.state run.a base run.target) admitted machine entry
  exact ⟨⟨run.a,run.memory,run.target,base,observation,instructions,run.contract,
    run.machine,run.entry,space,located,safe,scope,returned,machineObserved,abi⟩,rfl,rfl,outside⟩

#print axioms fresh_avoiding
#print axioms safe_copy_avoiding
#print axioms run_avoiding
end SClean.Split.Memory
