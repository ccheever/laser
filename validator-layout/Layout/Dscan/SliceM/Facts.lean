import Layout.Dscan.Checker
import Layout.Partition

/-! [observed] Metadata uses the shared partition checks, without requiring
the pilot's whole-image checker or decoded words in opaque blocks.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — retain the actual sparse image and its entry word.
-/
namespace Layout.Dscan.SliceM
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000

structure Facts (c : Candidate) : Prop where
  oldCode : c.map.oldCodeWords = 4423
  oldEntry : c.map.oldEntry = 0
  oldPositive : 0 < c.map.oldCodeWords
  newPositive : 0 < c.map.newCodeWords
  oldBound : c.map.oldCodeWords ≤ oldWords.size
  newBound : c.map.newCodeWords ≤ c.words.size
  newExtent : 4*c.words.size < 2^32
  partition : partitions c.map = true
  mappedEntry : c.map.relocate (4*c.map.oldEntry) = some (4*c.map.newEntry)
  suffix : oldWords.toList.drop c.map.oldCodeWords = c.words.toList.drop c.map.newCodeWords
  blocks : ∀ b ∈ c.map.blocks.toList,
    Layout.block c.map oldWords c.words b = true ∨ opaqueBlock oldWords c.words b = true
  alignment : ∀ pair ∈ c.artifact.poolOffsets.zip lexerS3.constants,
    0 < pair.2.alignment ∧ pair.1.offset % pair.2.alignment = 0

theorem facts (c : Candidate) (checked : check c = true) : Facts c := by
  simp only [check, Bool.and_eq_true, beq_iff_eq] at checked
  obtain ⟨⟨⟨oldCode,oldEntry⟩,shape⟩,align⟩ := checked
  simp only [structural,Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq] at shape
  obtain ⟨⟨⟨⟨⟨⟨⟨⟨⟨⟨oldPos,newPos⟩,oldBound⟩,newBound⟩,_⟩,newExtent⟩,
    partition⟩,_⟩,mapped⟩,suffix⟩,blocks⟩ := shape
  refine ⟨oldCode,oldEntry,oldPos,newPos,oldBound,newBound,newExtent,partition,mapped,suffix,?_,?_⟩
  · intro b member
    exact Bool.or_eq_true_iff.mp
      (Array.all_eq_true_iff_forall_mem.mp blocks b (Array.mem_toList_iff.mp member))
  · intro pair member
    have row := List.all_eq_true.mp align pair member
    simpa only [Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq] using row

theorem suffix_length {c : Candidate} (h : Facts c) :
    oldWords.size-c.map.oldCodeWords = c.words.size-c.map.newCodeWords := by
  have same := congrArg List.length h.suffix
  simpa only [List.length_drop,Array.length_toList] using same

theorem suffix_word {c : Candidate} (h : Facts c) (j : Nat) :
    oldWords.toList[c.map.oldCodeWords+j]? = c.words.toList[c.map.newCodeWords+j]? := by
  have same := congrArg (fun ws : List (BitVec 32) => ws[j]?) h.suffix
  simpa only [List.getElem?_drop] using same

theorem first_word : oldWords[0]? = some 0xf92650c0 := by decide +kernel

theorem first_decoded : oldWords[0]?.bind decode =
    some (.memory false .x 0 6 (.offset 19616)) := by
  rw [first_word]
  rfl

/-- [observed] A deleted singleton entry would require the first store to
decode as an unconditional jump. Opaque blocks remain unchanged. -/
theorem entry_bound {c : Candidate} (h : Facts c) : c.map.newEntry < c.map.newCodeWords := by
  have mapped := h.mappedEntry
  rw [h.oldEntry] at mapped
  have oldPos := h.oldPositive
  simp only [Nat.mul_zero,Certificate.relocate,Nat.zero_mod,Nat.zero_div] at mapped
  simp only [show 0 < 4*c.map.oldCodeWords by omega,ite_true,
    show (0 != 0) = false by decide, Bool.false_eq_true,ite_false] at mapped
  cases found : c.map.blocks.find? (fun b => b.oldStart ≤ 0 && 0 < b.oldStart+b.words) with
  | none =>
    rw [found] at mapped
    cases mapped
  | some b =>
    have atZero := Array.find?_some found
    simp only [Bool.and_eq_true,decide_eq_true_eq] at atZero
    have start : b.oldStart = 0 := by omega
    have member : b ∈ c.map.blocks.toList := Array.mem_toList_iff.mpr (Array.mem_of_find?_eq_some found)
    have coordinate : b.newStart = c.map.newEntry := by
      rw [found] at mapped
      change some (4*(b.newStart+(0-b.oldStart))) = some (4*c.map.newEntry) at mapped
      have equal := Option.some.inj mapped
      omega
    obtain ⟨_,positive,_,perm,newChain⟩ := partitions_facts c.map h.partition
    have bound := (chain_bounds _ _ _ _ _ newChain b
      ((physical_members c.map perm b).mpr member)).2
    have nonempty : 0 < b.newWords := by
      have pos := positive b member
      cases edit : b.edit with
      | unchanged => simpa [Block.newWords,edit] using pos
      | complement => simpa [Block.newWords,edit] using pos
      | insertJump => simp [Block.newWords,edit]
      | deleteJump =>
        by_cases singleton : b.words = 1
        · rcases h.blocks b member with localCheck | holes
          · have row := localCheck
            simp [Layout.block,edit,start,singleton,first_decoded] at row
          · simp [opaqueBlock,edit] at holes
        · simp only [Block.newWords,edit]
          omega
    omega

end Layout.Dscan.SliceM
