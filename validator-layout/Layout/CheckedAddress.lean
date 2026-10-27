import Layout.CheckedControl
import Layout.UseChecker

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] derive call continuations and pool-address guards from the word checker.
namespace Layout
open Validator Arm64

theorem instruction_call (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (off : Addr) (decoded : old[o]?.bind decode = some (.branch true off))
    (checked : instruction c old new o n = true) :
    ∃ off', new[n]?.bind decode = some (.branch true off') ∧ codeTarget c (4*o) (4*n) off off' = true := by
  cases ho : old[o]? with
  | none => simp [ho] at decoded
  | some a =>
    have da : decode a = some (.branch true off) := by simpa [ho] using decoded
    cases hn : new[n]? with
    | none => simp [instruction, ho, hn] at checked
    | some b =>
      cases dj : decode b with
      | none => simp [instruction, ordinary, ho, hn, da, dj] at checked
      | some j =>
        cases j
        case branch link off' =>
          cases link <;> simp [instruction, ho, hn, da, dj] at checked
          exact ⟨off', by simp [dj], checked⟩
        all_goals simp [instruction, ordinary, ho, hn, da, dj] at checked

theorem instruction_adr (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (rd : Reg) (off : Addr) (decoded : old[o]?.bind decode = some (.adr false rd off))
    (checked : instruction c old new o n = true) :
    ∃ off', new[n]?.bind decode = some (.adr false rd off') ∧ dataTarget c old new (4*o) (4*n) off off' = true := by
  cases ho : old[o]? with
  | none => simp [ho] at decoded
  | some a =>
    have da : decode a = some (.adr false rd off) := by simpa [ho] using decoded
    cases hn : new[n]? with
    | none => simp [instruction, ho, hn] at checked
    | some b =>
      cases dj : decode b with
      | none => simp [instruction, ordinary, ho, hn, da, dj] at checked
      | some j =>
        cases j
        case adr page rd' off' =>
          cases page <;> simp [instruction, ordinary, ho, hn, da, dj] at checked
          obtain ⟨rfl, target⟩ := checked
          exact ⟨off', by simp [dj], target⟩
        all_goals simp [instruction, ordinary, ho, hn, da, dj] at checked

theorem instruction_literal (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (vector : Bool) (rt : Reg) (off : Addr)
    (decoded : old[o]?.bind decode = some (.literal vector rt off))
    (checked : instruction c old new o n = true) :
    ∃ off', new[n]?.bind decode = some (.literal vector rt off') ∧
      target (4*o) off+(if vector then 16 else 8) ≤ 4*old.size ∧
      dataTarget c old new (4*o) (4*n) off off' = true := by
  cases ho : old[o]? with
  | none => simp [ho] at decoded
  | some a =>
    have da : decode a = some (.literal vector rt off) := by simpa [ho] using decoded
    cases hn : new[n]? with
    | none => simp [instruction, ho, hn] at checked
    | some b =>
      cases dj : decode b with
      | none => simp [instruction, ho, hn, da, dj] at checked
      | some j =>
        cases j
        case literal vector' rt' off' =>
          simp only [instruction, ho, hn, da, dj, Bool.and_eq_true, beq_iff_eq,
            decide_eq_true_eq, and_assoc] at checked
          obtain ⟨rfl, rfl, oldWindow, _, targets⟩ := checked
          exact ⟨off', by simp [dj], oldWindow, targets⟩
        all_goals simp [instruction, ordinary, ho, hn, da, dj] at checked

theorem call_continuation (c : Certificate) (old new : Array (BitVec 32)) (b : Block)
    (off : Addr) (decoded : old[b.oldStart+b.words-1]?.bind decode = some (.branch true off))
    (checked : block c old new b = true) :
    ∃ dst, c.relocate (4*(b.oldStart+b.words-1+1)) = some dst ∧
      (dst = 4*(b.newStart+b.words-1+1) ∨ jumpTo new (b.newStart+b.words-1+1) dst = true) := by
  cases edit : b.edit
  case unchanged =>
    simp only [block, edit, decoded, Bool.and_eq_true, fallthrough, beq_iff_eq] at checked
    exact ⟨_, checked.2.2.2, Or.inl rfl⟩
  case deleteJump => simp [block, edit, decoded] at checked
  case complement => simp [block, edit, complement, decoded] at checked
  case insertJump =>
    simp only [block, edit, decoded, ordinary, conditional, Bool.false_or, Bool.or_true,
      Bool.true_and, Bool.and_eq_true] at checked
    cases relocated : c.relocate (4*(b.oldStart+b.words-1+1)) with
    | none => simp [relocated] at checked
    | some dst =>
      exact ⟨dst, rfl, Or.inr (by simpa [relocated] using checked.2.2)⟩

namespace AddressUse

theorem target_at_base (base : Addr) (pc : Nat) (off : Addr) :
    (base+BitVec.ofNat 64 pc)+off = base+BitVec.ofNat 64 (target pc off) := by
  simp only [target, BitVec.ofNat_toNat, BitVec.setWidth_eq, BitVec.add_assoc]

