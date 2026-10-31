import SDscan.Split.HelperIdent.Framing

/-! [inferred] Actual hit and full-block backedge control, with Arm's flags.
-- @ref LLP 0002.003#34-producers — clamp only after the first stopping byte and rejoin at word 1889.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec SShape.Split.Values.Asm
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def test : Arm64.Instr := .compareBranch .x64 true 0 12
def more : List Arm64.Instr := [.addSub .x64 false false 11 11 (.imm 16),.branch false (BitVec.ofInt 64 (-104))]

theorem test_pin : targetCode[38] = test := by decide +kernel
theorem more_pin : (targetCode.toList.drop 39).take 2 = more := by decide +kernel

theorem test_pc (s : Arm64.State) :
    (Arm64.exec test s).pc = if s.x 0 = 0 then s.pc+4 else s.pc+12 := by
  simp [test,State.read,State.readX,Arm64.Width.bits]

theorem test_x (s : Arm64.State) : (Arm64.exec test s).x = s.x := rfl
theorem test_v (s : Arm64.State) : (Arm64.exec test s).v = s.v := rfl
theorem test_mem (s : Arm64.State) : (Arm64.exec test s).mem = s.mem := rfl

theorem more_value (s : Arm64.State) :
    (Lower.execList more s).x 11 = s.x 11+16 ∧
    (Lower.execList more s).pc = s.pc-100 ∧
    (Lower.execList more s).x 1 = s.x 1 ∧
    (Lower.execList more s).x 10 = s.x 10 ∧
    (Lower.execList more s).v = s.v ∧
    (Lower.execList more s).mem = s.mem := by
  simp [more,Lower.execList,Arm64.execAdd,Lower.add_value,Arm64.operand,
    State.read,State.write,State.readX,State.writeX,Arm64.Width.bits,
    show (11 : Fin 31).val = 11 from rfl,show (10 : Fin 31).val = 10 from rfl]
  bv_omega

theorem hit_value (s : Arm64.State) :
    (Lower.execList hit s).x 11 =
      let advanced := s.x 11+((s.x 0).ctz >>> 2)
      if advanced.toNat < (s.x 10).toNat then advanced else s.x 10 := by
  simp [hit,targetCode,Lower.execList,cmp_reg_bits,Lower.exec_select,Arm64.execBit,
    Arm64.execAdd,Lower.add_value,Arm64.operand,Arm64.shift,
    State.read,State.write,State.readX,State.writeX,Arm64.Width.bits,
    BitVec.ctz_eq_reverse_clz,cond3_bits,BitVec.ule_eq_decide,BitVec.toNat_add,
    BitVec.toNat_ushiftRight,Nat.not_le,
    show (11 : Fin 31).val = 11 from rfl,show (10 : Fin 31).val = 10 from rfl]

theorem hit_frame (s : Arm64.State) :
    (Lower.execList hit s).pc = s.pc+80 ∧
    (Lower.execList hit s).x 1 = s.x 1 ∧
    (Lower.execList hit s).x 10 = s.x 10 ∧
    (Lower.execList hit s).v = s.v ∧
    (Lower.execList hit s).mem = s.mem := by
  simp [hit,targetCode,Lower.execList,cmp_reg_bits,Lower.exec_select,Arm64.execBit,
    Arm64.execAdd,Lower.add_value,Arm64.operand,Arm64.shift,
    State.read,State.write,State.readX,State.writeX,Arm64.Width.bits,
    show (10 : Fin 31).val = 10 from rfl]
  bv_omega

#print axioms hit_value
#print axioms hit_frame
end SDscan.Split.HelperIdent
