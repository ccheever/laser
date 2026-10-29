import SShape.Split.Control.MacroPaths

-- @ref LLP 0002.003#34-producers — actual complete pure CFG replay on arbitrary 64-bit inputs.
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

 theorem pure3_source_value (state : Arm64.State) :
    (calculate ((wideWordPath (state.x 4)).map (codeAt pureSource3)) state).x 7 = wordValue (state.x 4) := by
  change (calculate ((wideWordPath (state.x 4)).map (codeAt pureSource3)) state).x (⟨7,by decide⟩ : Fin 31) = _
  by_cases h65 : 65 ≤ state.x 4
  all_goals by_cases h90 : state.x 4 ≤ 90
  all_goals by_cases h97 : 97 ≤ state.x 4
  all_goals by_cases h122 : state.x 4 ≤ 122
  all_goals by_cases h48 : 48 ≤ state.x 4
  all_goals by_cases h57 : state.x 4 ≤ 57
  all_goals by_cases h95 : state.x 4 = 95
  all_goals first | (exfalso; bv_omega) | skip
  all_goals simp only [BitVec.ofNat_eq_ofNat] at *
  all_goals
    simp +decide [wideWordPath,wordValue,alphabetic,uppercase,lowercase,numeric,h65,h90,h97,h122,h48,h57,h95,codeAt,pureSource3,calculate,
      Arm64.execAdd,Arm64.execMoveWide,Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,show (7 : Fin 31).val = 7 from rfl,show (7 : Reg).toNat = 7 from rfl,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition]
  all_goals repeat' split
  all_goals bv_omega

 theorem pure3_source_follow (state : Arm64.State) (base : Addr) (pc : state.pc = base) :
    machineFollows (codeAt pureSource3) base (wideWordPath (state.x 4)) state ∧
      (calculate ((wideWordPath (state.x 4)).map (codeAt pureSource3)) state).pc = base+132 := by
  by_cases h65 : 65 ≤ state.x 4
  all_goals by_cases h90 : state.x 4 ≤ 90
  all_goals by_cases h97 : 97 ≤ state.x 4
  all_goals by_cases h122 : state.x 4 ≤ 122
  all_goals by_cases h48 : 48 ≤ state.x 4
  all_goals by_cases h57 : state.x 4 ≤ 57
  all_goals by_cases h95 : state.x 4 = 95
  all_goals first | (exfalso; bv_omega) | skip
  all_goals simp only [BitVec.ofNat_eq_ofNat] at *
  all_goals
    simp +decide [wideWordPath,wordValue,alphabetic,uppercase,lowercase,numeric,h65,h90,h97,h122,h48,h57,h95,codeAt,pureSource3,calculate,
      Arm64.execAdd,Arm64.execMoveWide,Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,show (7 : Fin 31).val = 7 from rfl,show (7 : Reg).toNat = 7 from rfl,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition,machineFollows,pc,BitVec.add_assoc]
  all_goals repeat' split
  all_goals bv_omega

end SShape.Split.Control
