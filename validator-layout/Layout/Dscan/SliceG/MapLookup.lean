import Layout.Dscan.SliceG.PartitionChecks
import Layout.Dscan.SliceG.PinnedOld
import Layout.Partition

/-! [inferred] A checked lookup hint accelerates certificate searches.
Every successful hint is justified by the old partition. A missed hint uses
the original search, so no completeness assumption about the hint is needed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the checker exactly while staging finite searches.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem relocate_member (c : Certificate)
    (oldChain : chain Block.oldStart Block.words 0 c.blocks.toList c.oldCodeWords = true)
    (b : Block) (member : b ∈ c.blocks.toList) (word : Nat)
    (lo : b.oldStart ≤ word) (hi : word < b.oldStart+b.words) :
    c.relocate (4*word) = some (4*(b.newStart+(word-b.oldStart))) := by
  have bound := chain_bounds _ _ _ _ _ oldChain b member
  have found : c.blocks.find? (fun d => d.oldStart ≤ word && word < d.oldStart+d.words) = some b := by
    cases hf : c.blocks.find? (fun d => d.oldStart ≤ word && word < d.oldStart+d.words) with
    | none =>
      have no := Array.find?_eq_none.mp hf b (Array.mem_toList_iff.mp member)
      simp [lo,hi] at no
    | some d =>
      have hd := Array.find?_some hf
      simp only [Bool.and_eq_true,decide_eq_true_eq] at hd
      have equal := chain_unique _ _ _ _ _ word oldChain b d member
        (Array.mem_toList_iff.mpr (Array.mem_of_find?_eq_some hf)) lo hi hd.1 hd.2
      simp [equal]
  have inside : 4*word < 4*c.oldCodeWords := by omega
  have aligned : 4*word % 4 = 0 := by omega
  have quotient : 4*word / 4 = word := by omega
  simp [Certificate.relocate,inside,aligned,quotient,found]

def cachedLeader (c : Certificate) (hint : Nat → Nat) (byte : Nat) : Bool :=
  match c.blocks[hint byte]? with
  | some b => if byte = 4*b.oldStart then true else c.isLeader byte
  | none => c.isLeader byte

theorem cachedLeader_eq (c : Certificate) (hint : Nat → Nat) (byte : Nat) :
    cachedLeader c hint byte = c.isLeader byte := by
  unfold cachedLeader
  cases found : c.blocks[hint byte]? with
  | none => rfl
  | some b =>
    dsimp only
    by_cases hitAt : byte = 4*b.oldStart
    · rw [ite_eq_left hitAt]
      have member := Array.mem_of_getElem? found
      have hit : c.isLeader byte = true := by
        unfold Certificate.isLeader
        rw [← Array.any_toList]
        apply List.any_eq_true.mpr
        exact ⟨b,Array.mem_toList_iff.mpr member,by simp only [beq_iff_eq]; exact hitAt⟩
      exact hit.symm
    · rw [ite_eq_right hitAt]

def cachedRelocate (c : Certificate) (hint : Nat → Nat) (byte : Nat) : Option Nat :=
  if byte < 4*c.oldCodeWords ∧ byte % 4 = 0 then
    match c.blocks[hint byte]? with
    | some b =>
      if b.oldStart ≤ byte/4 ∧ byte/4 < b.oldStart+b.words then
        some (4*(b.newStart+(byte/4-b.oldStart)))
      else c.relocate byte
    | none => c.relocate byte
  else c.relocate byte

theorem cachedRelocate_eq (c : Certificate) (hint : Nat → Nat)
    (oldChain : chain Block.oldStart Block.words 0 c.blocks.toList c.oldCodeWords = true)
    (byte : Nat) : cachedRelocate c hint byte = c.relocate byte := by
  unfold cachedRelocate
  split
  next guard =>
    cases found : c.blocks[hint byte]? with
    | none => rfl
    | some b =>
      dsimp only
      by_cases inside : b.oldStart ≤ byte/4 ∧ byte/4 < b.oldStart+b.words
      · rw [ite_eq_left inside]
        have member := Array.mem_toList_iff.mpr (Array.mem_of_getElem? found)
        have equal := relocate_member c oldChain b member (byte/4) inside.1 inside.2
        have arithmetic : 4*(byte/4) = byte := by omega
        rw [arithmetic] at equal
        exact equal.symm
      · rw [ite_eq_right inside]
  next outside => rfl

#print axioms cachedLeader_eq
#print axioms cachedRelocate_eq
end Layout.Dscan.SliceG
