import STune.Split.Memory.Machine
import STune.Split.Memory.Edges
import STune.Split.Memory.GuardSound

/-!
[inferred] Actual next source PCs select mapped target PCs. Return origins
also select members of the checked interprocedural successor set.
-- @ref LLP 0002.003#34-producers — use actual control coordinates in the memory induction.
-/
namespace STune.Split.Memory.PC
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem unique (base : Addr) (i j : Nat) (left : i ≤ 6027) (right : j ≤ 6027)
    (same : base+BitVec.ofNat 64 (4*i) = base+BitVec.ofNat 64 (4*j)) : i = j := by
  have cancel : BitVec.ofNat 64 (4*i) = BitVec.ofNat 64 (4*j) := by bv_omega
  have numeric := congrArg BitVec.toNat cancel
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega : 4*i < 2^64),
    Nat.mod_eq_of_lt (by omega : 4*j < 2^64)] at numeric
  omega

theorem host_outside (run : Run) (index : Nat) (bound : index ≤ 6027) :
    run.target.machine.x 30 ≠ run.a.imageBase+BitVec.ofNat 64 (4*index) := by
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,DecodeFacts.word_count]
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact run.entry.noWrap
  intro same
  apply run.entry.returnOutside
  change run.a.imageBase.toNat ≤ (run.target.machine.x 30).toNat ∧
    (run.target.machine.x 30).toNat < run.a.imageBase.toNat+4*tunedImage.words.length
  rw [same,Lower.add_toNat run.a.imageBase (4*index) (by omega),DecodeFacts.word_count]
  omega

theorem offset_coordinate (base : Addr) (i j : Nat) (bound : j < 6027) (offset : Addr)
    (same : (base+BitVec.ofNat 64 (4*i))+offset = base+BitVec.ofNat 64 (4*j)) :
    (BitVec.ofNat 64 (4*i)+offset).toNat = 4*j := by
  have cancel : BitVec.ofNat 64 (4*i)+offset = BitVec.ofNat 64 (4*j) := by bv_omega
  rw [cancel,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]

theorem relative (base : Addr) (i j : Nat) (bound : j < 6027) (offset : Addr)
    (same : (base+BitVec.ofNat 64 (4*i))+offset = base+BitVec.ofNat 64 (4*j)) :
    (base+BitVec.ofNat 64 (4*Certificate.point i))+Certificate.displacement i offset =
      base+BitVec.ofNat 64 (4*Certificate.point j) := by
  have coordinate := offset_coordinate base i j bound offset same
  rw [Sound.relative,coordinate]
  simp only [Certificate.bytePoint,show 4*j < 24108 by omega,↓reduceIte,
    show 4*j/4 = j by omega,show 4*j%4 = 0 by omega,Nat.add_zero]

theorem sequential (base : Addr) (i j : Nat) (bound : i < 6027) (nextBound : j < 6027)
    (source target left right : Arm64.State)
    (sourcePC : source.pc = base+BitVec.ofNat 64 (4*i))
    (targetPC : target.pc = base+BitVec.ofNat 64 (4*Certificate.point i))
    (sourceStep : left.pc = source.pc+4)
    (targetStep : right.pc = target.pc+(if Certificate.kept i then 4 else 0))
    (nextPC : left.pc = base+BitVec.ofNat 64 (4*j)) :
    j = i+1 ∧ right.pc = base+BitVec.ofNat 64 (4*Certificate.point j) := by
  have fallthrough : base+BitVec.ofNat 64 (4*(i+1)) = base+BitVec.ofNat 64 (4*j) := by
    rw [←nextPC,sourceStep,sourcePC]
    bv_omega
  have index := unique base (i+1) j (by omega) (by omega) fallthrough
  refine ⟨index.symm,?_⟩
  rw [←index,Sound.step i bound,targetStep,targetPC]
  cases kept : Certificate.kept i <;> simp only [kept,Bool.false_eq_true,↓reduceIte]
  all_goals bv_omega

theorem internal_pc (instruction : Instr) (state : Arm64.State) (internal : Checker.internal instruction = true) :
    (Arm64.exec instruction state).pc = state.pc+4 := by
  cases instruction <;> simp only [Checker.internal] at internal <;> first | contradiction | rfl

theorem internal_successors (index : Nat) (instruction : Instr)
    (internal : Checker.internal instruction = true) (next : index+1 < 6027) :
    Edges.successors index instruction = [index+1] := by
  cases instruction <;> simp only [Checker.internal] at internal <;> try contradiction
  all_goals simp only [Edges.successors,Checker.next,next,↓reduceIte]

theorem return_member (run : Run) (source target : FragmentV1Machine.State) (index next : Nat)
    (bound : index < 6027) (nextBound : next < 6027)
    (shape : Certificate.source index = .branchReg 30 true)
    (related : Links.Related run source target)
    (actual : source.machine.x 30 = run.a.imageBase+BitVec.ofNat 64 (4*next)) :
    next ∈ (ScalarReplay.site index).next := by
  rw [Edges.checked index bound,shape,Edges.successors]
  rcases related.link.2 with host | called
  · exact False.elim (host_outside run next (by omega) (host.symm.trans actual))
  · obtain ⟨caller,callerBound,⟨offset,called⟩,pointer⟩ := called
    have coordinate := unique run.a.imageBase (caller+1) next (by omega) (by omega) (pointer.symm.trans actual)
    rw [←coordinate]
    exact Edges.call_return caller callerBound offset called

#print axioms relative
#print axioms sequential
#print axioms return_member
end STune.Split.Memory.PC
