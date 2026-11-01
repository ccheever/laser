import Layout.Dscan.SliceB.Structure
import Layout.Dscan.Slices

/-! [inferred] Local word checks supply every frozen block field. The
per-block export is independent of an execution or a particular image base.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the checked words and all local successor obligations.
-/
namespace Layout.Dscan.SliceB
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000

theorem instruction_old_decoded (c : Certificate) (old new : Array (BitVec 32))
    (o n : Nat) (checked : instruction c old new o n = true) :
    ∃ i, old[o]?.bind decode = some i := by
  cases hw : old[o]? with
  | none => simp [instruction,hw] at checked
  | some w =>
    cases hd : decode w with
    | none =>
      cases hn : new[n]? <;> simp [instruction,hw,hn,hd] at checked
    | some i => exact ⟨i,by simp [hd]⟩

theorem complement_old_decoded (c : Certificate) (old new : Array (BitVec 32))
    (o n : Nat) (checked : complement c old new o n = true) :
    ∃ i, old[o]?.bind decode = some i := by
  cases hd : old[o]?.bind decode with
  | none => simp [complement,hd] at checked
  | some i => exact ⟨i,rfl⟩

theorem terminator_decoded (c : Certificate) (old new : Array (BitVec 32))
    (b : Block) (checked : Layout.block c old new b = true) :
    ∃ i, old[b.oldStart+b.words-1]?.bind decode = some i := by
  cases edit : b.edit with
  | unchanged =>
    unfold Layout.block at checked
    rw [edit] at checked
    exact instruction_old_decoded c old new _ _
      (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).2).1
  | complement =>
    simp only [Layout.block,edit,Bool.and_eq_true] at checked
    exact complement_old_decoded c old new _ _ checked.2
  | deleteJump =>
    simp only [Layout.block,edit,Bool.and_eq_true] at checked
    split at checked
    next off hd => exact ⟨.branch false off,hd⟩
    next => simp at checked
  | insertJump =>
    simp only [Layout.block,edit,Bool.and_eq_true] at checked
    split at checked
    next i hd => exact ⟨i,hd⟩
    next => simp at checked

