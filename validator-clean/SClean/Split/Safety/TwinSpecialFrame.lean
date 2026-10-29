import SClean.Split.Safety.TwinPure
import SClean.Split.Safety.TwinControl

/-!
[inferred] The two pool-address constructors have ordinary scalar frames;
only their explicitly tracked relocated results differ.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — frame pool temporaries without asserting numerical equality.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem twin_special_assemble (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (bound : index < 8985)
    (instruction : Arm64.Instr) (actual : Position.source index = instruction)
    (linkKept : RegisterPath.keeps 30 instruction = true)
    (noStores : SafetyShape.writes instruction = false)
    (registers : ∀ register : Fin 31, register.val ∈ twinLive next →
      (Arm64.exec instruction source.machine).x register = (Arm64.exec instruction other.machine).x register)
    (leftFlags : (Arm64.exec instruction source.machine).flags = source.machine.flags)
    (rightFlags : (Arm64.exec instruction other.machine).flags = other.machine.flags)
    (poolBase : next = 4995 →
      (Arm64.exec instruction source.machine).x 1 = BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940 ∧
      (Arm64.exec instruction other.machine).x 1 = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 35940)
    (poolAddress : next = 4996 →
      (Arm64.exec instruction source.machine).x 0 = BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+(Arm64.exec instruction source.machine).x 9 ∧
      (Arm64.exec instruction other.machine).x 0 = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 35940+(Arm64.exec instruction other.machine).x 9) :
    TwinRelated run next (Word.exec instruction source) (Word.exec instruction other) := by
  have left := ReservedRows.source index bound source.machine
  have right := ReservedRows.source index bound other.machine
  rw [actual] at left right
  have noLeft := SafetyShape.no_stores instruction noStores source.machine
  have noRight := SafetyShape.no_stores instruction noStores other.machine
  refine ⟨related.sourceEntry,related.otherEntry,left.2.1.trans related.sourceBase,right.2.1.trans related.otherBase,
    registers,leftFlags.trans (related.flags.trans rightFlags.symm),left.1.trans (related.stack.trans right.1.symm),?_,
    twin_links_no_stores run source other instruction related.links noLeft noRight,
    twin_memory_no_stores run source other instruction related.memory noLeft noRight,
    twin_pool_no_stores run index source other instruction related noLeft noRight,poolBase,poolAddress⟩
  change twinWord run ((Arm64.exec instruction source.machine).x 30) ((Arm64.exec instruction other.machine).x 30)
  rw [RegisterPath.one instruction 30 source.machine linkKept,RegisterPath.one instruction 30 other.machine linkKept]
  exact related.link

theorem twin_adr (run : Run) (source other : FragmentV1Machine.State)
    (related : TwinRelated run 4994 source other)
    (sourcePC : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*4994))
    (otherPC : other.machine.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*4994)) :
    TwinRelated run 4995 (Word.exec (Position.source 4994) source) (Word.exec (Position.source 4994) other) := by
  have actual : Position.source 4994 = .adr false (Recipe.reg 1) 15964 := by decide +kernel
  rw [actual]
  apply twin_special_assemble run 4994 4995 source other related (by decide) _ actual (by decide) (by decide)
  · intro register member
    have constraints := (twin_live_register 4995 register).mp member
    have different : register ≠ 1 := by intro equal; subst register; exact constraints.2.1.elim (by decide) (by decide)
    change (source.machine.writeX (Recipe.reg 1) (source.machine.pc+15964)).x register =
      (other.machine.writeX (Recipe.reg 1) (other.machine.pc+15964)).x register
    rw [Recipe.write_reg_other _ 1 register _ different,Recipe.write_reg_other _ 1 register _ different]
    exact related.registers register ((twin_live_register 4994 register).mpr ⟨constraints.1,Or.inr rfl,Or.inr (by decide)⟩)
  · rfl
  · rfl
  · intro _
    change (source.machine.writeX (Recipe.reg 1) (source.machine.pc+15964)).x 1 = _ ∧
      (other.machine.writeX (Recipe.reg 1) (other.machine.pc+15964)).x 1 = _
    rw [Recipe.write_reg_same,Recipe.write_reg_same,sourcePC,otherPC]
    constructor <;> bv_omega
  · intro impossible
    omega

end SClean.Split.Safety