theorem dataTarget_guard (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (off off' : Addr) (checked : dataTarget c old new (4*o) (4*n) off off' = true)
    (resume : Addr → Addr → Prop) (oldBase newBase : Addr) (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) :
    value resume (oldBase+BitVec.ofNat 64 (4*c.oldCodeWords))
      (newBase+BitVec.ofNat 64 (4*c.newCodeWords)) .pool (s.pc+off) (t.pc+off') := by
  simp only [dataTarget, Bool.and_eq_true, decide_eq_true_eq, beq_iff_eq, and_assoc] at checked
  obtain ⟨oldLower, _, _, _, mapped⟩ := checked
  have translated : target (4*n) off' =
      4*c.newCodeWords+(target (4*o) off-4*c.oldCodeWords) := by
    simpa [Certificate.relocate, Nat.not_lt.mpr oldLower] using mapped.symm
  refine ⟨BitVec.ofNat 64 (target (4*o) off-4*c.oldCodeWords), ?_, ?_⟩
  · rw [oldPC, target_at_base]
    have oldSplit : target (4*o) off = 4*c.oldCodeWords+(target (4*o) off-4*c.oldCodeWords) := by omega
    rw [oldSplit]
    simp [BitVec.ofNat_add, BitVec.add_assoc]
  · rw [newPC, target_at_base, translated]
    simp [BitVec.ofNat_add, BitVec.add_assoc]

theorem dataTarget_window (c : Certificate) (old new : Array (BitVec 32)) (o n bytes : Nat)
    (off off' : Addr) (checked : dataTarget c old new (4*o) (4*n) off off' = true)
    (oldWindow : target (4*o) off+bytes ≤ 4*old.size)
    (oldBase newBase : Addr) (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) :
    ∃ offset : Nat,
      s.pc+off = (oldBase+BitVec.ofNat 64 (4*c.oldCodeWords))+BitVec.ofNat 64 offset ∧
      t.pc+off' = (newBase+BitVec.ofNat 64 (4*c.newCodeWords))+BitVec.ofNat 64 offset ∧
      offset+bytes ≤ 4*(old.size-c.oldCodeWords) := by
  simp only [dataTarget, Bool.and_eq_true, decide_eq_true_eq, beq_iff_eq, and_assoc] at checked
  obtain ⟨oldLower, _, _, _, mapped⟩ := checked
  refine ⟨target (4*o) off-4*c.oldCodeWords, ?_, ?_, ?_⟩
  · rw [oldPC, target_at_base]
    have split : target (4*o) off = 4*c.oldCodeWords+(target (4*o) off-4*c.oldCodeWords) := by omega
    rw [split]
    simp [BitVec.ofNat_add, BitVec.add_assoc]
  · have translated : target (4*n) off' =
        4*c.newCodeWords+(target (4*o) off-4*c.oldCodeWords) := by
      simpa [Certificate.relocate, Nat.not_lt.mpr oldLower] using mapped.symm
    rw [newPC, target_at_base, translated]
    simp [BitVec.ofNat_add, BitVec.add_assoc]
  · rw [Nat.mul_sub_left_distrib]
    omega

/-- Internal links name the concrete instruction AFTER BL. If that is an
inserted jump, call_continuation proves the one-step resumption trampoline.
The external return is related to itself, separately from internal links. -/
def Resume (old : Array (BitVec 32)) (c : Certificate) (oldBase newBase external : Addr)
    (a b : Addr) : Prop :=
  (a = external ∧ b = external) ∨
  ∃ block ∈ c.blocks.toList, ∃ off,
    old[block.oldStart+block.words-1]?.bind decode = some (.branch true off) ∧
    a = oldBase+BitVec.ofNat 64 (4*(block.oldStart+block.words-1+1)) ∧
    b = newBase+BitVec.ofNat 64 (4*(block.newStart+block.words-1+1))

theorem call_guard_checked (old : Array (BitVec 32)) (c : Certificate)
    (oldBase newBase external : Addr) (b : Block) (member : b ∈ c.blocks.toList)
    (off : Addr) (decoded : old[b.oldStart+b.words-1]?.bind decode = some (.branch true off))
    (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*(b.oldStart+b.words-1)))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*(b.newStart+b.words-1))) :
    Resume old c oldBase newBase external (s.pc+4) (t.pc+4) := by
  refine Or.inr ⟨b, member, off, decoded, ?_, ?_⟩
  · rw [oldPC]
    simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
  · rw [newPC]
    simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

theorem resume_checked (old new : Array (BitVec 32)) (c : Certificate)
    (checked : Layout.check old new c = true) (oldBase newBase external a b : Addr)
    (related : Resume old c oldBase newBase external a b) :
    (a = external ∧ b = external) ∨
    ∃ oldCont newLink dst, a = oldBase+BitVec.ofNat 64 oldCont ∧
      b = newBase+BitVec.ofNat 64 newLink ∧ c.relocate oldCont = some dst ∧
      (dst = newLink ∨ jumpTo new (newLink/4) dst = true) := by
  rcases related with external | ⟨block, member, off, decoded, ha, hb⟩
  · exact Or.inl external
  · have allBlocks : c.blocks.all (Layout.block c old new) = true := by
      have parts := checked
      simp only [Layout.check, Bool.and_eq_true] at parts
      exact parts.2
    have checkedBlock := Array.all_eq_true_iff_forall_mem.mp allBlocks block (by simpa using member)
    obtain ⟨dst, relocated, continuation⟩ := call_continuation c old new block off decoded checkedBlock
    refine Or.inr ⟨4*(block.oldStart+block.words-1+1), 4*(block.newStart+block.words-1+1),
      dst, ha, hb, relocated, ?_⟩
    simpa using continuation

end AddressUse
end Layout
