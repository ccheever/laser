import SShape.Split.Control.MacroPaths

-- @ref LLP 0002.003#34-producers — actual arithmetic replacements on arbitrary 64-bit operands.
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

 theorem pure0_target_value (state : Arm64.State) :
    (calculate pureTarget0.toList state).x 0 = initialValue (state.x 12) := by
  simp +decide [pureTarget0,calculate,initialValue,alphabetic,uppercase,lowercase,numeric,
    Arm64.execAdd,Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,show (7 : Fin 31).val = 7 from rfl,show (7 : Reg).toNat = 7 from rfl,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition]
  have folded := letter_fold (state.x 12)
  repeat' split
  all_goals simp_all
  all_goals bv_omega

 theorem pure0_target_linear : Recipe.linear pureTarget0.toList = true := by decide +kernel

 theorem pure1_target_value (state : Arm64.State) :
    (calculate pureTarget1.toList state).x 0 = wordValue (state.x 4) := by
  simp +decide [pureTarget1,calculate,wordValue,alphabetic,uppercase,lowercase,numeric,
    Arm64.execAdd,Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,show (7 : Fin 31).val = 7 from rfl,show (7 : Reg).toNat = 7 from rfl,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition]
  have folded := letter_fold (state.x 4)
  repeat' split
  all_goals simp_all
  all_goals bv_omega

 theorem pure1_target_linear : Recipe.linear pureTarget1.toList = true := by decide +kernel

 theorem pure2_target_value (state : Arm64.State) :
    (calculate pureTarget2.toList state).x 0 = wordValue (state.x 12) := by
  simp +decide [pureTarget2,calculate,wordValue,alphabetic,uppercase,lowercase,numeric,
    Arm64.execAdd,Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,show (7 : Fin 31).val = 7 from rfl,show (7 : Reg).toNat = 7 from rfl,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition]
  have folded := letter_fold (state.x 12)
  repeat' split
  all_goals simp_all
  all_goals bv_omega

 theorem pure2_target_linear : Recipe.linear pureTarget2.toList = true := by decide +kernel

 theorem pure3_target_value (state : Arm64.State) :
    (calculate pureTarget3.toList state).x 7 = wordValue (state.x 4) := by
  change (calculate pureTarget3.toList state).x (⟨7,by decide⟩ : Fin 31) = _
  simp +decide [pureTarget3,calculate,wordValue,alphabetic,uppercase,lowercase,numeric,
    Arm64.execAdd,Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,show (7 : Fin 31).val = 7 from rfl,show (7 : Reg).toNat = 7 from rfl,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition]
  have folded := letter_fold (state.x 4)
  repeat' split
  all_goals simp_all
  all_goals bv_omega

 theorem pure3_target_linear : Recipe.linear pureTarget3.toList = true := by decide +kernel

end SShape.Split.Control
