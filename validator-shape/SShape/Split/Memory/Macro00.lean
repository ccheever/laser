import SShape.Split.Memory.MacroData
import SShape.Split.Memory.Classifiers
import Validator.Lower.Utf8LayerABI

-- @ref LLP 0002.003#34-producers — interpret one complete pure CFG on arbitrary actual scalar states.
namespace SShape.Split.Memory.MacroData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false


theorem exec_compare (state : Arm64.State) (w : Arm64.Width) (nz : Bool) (r : Reg) (off : Addr) :
    Arm64.exec (.compareBranch w nz r off) state =
      {state with pc := if (state.read w r != 0) == nz then state.pc+off else state.pc+4} := rfl

theorem payload00 (source target : FragmentV1Machine.State)
    (range : Interval 0 (source.machine.x 12))
    (input : source.machine.x 12 = target.machine.x 12) :
    (Word.execute (trace macro0 0) source).machine.x 0 =
      (Word.execute macro0.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,
    Lower.sub_value,Lower.add_value,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,BitVec.shiftLeft_zero,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.le_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.le_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control00 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3362))
    (range : Interval 0 (source.machine.x 12)) :
    At macro0 base (indices macro0 0) source ∧
      (Word.execute (trace macro0 0) source).machine.pc = base+BitVec.ofNat 64 (4*3376) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,
    Lower.sub_value,Lower.add_value,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,BitVec.shiftLeft_zero,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,pc,bne]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.le_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.le_def,BitVec.toNat_ofNat]
  all_goals bv_omega

#print axioms payload00
#print axioms control00
end SShape.Split.Memory.MacroData
