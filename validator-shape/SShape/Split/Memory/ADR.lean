import SShape.Split.Memory.ScalarRules
import SShape.Split.Memory.MemoryStatic
import SShape.Split.Memory.PC

-- @ref LLP 0002.003#34-producers — relocated ADR instructions retain the actual fixed pool pointer, not arbitrary code bytes.
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem adr_pool (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (rd : Reg) (off : Addr) (shape : Certificate.source i = .adr false rd off) :
    (BitVec.ofNat 64 (4*i)+off).toNat = 24108 := by
  have all := Demand.checked i bound
  simp only [Demand.check,Bool.and_eq_true,decide_eq_true_eq] at all
  have final := all.2
  rw [outside,normal] at final
  simp only [Bool.or_false,Bool.false_eq_true,↓reduceIte,Bool.and_eq_true,decide_eq_true_eq] at final
  have checked := final.1.2
  rw [shape] at checked
  exact of_decide_eq_true checked

theorem exec_adr (state : Arm64.State) (rd : Reg) (off : Addr) :
    Arm64.exec (.adr false rd off) state = {state.writeX rd (state.pc+off) with pc := state.pc+4} := rfl

theorem adr_effects : ∀ rd : Reg, rd.toNat < 31 → rd.toNat ≠ 30 →
    Demand.effects (.adr false rd 0) = some ([],[rd.toNat]) := by decide +kernel

theorem adr_data (run : Run) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (rd : Reg) (off : Addr) (shape : Certificate.source i = .adr false rd off) :
    DataStep run i source target (Certificate.source i) (Checker.relocated i) := by
  have form := (Demand.ordinary i bound outside normal).1
  rw [shape] at form
  change (decide (rd.toNat < 31 ∧ rd.toNat ≠ 30) && decide (rd.toNat ≠ 6)) = true at form
  simp only [Bool.and_eq_true,decide_eq_true_eq] at form
  obtain ⟨⟨physical,notLink⟩,notBase⟩ := form
  have small : rd.toNat < 34 := by omega
  have effects : Demand.effects (.adr false rd off) = some ([],[rd.toNat]) := by
    change Demand.effects (.adr false rd 0) = _
    exact adr_effects rd physical notLink
  have checked := Demand.ordinary_effects i bound outside normal
  rw [shape,effects] at checked
  have defs : (Demand.row i).defs = [rd.toNat] := (Prod.mk.inj (Option.some.inj checked)).2.symm
  have pool := adr_pool i bound outside normal rd off shape
  have oldAddress : BitVec.ofNat 64 (4*i)+off = BitVec.ofNat 64 24108 := by
    apply BitVec.eq_of_toNat_eq
    exact pool
  have left : source.machine.pc+off = run.a.imageBase+24108 := by
    rw [pair.sourcePC]
    bv_omega
  have right : target.machine.pc+Certificate.displacement i off = run.a.imageBase+24108 := by
    rw [pair.targetPC,Sound.relative,oldAddress]
    rfl
  have payload : source.machine.pc+off = target.machine.pc+Certificate.displacement i off := left.trans right.symm
  have relocated : Checker.relocated i = .adr false rd (Certificate.displacement i off) := by simp only [Checker.relocated,shape]
  rw [shape,relocated]
  have after : After i (Arm64.exec (.adr false rd off) source.machine)
      (Arm64.exec (.adr false rd (Certificate.displacement i off)) target.machine) := by
    constructor
    · intro q member
      by_cases hit : q.val = rd.toNat
      · simp [exec_adr,Arm64.State.writeX,physical,hit,payload]
      · have old : q.val ∈ (Demand.row i).live := by
          simpa only [defs,List.mem_append,List.mem_singleton,hit,or_false] using member
        simpa [exec_adr,Arm64.State.writeX,physical,hit] using pair.shared.1 q old
    · intro member
      have noFlag : (32 : Nat) ≠ rd.toNat := by omega
      have old : 32 ∈ (Demand.row i).live := by
        simpa only [defs,List.mem_append,List.mem_singleton,noFlag,or_false] using member
      simpa only [exec_adr,write_flags] using pair.shared.2 old
  have sourceLink : (Arm64.exec (.adr false rd off) source.machine).x 30 = source.machine.x 30 := by
    rw [exec_adr]
    exact SPromote.SummarySound.register_write_frame source.machine rd _ false 30 (by
      change 30 ≠ rd.toNat
      exact Ne.symm notLink)
  have targetLink : (Arm64.exec (.adr false rd (Certificate.displacement i off)) target.machine).x 30 = target.machine.x 30 := by
    rw [exec_adr]
    exact SPromote.SummarySound.register_write_frame target.machine rd _ false 30 (by
      change 30 ≠ rd.toNat
      exact Ne.symm notLink)
  exact ⟨SPromote.MemoryFrame.pair_frame _ source target _ _ pair.bytes
      (SPromote.MemoryFrame.no_stores _ _ source rfl) (SPromote.MemoryFrame.no_stores _ _ target rfl),
    Links.no_stores run source target _ _ pair.links sourceLink targetLink rfl rfl,after⟩

end SShape.Split.Memory
