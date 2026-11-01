import Layout.Dscan.SliceL.Facts

/-! [inferred] A saved return names a BL block independently of the current
RET block. Its continuation remains bounded even when its raw new link names
an inserted B.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — normalize internal return trampolines without identifying raw links with relocated PCs.
-/
namespace Layout.Dscan.SliceL
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem call_shape {c : Candidate} (h : check c = true) (b : Block)
    (member : b ∈ c.map.blocks.toList) (off : Addr)
    (decoded : oldWords[b.oldStart+b.words-1]?.bind decode = some (.branch true off)) :
    c.map.isLeader (4*(b.oldStart+b.words-1+1)) = true ∧
      (b.edit = .unchanged ∨ b.edit = .insertJump) ∧
      Layout.block c.map oldWords c.words b = true := by
  have positive := (block_bounds h b member).1
  have good := decoded_block h b member (b.words-1) (by omega) _
    (by simpa only [Nat.add_sub_assoc (by omega : 1 ≤ b.words)] using decoded)
  refine ⟨?_, ?_, good⟩
  · cases edit : b.edit
    · simp only [Layout.block, edit, decoded, Bool.and_eq_true, fallthrough] at good
      exact good.2.2.1
    · simp [Layout.block, edit, complement, decoded] at good
    · simp [Layout.block, edit, decoded] at good
    · simp only [Layout.block, edit, decoded, ordinary, conditional, Bool.false_or,
        Bool.or_true, Bool.true_and, Bool.and_eq_true] at good
      exact good.2.1.2
  · cases edit : b.edit
    · exact Or.inl rfl
    · simp [Layout.block, edit, complement, decoded] at good
    · simp [Layout.block, edit, decoded] at good
    · exact Or.inr rfl

theorem call_resume {c : Candidate} (h : check c = true) (b : Block)
    (member : b ∈ c.map.blocks.toList) (off : Addr)
    (decoded : oldWords[b.oldStart+b.words-1]?.bind decode = some (.branch true off)) :
    ∃ dst, c.map.relocate (4*(b.oldStart+b.words-1+1)) = some dst ∧
      ((b.edit = .unchanged ∧ dst = 4*(b.newStart+b.words-1+1)) ∨
       (b.edit = .insertJump ∧ jumpTo c.words (b.newStart+b.words-1+1) dst = true)) := by
  obtain ⟨_, shape, good⟩ := call_shape h b member off decoded
  obtain ⟨dst, mapped, continuation⟩ := call_continuation c.map oldWords c.words b off decoded good
  refine ⟨dst, mapped, ?_⟩
  rcases shape with edit | edit
  · simp only [Layout.block, edit, decoded, Bool.and_eq_true, fallthrough, beq_iff_eq] at good
    exact Or.inl ⟨edit, Option.some.inj (mapped.symm.trans good.2.2.2)⟩
  · simp only [Layout.block, edit, decoded, ordinary, conditional, Bool.false_or,
      Bool.or_true, Bool.true_and, Bool.and_eq_true, mapped] at good
    exact Or.inr ⟨edit, good.2.2⟩

theorem resume_internal {c : Candidate} (h : check c = true)
    (oldBase newBase external a b : Addr)
    (related : Resume oldWords c.map oldBase newBase external a b) :
    (a = external ∧ b = external) ∨
    ∃ block ∈ c.map.blocks.toList,
      a = oldBase+BitVec.ofNat 64 (4*(block.oldStart+block.words-1+1)) ∧
      b = newBase+BitVec.ofNat 64 (4*(block.newStart+block.words-1+1)) ∧
      4*(block.oldStart+block.words-1+1) < 4*c.map.oldCodeWords ∧
      ∃ dst, c.map.relocate (4*(block.oldStart+block.words-1+1)) = some dst ∧
        ((block.edit = .unchanged ∧ dst = 4*(block.newStart+block.words-1+1)) ∨
         (block.edit = .insertJump ∧ jumpTo c.words (block.newStart+block.words-1+1) dst = true)) := by
  rcases related with ext | ⟨block, member, off, decoded, oldPC, newPC⟩
  · exact Or.inl ext
  · obtain ⟨leader, shape, good⟩ := call_shape h block member off decoded
    obtain ⟨dst, mapped, continuation⟩ := call_resume h block member off decoded
    exact Or.inr ⟨block, member, oldPC, newPC, leader_bound h _ leader,
      dst, mapped, continuation⟩

theorem resume_external {c : Candidate} {e : Entry c} (p : Pairing e)
    (h : check c = true) (a b : Addr) (related : p.resume a b)
    (external : a = p.initial.machine.x 30) : b = p.initial.machine.x 30 := by
  rcases resume_internal h _ _ _ a b related with ext |
    ⟨block, member, oldPC, newPC, small, dst, mapped, continuation⟩
  · exact ext.2
  · have inside := old_inside p h _ small
    rw [← oldPC, external] at inside
    exact False.elim (p.artifact.returnOutside inside)

theorem resume_functional {c : Candidate} {e : Entry c} (p : Pairing e)
    (h : check c = true) (a b b' : Addr) (left : p.resume a b)
    (right : p.resume a b') : b = b' := by
  rcases left with ext | ⟨block, member, off, decoded, oldPC, newPC⟩
  · exact ext.2.trans (resume_external p h a b' right ext.1).symm
  · rcases right with ext | ⟨block', member', off', decoded', oldPC', newPC'⟩
    · have left : p.resume a b := Or.inr ⟨block, member, off, decoded, oldPC, newPC⟩
      exact (resume_external p h a b left ext.1).trans ext.2.symm
    · have bounds := block_bounds h block member
      have bounds' := block_bounds h block' member'
      have small := leader_bound h _ (call_shape h block member off decoded).1
      have small' := leader_bound h _ (call_shape h block' member' off' decoded').1
      have oldCount : c.map.oldCodeWords = 4423 := by
        have parts := h
        simp only [check, Bool.and_eq_true, beq_iff_eq] at parts
        exact parts.1.1.1
      have equal := (BitVec.add_right_inj p.a.imageBase).mp (oldPC.symm.trans oldPC')
      have numbers := congrArg BitVec.toNat equal
      simp only [BitVec.toNat_ofNat, Nat.mod_eq_of_lt
        (by rw [oldCount] at small; omega : 4*(block.oldStart+block.words-1+1) < 2^64),
        Nat.mod_eq_of_lt
        (by rw [oldCount] at small'; omega : 4*(block'.oldStart+block'.words-1+1) < 2^64)] at numbers
      have sameLast : block.oldStart+block.words-1 = block'.oldStart+block'.words-1 := by omega
      have oldChain := (partitions_facts c.map (checked_facts h).partitions).1
      have same := chain_unique _ _ _ _ _ (block.oldStart+block.words-1) oldChain
        block block' member member' (by omega) (by omega) (by omega) (by omega)
      subst block'
      exact newPC.trans newPC'.symm

end Layout.Dscan.SliceL
