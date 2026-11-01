import Layout.Dscan.SlicePR.Static
import Layout.Dscan.SlicePR.RunFacts

/-! [inferred] Recover the threshold bound from the actual CMP/B.HS path.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — pool permission includes the exact bounded offset, not padding.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Line
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem critical_predecessor (a : EntryInput) (s : MState) (i : Instr) (index : Nat)
    (bound : index < 4423) (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 (4*index))
    (facts : Static.Facts index i) (returns : ReturnGuard a i s)
    (next : Nat) (member : next ∈ critical)
    (afterPC : (Word.exec i s).machine.pc = a.imageBase+BitVec.ofNat 64 (4*next)) : index+1 = next := by
  have nextBound : next ≤ 4423 := by simp only [critical,List.mem_cons,List.not_mem_nil,or_false] at member; omega
  by_cases indirect : ∃ rn returned, i = .branchReg rn returned
  · obtain ⟨rn,returned,actual⟩ := indirect
    exact False.elim (returns next member rn returned actual afterPC)
  · have ordinary : ∀ rn returned, i ≠ .branchReg rn returned := by
      intro rn returned actual
      exact indirect ⟨rn,returned,actual⟩
    obtain ⟨candidate,edge,candidatePC⟩ := flow_nonreturn i index a.imageBase s.machine pc facts.grid ordinary
    have edgeFacts := facts.edges candidate edge
    have equal := index_unique a.imageBase candidate next edgeFacts.1 nextBound (candidatePC.symm.trans afterPC)
    rw [equal] at edgeFacts
    simp only [critical,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> omega

def RangeInv (base : Addr) (s : Arm64.State) : Prop :=
  (s.pc = base+9344 → s.flags.c = decide (309 ≤ (s.readX 9).toNat)) ∧
  (s.pc = base+9348 → (s.readX 9).toNat < 309)

theorem cmp_carry (s : Arm64.State) :
    (Arm64.exec (.addSub .x64 true true 31 9 (.imm 309)) s).flags.c =
      decide (309 ≤ ((Arm64.exec (.addSub .x64 true true 31 9 (.imm 309)) s).readX 9).toNat) := by
  simp [Lower.exec_add,Arm64.execAdd,Arm64.State.read,Arm64.State.readX,
    Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,BitVec.le_def]

theorem range_step (a : EntryInput) (s : MState) (i : Instr) (index : Nat)
    (bound : index < 4423) (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 (4*index))
    (decoded : decode (WordTransport.wordAt 4 index) = some i)
    (facts : Static.Facts index i) (returns : ReturnGuard a i s)
    (before : RangeInv a.imageBase s.machine) : RangeInv a.imageBase (Word.exec i s).machine := by
  constructor
  · intro afterPC
    have previous := critical_predecessor a s i index bound pc facts returns 2336 (by simp [critical]) afterPC
    have indexEq : index = 2335 := by omega
    subst index
    have actual := Option.some.inj (decoded.symm.trans Static.threshold_words.1)
    subst i
    exact cmp_carry s.machine
  · intro afterPC
    have previous := critical_predecessor a s i index bound pc facts returns 2337 (by simp [critical]) afterPC
    have indexEq : index = 2336 := by omega
    subst index
    have actual := Option.some.inj (decoded.symm.trans Static.threshold_words.2.1)
    subst i
    have carry := before.1 pc
    have notCarry : s.machine.flags.c = false := by
      change (if s.machine.flags.c then s.machine.pc+16 else s.machine.pc+4) = a.imageBase+9348 at afterPC
      rw [pc] at afterPC
      cases value : s.machine.flags.c
      · rfl
      · simp only [value,↓reduceIte] at afterPC
        exact False.elim (by bv_omega)
    have small : (s.machine.readX 9).toNat < 309 := by
      rw [notCarry] at carry
      have notLarge : ¬ 309 ≤ (s.machine.readX 9).toNat := by simpa using carry.symm
      omega
    exact small

end Layout.Dscan.SlicePR
