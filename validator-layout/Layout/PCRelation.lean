import Layout.CheckedAddress
import Layout.ImageMemory
import Layout.Partition

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] relate concrete PCs at arbitrary image bases, including deleted coordinates and inserted return trampolines.
namespace Layout
open Validator Arm64
open Showcase.FragmentV1.FragmentV1Machine (Placed)

def PCRel (c : Certificate) (oldBase newBase a b : Addr) : Prop :=
  ∃ o n : Nat, c.relocate o = some n ∧ a = oldBase+BitVec.ofNat 64 o ∧ b = newBase+BitVec.ofNat 64 n

theorem next_address (base : Addr) (word : Nat) :
    (base+BitVec.ofNat 64 (4*word))+4 = base+BitVec.ofNat 64 (4*(word+1)) := by
  simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

theorem pc_next (c : Certificate) (oldBase newBase : Addr) (o n : Nat)
    (mapped : c.relocate (4*(o+1)) = some (4*(n+1))) (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) :
    PCRel c oldBase newBase (s.pc+4) (t.pc+4) :=
  ⟨_, _, mapped, by rw [oldPC, next_address], by rw [newPC, next_address]⟩

theorem pc_target (c : Certificate) (oldBase newBase : Addr) (o n : Nat)
    (off off' : Addr) (mapped : c.relocate (target (4*o) off) = some (target (4*n) off'))
    (s t : Arm64.State) (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) :
    PCRel c oldBase newBase (s.pc+off) (t.pc+off') :=
  ⟨_, _, mapped, by rw [oldPC, AddressUse.target_at_base], by rw [newPC, AddressUse.target_at_base]⟩

theorem branch_pc_checked (c : Certificate) (oldBase newBase : Addr) (o n : Nat)
    (link : Bool) (off off' : Addr) (checked : codeTarget c (4*o) (4*n) off off' = true)
    (s t : Arm64.State) (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) :
    PCRel c oldBase newBase (exec (.branch link off) s).pc (exec (.branch link off') t).pc := by
  have mapped : c.relocate (target (4*o) off) = some (target (4*n) off') := by
    have parts := checked
    simp only [codeTarget, Bool.and_eq_true, beq_iff_eq] at parts
    exact parts.2
  cases link <;> exact pc_target c oldBase newBase o n off off' mapped s t oldPC newPC

theorem body_next_checked (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) (b : Block) (member : b ∈ c.blocks.toList)
    (k : Nat) (body : k+1 < b.words) (oldBase newBase : Addr) (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*(b.oldStart+k)))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*(b.newStart+k))) :
    PCRel c oldBase newBase (s.pc+4) (t.pc+4) := by
  apply pc_next c oldBase newBase (b.oldStart+k) (b.newStart+k) ?_ s t oldPC newPC
  have map := relocate_word old new c checked b member (b.oldStart+k+1) (by omega) (by omega)
  simpa [Nat.add_assoc] using map

theorem conditional_pc (c : Certificate) (oldBase newBase : Addr) (s t : Arm64.State)
    (cond : BitVec 4) (off off' : Addr) (flags : s.flags = t.flags)
    (taken : PCRel c oldBase newBase (s.pc+off) (t.pc+off'))
    (fall : PCRel c oldBase newBase (s.pc+4) (t.pc+4)) :
    PCRel c oldBase newBase (exec (.branchCond cond off) s).pc (exec (.branchCond cond off') t).pc := by
  simp only [exec, flags]
  cases test : condition t.flags cond
  · simpa [test] using fall
  · simpa [test] using taken

theorem complemented_pc (c : Certificate) (oldBase newBase : Addr) (s t : Arm64.State)
    (cond : BitVec 4) (off off' : Addr) (valid : cond.toNat < 14) (flags : s.flags = t.flags)
    (taken : PCRel c oldBase newBase (s.pc+off) (t.pc+4))
    (fall : PCRel c oldBase newBase (s.pc+4) (t.pc+off')) :
    PCRel c oldBase newBase (exec (.branchCond cond off) s).pc
      (exec (.branchCond (cond ^^^ 1) off') t).pc :=
  Paths.complemented_targets _ s t cond off off' valid flags taken fall

theorem complemented_pc_checked (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (cond cond' : BitVec 4) (off off' : Addr)
    (oldDecoded : old[o]?.bind decode = some (.branchCond cond off))
    (newDecoded : new[n]?.bind decode = some (.branchCond cond' off'))
    (checked : complement c old new o n = true) (oldBase newBase : Addr) (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) (flags : s.flags = t.flags) :
    PCRel c oldBase newBase (exec (.branchCond cond off) s).pc (exec (.branchCond cond' off') t).pc := by
  obtain ⟨valid, rfl, taken, fall⟩ :=
    CheckedControl.branchCond_edges c old new o n cond cond' off off' oldDecoded newDecoded checked
  apply complemented_pc c oldBase newBase s t cond off off' valid flags
  · refine ⟨target (4*o) off, 4*(n+1), by simpa [Nat.mul_add] using taken, ?_, ?_⟩
    · rw [oldPC, AddressUse.target_at_base]
    · rw [newPC, next_address]
  · refine ⟨4*(o+1), target (4*n) off', by simpa [Nat.mul_add] using fall, ?_, ?_⟩
    · rw [oldPC, next_address]
    · rw [newPC, AddressUse.target_at_base]

theorem compare_pc (c : Certificate) (oldBase newBase : Addr) (s t : Arm64.State)
    (w : Width) (nz : Bool) (rt : Reg) (off off' : Addr) (values : s.read w rt = t.read w rt)
    (taken : PCRel c oldBase newBase (s.pc+off) (t.pc+off'))
    (fall : PCRel c oldBase newBase (s.pc+4) (t.pc+4)) :
    PCRel c oldBase newBase (exec (.compareBranch w nz rt off) s).pc
      (exec (.compareBranch w nz rt off') t).pc := by
  simp only [exec, values]
  cases test : (t.read w rt != 0) == nz
  · simpa [test] using fall
  · simpa [test] using taken

theorem complemented_compare_pc (c : Certificate) (oldBase newBase : Addr) (s t : Arm64.State)
    (w : Width) (nz : Bool) (rt : Reg) (off off' : Addr) (values : s.read w rt = t.read w rt)
    (taken : PCRel c oldBase newBase (s.pc+off) (t.pc+4))
    (fall : PCRel c oldBase newBase (s.pc+4) (t.pc+off')) :
    PCRel c oldBase newBase (exec (.compareBranch w nz rt off) s).pc
      (exec (.compareBranch w (!nz) rt off') t).pc := by
  rw [complemented_compare t w nz rt off']
  simp only [exec, values]
  cases test : (t.read w rt != 0) == nz
  · simpa [test] using fall
  · simpa [test] using taken

theorem test_pc (c : Certificate) (oldBase newBase : Addr) (s t : Arm64.State)
    (nz : Bool) (rt : Reg) (bit : Nat) (off off' : Addr) (values : s.readX rt = t.readX rt)
    (taken : PCRel c oldBase newBase (s.pc+off) (t.pc+off'))
    (fall : PCRel c oldBase newBase (s.pc+4) (t.pc+4)) :
    PCRel c oldBase newBase (exec (.testBranch nz rt bit off) s).pc
      (exec (.testBranch nz rt bit off') t).pc := by
  simp only [exec, values]
  cases test : (t.readX rt).getLsbD bit == nz
  · simpa [test] using fall
  · simpa [test] using taken

theorem complemented_test_pc (c : Certificate) (oldBase newBase : Addr) (s t : Arm64.State)
    (nz : Bool) (rt : Reg) (bit : Nat) (off off' : Addr) (values : s.readX rt = t.readX rt)
    (taken : PCRel c oldBase newBase (s.pc+off) (t.pc+4))
    (fall : PCRel c oldBase newBase (s.pc+4) (t.pc+off')) :
    PCRel c oldBase newBase (exec (.testBranch nz rt bit off) s).pc
      (exec (.testBranch (!nz) rt bit off') t).pc := by
  rw [complemented_test t nz rt bit off']
  simp only [exec, values]
  cases test : (t.readX rt).getLsbD bit == nz
  · simpa [test] using fall
  · simpa [test] using taken

theorem deleted_pc_checked (c : Certificate) (old new : Array (BitVec 32)) (b : Block)
    (off : Addr) (edit : b.edit = .deleteJump)
    (decoded : old[b.oldStart+b.words-1]?.bind decode = some (.branch false off))
    (checked : block c old new b = true) (oldBase newBase : Addr) (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*(b.oldStart+b.words-1)))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*(b.newStart+b.words-1))) :
    PCRel c oldBase newBase (exec (.branch false off) s).pc t.pc := by
  simp only [block, edit, decoded, Bool.and_eq_true, beq_iff_eq] at checked
  refine ⟨target (4*(b.oldStart+b.words-1)) off, 4*(b.newStart+b.words-1), checked.2.2, ?_, newPC⟩
  change s.pc+off = _
  rw [oldPC, AddressUse.target_at_base]

theorem jumpTo_decoded (new : Array (BitVec 32)) (word dst : Nat)
    (checked : jumpTo new word dst = true) :
    ∃ off, new[word]?.bind decode = some (.branch false off) ∧ target (4*word) off = dst := by
  unfold jumpTo at checked
  split at checked <;> simp only [Bool.false_eq_true, beq_iff_eq] at checked
  exact ⟨_, by assumption, checked⟩

theorem trampoline_step (new : Array (BitVec 32)) (base : Addr) (word dst : Nat)
    (checked : jumpTo new word dst = true) (s : Paths.MState)
    (placed : Placed new.toList base s.machine.mem)
    (atPC : s.machine.pc = base+BitVec.ofNat 64 (4*word)) :
    Showcase.FragmentV1.FragmentV1Machine.run 1 s =
      some {s with machine := {s.machine with pc := base+BitVec.ofNat 64 dst}} := by
  obtain ⟨off, decoded, targetEq⟩ := jumpTo_decoded new word dst checked
  have fetch := fetch_checked new base s.machine placed word _ atPC decoded
  rw [Paths.deleted_jump s off fetch]
  rw [atPC, AddressUse.target_at_base, targetEq]

end Layout
