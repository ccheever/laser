import SDscan.Split.Quote.Future
import SDscan.Split.Quote.Skip
import SDscan.Split.Quote.Placement

/-! [inferred] Locate the real scalar quote iterations independently of any
access permission. Their safety is inherited from the actual source future.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — consume the scalar instruction prefix matched by a vector scan.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem scalar_dead (i : Nat) (lo : 3669 ≤ i) (hi : i < 3720) : Dead.code i = scalar i := by
  exact Option.some.inj ((source_decode_reserved i (by omega)).1.symm.trans (scalar_image i lo hi))

theorem source_one_words : sourceWords [3669,3670,3671,3672,3673,3674,3675,3676] = one := by decide +kernel
theorem source_tail_words : sourceWords [3677,3681,3682,3718] = ordinaryTail := by decide +kernel

theorem source_one_at (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (inside : state.machine.x 11 < state.machine.x 9) :
    SourceAt [3669,3670,3671,3672,3673,3674,3675,3676] state := by
  have ge : (state.machine.x 9).ule (state.machine.x 11) = false := by
    simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not,BitVec.le_def,BitVec.lt_def] at inside ⊢
    omega
  simp +instances [SourceAt,
    scalar_dead 3669 (by decide) (by decide),scalar_dead 3670 (by decide) (by decide),
    scalar_dead 3671 (by decide) (by decide),scalar_dead 3672 (by decide) (by decide),
    scalar_dead 3673 (by decide) (by decide),scalar_dead 3674 (by decide) (by decide),
    scalar_dead 3675 (by decide) (by decide),scalar_dead 3676 (by decide) (by decide),
    scalar,regions,Word.exec,exec_sub,stackOperand,condition2,ge,pc,
    Arm64.execMemory,Arm64.execLogical,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,BitVec.add_assoc]

theorem source_one_located (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (inside : state.machine.x 11 < state.machine.x 9) : Word.Located sourceImage one state := by
  rw [←source_one_words]
  apply source_at_located _ state (source_one_at state pc inside)
  have check : [3669,3670,3671,3672,3673,3674,3675,3676].all (fun i => decide (i < 4359)) = true := by decide +kernel
  intro i member
  exact of_decide_eq_true (List.all_eq_true.mp check i member)

theorem source_tail_at (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3677))
    (flags : state.machine.flags = quoteFlags (state.machine.x 4) 34)
    (notQuote : state.machine.x 4 ≠ 34#64) (notEscape : state.machine.x 22 ≠ 92#64) :
    SourceAt [3677,3681,3682,3718] state := by
  have nq : (state.machine.x 4).toNat ≠ 34 := by intro h; apply notQuote; exact BitVec.eq_of_toNat_eq h
  have ne : (state.machine.x 22).toNat ≠ 92 := by intro h; apply notEscape; exact BitVec.eq_of_toNat_eq h
  simp +instances [SourceAt,
    scalar_dead 3677 (by decide) (by decide),scalar_dead 3681 (by decide) (by decide),
    scalar_dead 3682 (by decide) (by decide),scalar_dead 3718 (by decide) (by decide),
    scalar,regions,Word.exec,exec_sub,stackOperand,condition1,pc,flags,notQuote,notEscape,nq,ne,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,BitVec.add_assoc]

theorem source_ordinary_located (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (inside : state.machine.x 11 < state.machine.x 9)
    (ordinary : keepByte (state.machine.mem (sourcePointer state.machine+state.machine.x 11)) = true) :
    Word.Located sourceImage (one++ordinaryTail) state := by
  rw [Word.located_append]
  refine ⟨source_one_located state pc inside,?_⟩
  rw [←source_tail_words]
  have result : (Word.execute one state).machine = afterOne state.machine := by
    rw [Word.execute_machine,scalar_one_eq state.machine inside]
  apply source_at_located _ (Word.execute one state)
  · apply source_tail_at
    · change (Word.execute one state).machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3677)
      rw [result]
      change state.machine.pc+32 = _
      rw [pc]
      bv_omega
    · rw [result]
      rfl
    · rw [result]
      exact (keepByte_ordinary _ ordinary).1
    · rw [result]
      exact (keepByte_ordinary _ ordinary).2
  · have check : [3677,3681,3682,3718].all (fun i => decide (i < 4359)) = true := by decide +kernel
    intro i member
    exact of_decide_eq_true (List.all_eq_true.mp check i member)

#print axioms source_ordinary_located
end SDscan.Split.Quote