theorem unchanged_match (i : Instr) (next : Bool) :
    (match some i with
      | some (.branch false ..) | some (.branchReg 30 true) => true
      | some _ => next
      | none => false) = true →
    (match i with
      | .branch false .. | .branchReg 30 true => True
      | _ => next = true) := by
  with_unfolding_all
    intro checked
    cases i
    case branch link off =>
      cases link
      · trivial
      · exact checked
    case branchReg rn ret =>
      by_cases hr : rn = 30
      · subst rn
        cases ret
        · exact checked
        · trivial
      · unfold unchanged_match.match_1 at checked
        unfold unchanged_match.match_3
        dsimp only [unchanged_match._sparseCasesOn_1] at checked ⊢
        have hr' : ¬rn = 30#5 := hr
        -- [observed] The matcher stores its equality instance; leave this
        -- rewrite's instance open so it unifies with that actual branch.
        rw [@dite_eq_right (rn = 30#5) _ hr' _ _ _] at checked ⊢
        exact checked
    all_goals exact checked

theorem unchanged_facts (c : Certificate) (old new : Array (BitVec 32))
    (b : Block) (positive : 0 < b.words) (checked : Layout.block c old new b = true)
    (edit : b.edit = .unchanged) :
    instruction c old new (b.oldStart+b.words-1) (b.newStart+b.words-1) = true ∧
    ∀ i, old[b.oldStart+b.words-1]?.bind decode = some i →
      (match i with
      | .branch false .. | .branchReg 30 true => True
      | _ => fallthrough c (b.oldStart+b.words) (b.newStart+b.words) = true) := by
  unfold Layout.block at checked
  rw [edit] at checked
  have parts := Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).2
  refine ⟨parts.1,?_⟩
  intro i hd
  have tail := parts.2
  rw [hd] at tail
  have oldEnd : b.oldStart+b.words-1+1 = b.oldStart+b.words := by omega
  have newEnd : b.newStart+b.words-1+1 = b.newStart+b.words := by omega
  apply unchanged_match i (fallthrough c (b.oldStart+b.words) (b.newStart+b.words))
  rw [oldEnd,newEnd] at tail
  exact tail

theorem complemented_facts (c : Certificate) (old new : Array (BitVec 32))
    (b : Block) (checked : Layout.block c old new b = true) (edit : b.edit = .complement) :
    complement c old new (b.oldStart+b.words-1) (b.newStart+b.words-1) = true := by
  simp only [Layout.block,edit,Bool.and_eq_true] at checked
  exact checked.2

theorem deleted_facts (c : Certificate) (old new : Array (BitVec 32))
    (b : Block) (checked : Layout.block c old new b = true) (edit : b.edit = .deleteJump) :
    ∃ off, old[b.oldStart+b.words-1]?.bind decode = some (.branch false off) ∧
      c.isLeader (target (4*(b.oldStart+b.words-1)) off) = true ∧
      c.relocate (target (4*(b.oldStart+b.words-1)) off) = some (4*(b.newStart+b.words-1)) := by
  simp only [Layout.block,edit,Bool.and_eq_true] at checked
  split at checked
  next off hd =>
    simp only [Bool.and_eq_true,beq_iff_eq] at checked
    exact ⟨off,hd,checked.2.1,checked.2.2⟩
  next => simp at checked

theorem inserted_facts (c : Certificate) (old new : Array (BitVec 32))
    (b : Block) (positive : 0 < b.words) (checked : Layout.block c old new b = true)
    (edit : b.edit = .insertJump) :
    instruction c old new (b.oldStart+b.words-1) (b.newStart+b.words-1) = true ∧
    c.isLeader (4*(b.oldStart+b.words)) = true ∧ ∃ dst,
      c.relocate (4*(b.oldStart+b.words)) = some dst ∧
      jumpTo new (b.newStart+b.words) dst = true := by
  obtain ⟨i,hd⟩ := terminator_decoded c old new b checked
  have oldEnd : b.oldStart+b.words-1+1 = b.oldStart+b.words := by omega
  have newEnd : b.newStart+b.words-1+1 = b.newStart+b.words := by omega
  simp only [Layout.block,edit,hd,Bool.and_eq_true,oldEnd,newEnd] at checked
  refine ⟨checked.2.1.1.2,checked.2.1.2,?_⟩
  cases hm : c.relocate (4*(b.oldStart+b.words)) with
  | none => simp [hm] at checked
  | some dst => exact ⟨dst,rfl,by simpa only [hm] using checked.2.2⟩

theorem block_facts_of_local {c : Candidate} (checked : Dscan.check c = true)
    {b : Block} (member : b ∈ c.map.blocks.toList)
    (localCheck : Layout.block c.map oldWords c.words b = true)
    (nonopaque : opaqueBlock oldWords c.words b = false) : BlockFacts c b := by
  obtain ⟨positive,oldBound,newBound⟩ := block_bounds checked member
  refine ⟨positive,oldBound,newBound,nonopaque,localCheck,?_,
    terminator_decoded c.map oldWords c.words b localCheck,
    unchanged_facts c.map oldWords c.words b positive localCheck,
    complemented_facts c.map oldWords c.words b localCheck,
    deleted_facts c.map oldWords c.words b localCheck,
    inserted_facts c.map oldWords c.words b positive localCheck⟩
  intro k inside
  have mapped := relocate_in_block checked member (b.oldStart+k+1) (by omega) (by omega)
  simpa only [Nat.add_assoc,Nat.add_sub_cancel_left] using mapped

theorem block_facts {c : Candidate} (checked : Dscan.check c = true)
    {b : Block} (member : b ∈ c.map.blocks.toList)
    (k : Nat) (inside : k < b.words)
    (decoded : ∃ i, oldWords[b.oldStart+k]?.bind decode = some i) : BlockFacts c b := by
  obtain ⟨i,decoded⟩ := decoded
  exact block_facts_of_local checked member (local_checked checked member k inside i decoded)
    (nonopaque_of_decoded k inside i decoded)

theorem block_facts_of_terminator {c : Candidate} (checked : Dscan.check c = true)
    {b : Block} (member : b ∈ c.map.blocks.toList)
    (decoded : ∃ i, oldWords[b.oldStart+b.words-1]?.bind decode = some i) : BlockFacts c b := by
  have positive := (block_bounds checked member).1
  have coord : b.oldStart+(b.words-1) = b.oldStart+b.words-1 := by omega
  apply block_facts checked member (b.words-1) (by omega)
  simpa only [coord] using decoded

#print axioms block_facts
#print axioms block_facts_of_terminator
end Layout.Dscan.SliceB
