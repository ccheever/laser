import Layout.Dscan.SliceD.Blocks
import Layout.Dscan.SliceD.Rules

/-! [inferred] A data instruction cannot be the external-return step. The
old completed execution supplies the bounded successor cut.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use old finite execution for replay progress.
-/
namespace Layout.Dscan.SliceD
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

theorem data_reached {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (rel : Dscan.Related run typing k s t) (i : Instr)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i) :
    FragmentV1Machine.run (k+1) p.initial = some (Word.exec i s) := by
  apply Word.run_trans rel.reached
  simp only [FragmentV1Machine.run,Word.step_eq s i decoded]
  rfl

theorem data_next_bounds {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (checked : check c = true) (rel : Dscan.Related run typing k s t)
    (before : k < run.fuel) (i : Instr) (kind : stepClass i = .data)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i)
    (word : Nat) (bound : word < c.map.oldCodeWords)
    (oldPC : s.machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*word)) :
    k+1 < run.fuel ∧ word+1 < c.map.oldCodeWords := by
  have oldCode : c.map.oldCodeWords = 4423 := by
    simp only [check,Bool.and_eq_true,beq_iff_eq] at checked
    exact checked.1.1.1
  have length : oldImage.words.length = 6105 := SDscan.word_count 4
  have nextPC : (Word.exec i s).machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*(word+1)) := by
    change (Arm64.exec i s.machine).pc = _
    rw [data_pc i kind s.machine,oldPC,next_address]
  have reached := data_reached rel i decoded
  have raw : Arm64.run (k+1) p.initial.machine = some (Word.exec i s).machine := by
    rw [←FragmentV1Machine.run_projection,reached]
    rfl
  have nextBefore : k+1 < run.fuel := by
    have le : k+1 ≤ run.fuel := by omega
    by_cases equal : k+1 = run.fuel
    · have outside := ((run.external (k+1) le _ raw).2 equal).2.2
      have input : p.initial.entry.input = p.a := by rw [p.artifact.canonical]; rfl
      rw [input] at outside
      apply False.elim
      apply outside
      have nowrap := p.artifact.noWrap
      rw [p.artifact.extent] at nowrap
      change p.a.imageBase.toNat+4*oldImage.words.length ≤ 2^64 at nowrap
      unfold InsideImage
      rw [nextPC,length,coordinate_toNat p.a.imageBase (4*(word+1)) (by rw [oldCode] at bound; rw [length] at nowrap; omega)]
      rw [oldCode] at bound
      constructor <;> omega
    · omega
  refine ⟨nextBefore,?_⟩
  obtain ⟨offset,small,_,coordinate⟩ := run.code_offset checked (k+1) nextBefore (Word.exec i s) reached
  have equal := (BitVec.add_right_inj p.a.imageBase).mp (coordinate.symm.trans nextPC)
  have numbers := congrArg BitVec.toNat equal
  rw [oldCode] at small bound ⊢
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega : offset < 2^64),
    Nat.mod_eq_of_lt (by omega : 4*(word+1) < 2^64)] at numbers
  omega

theorem branch_exec (s : MState) (off : Addr) :
    Word.exec (.branch false off) s = {s with machine := {s.machine with pc := s.machine.pc+off}} := by
  simp [Word.exec,Arm64.exec,FragmentV1Machine.written,Conformance.stores]

theorem branch_reserved (off : Addr) : ReservedInstruction (.branch false off) := by
  intro s
  exact ⟨rfl,rfl,rfl,rfl,fun _ _ _ => rfl⟩

#print axioms data_next_bounds
end Layout.Dscan.SliceD
