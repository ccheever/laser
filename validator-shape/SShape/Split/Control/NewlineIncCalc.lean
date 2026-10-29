import SShape.Split.Control.NewlineCode

/-! [inferred] The shortened increment produces the same live cursor.
-- @ref LLP 0002.003#34-producers — prove the 3-to-2-word newline backedge semantics.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

 theorem inc_source_follow (state : Arm64.State) (base : Addr) (pc : state.pc = base) :
    machineFollows (codeAt incSource) base [0,1,2] state ∧
      (calculate incSource.toList state).pc = base-48 ∧
      (calculate incSource.toList state).x 13 = state.x 13+1 := by
  simp +decide [codeAt,incSource,calculate,machineFollows,pc,Arm64.execAdd,Lower.add_value,Arm64.execLogical,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition,BitVec.add_assoc,
    show (13 : Fin 31).val = 13 from rfl,show (13 : Reg).toNat = 13 from rfl]
  all_goals bv_omega

 theorem inc_target_follow (state : Arm64.State) (base : Addr) (pc : state.pc = base) :
    machineFollows (codeAt incTarget) base [0,1] state ∧
      (calculate incTarget.toList state).pc = base-24 ∧
      (calculate incTarget.toList state).x 13 = state.x 13+1 := by
  simp +decide [codeAt,incTarget,calculate,machineFollows,pc,Arm64.execAdd,Lower.add_value,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition,BitVec.add_assoc,
    show (13 : Fin 31).val = 13 from rfl,show (13 : Reg).toNat = 13 from rfl]
  all_goals bv_omega

end SShape.Split.Control
