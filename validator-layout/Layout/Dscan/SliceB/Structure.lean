import Layout.Dscan.Checker
import Layout.Partition

/-! [inferred] Extract only shared finite structure from the holes-aware
checker. No theorem in this module assumes the pilot's whole-image check.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — reuse the actual sparse image without requiring its holes to decode.
-/
namespace Layout.Dscan.SliceB
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem structural_checked {c : Candidate} (checked : Dscan.check c = true) :
    structural oldWords c.words c.map = true := by
  simp only [Dscan.check, Bool.and_eq_true] at checked
  exact checked.1.2

theorem partitions_checked {c : Candidate} (checked : Dscan.check c = true) :
    partitions c.map = true := by
  have h := structural_checked checked
  simp only [structural, Bool.and_eq_true] at h
  exact h.1.1.1.1.2

theorem sizes_checked {c : Candidate} (checked : Dscan.check c = true) :
    c.map.oldCodeWords ≤ oldWords.size ∧ c.map.newCodeWords ≤ c.words.size := by
  have h := structural_checked checked
  simp only [structural, Bool.and_eq_true, decide_eq_true_eq] at h
  exact ⟨h.1.1.1.1.1.1.1.1.2,h.1.1.1.1.1.1.1.2⟩

theorem block_or_opaque {c : Candidate} (checked : Dscan.check c = true)
    {b : Block} (member : b ∈ c.map.blocks.toList) :
    Layout.block c.map oldWords c.words b = true ∨ opaqueBlock oldWords c.words b = true := by
  have h := structural_checked checked
  simp only [structural, Bool.and_eq_true] at h
  have localCheck := Array.all_eq_true_iff_forall_mem.mp h.2 b
    (Array.mem_toList_iff.mp member)
  simpa only [Bool.or_eq_true_iff] using localCheck

theorem block_bounds {c : Candidate} (checked : Dscan.check c = true)
    {b : Block} (member : b ∈ c.map.blocks.toList) :
    0 < b.words ∧ b.oldStart+b.words ≤ c.map.oldCodeWords ∧
      b.newStart+b.newWords ≤ c.map.newCodeWords := by
  obtain ⟨oldChain,positive,_,perm,newChain⟩ :=
    partitions_facts c.map (partitions_checked checked)
  exact ⟨positive b member,
    (chain_bounds _ _ _ _ _ oldChain b member).2,
    (chain_bounds _ _ _ _ _ newChain b ((physical_members c.map perm b).mpr member)).2⟩

theorem old_cover {c : Candidate} (checked : Dscan.check c = true)
    (word : Nat) (inside : word < c.map.oldCodeWords) :
    ∃ b ∈ c.map.blocks.toList, b.oldStart ≤ word ∧ word < b.oldStart+b.words := by
  exact chain_covers _ _ _ _ _ word
    (partitions_facts c.map (partitions_checked checked)).1 (by omega) inside

theorem relocate_in_block {c : Candidate} (checked : Dscan.check c = true)
    {b : Block} (member : b ∈ c.map.blocks.toList)
    (word : Nat) (lo : b.oldStart ≤ word) (hi : word < b.oldStart+b.words) :
    c.map.relocate (4*word) = some (4*(b.newStart+(word-b.oldStart))) := by
  have oldChain := (partitions_facts c.map (partitions_checked checked)).1
  have bound := (block_bounds checked member).2.1
  have found : c.map.blocks.find? (fun d => d.oldStart ≤ word && word < d.oldStart+d.words) = some b := by
    cases hf : c.map.blocks.find? (fun d => d.oldStart ≤ word && word < d.oldStart+d.words) with
    | none =>
      have no := Array.find?_eq_none.mp hf b (Array.mem_toList_iff.mp member)
      simp [lo,hi] at no
    | some d =>
      have hd := Array.find?_some hf
      simp only [Bool.and_eq_true, decide_eq_true_eq] at hd
      have eq := chain_unique _ _ _ _ _ word oldChain b d member
        (Array.mem_toList_iff.mpr (Array.mem_of_find?_eq_some hf)) lo hi hd.1 hd.2
      simp [eq]
  have inside : 4*word < 4*c.map.oldCodeWords := by omega
  have aligned : 4*word % 4 = 0 := by omega
  have quotient : 4*word / 4 = word := by omega
  simp [Certificate.relocate,inside,aligned,quotient,found]

theorem opaque_not_decoded {old new : Array (BitVec 32)} {b : Block}
    (accepted : opaqueBlock old new b = true) (k : Nat) (inside : k < b.words)
    (i : Instr) (decoded : old[b.oldStart+k]?.bind decode = some i) : False := by
  simp only [opaqueBlock,Bool.and_eq_true] at accepted
  have h := List.all_eq_true.mp accepted.2 k (List.mem_range.mpr inside)
  cases oldWord : old[b.oldStart+k]? with
  | none => simp [oldWord] at decoded
  | some w =>
    cases newWord : new[b.newStart+k]? with
    | none => simp [oldWord,newWord] at h
    | some z =>
      simp only [oldWord,newWord,Bool.and_eq_true,decide_eq_true_eq] at h
      simp [oldWord,h.2] at decoded

theorem nonopaque_of_decoded {c : Candidate} {b : Block} (k : Nat) (inside : k < b.words)
    (i : Instr) (decoded : oldWords[b.oldStart+k]?.bind decode = some i) :
    opaqueBlock oldWords c.words b = false := by
  cases h : opaqueBlock oldWords c.words b with
  | false => rfl
  | true => exact False.elim (opaque_not_decoded h k inside i decoded)

theorem local_checked {c : Candidate} (checked : Dscan.check c = true)
    {b : Block} (member : b ∈ c.map.blocks.toList)
    (k : Nat) (inside : k < b.words) (i : Instr)
    (decoded : oldWords[b.oldStart+k]?.bind decode = some i) :
    Layout.block c.map oldWords c.words b = true := by
  rcases block_or_opaque checked member with h | h
  · exact h
  · exact False.elim (opaque_not_decoded h k inside i decoded)

end Layout.Dscan.SliceB
