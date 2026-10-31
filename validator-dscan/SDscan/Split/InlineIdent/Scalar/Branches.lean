import SDscan.Split.InlineIdent.Scalar.Read
import SDscan.Split.InlineIdent.Scalar.Offsets
import SDscan.Split.InlineIdent.Scalar.StopCore

/-! [inferred] Scalar advance and ordinary stopping edges at the frozen site.
-- @ref LLP 0002.003#34-producers — preserve the source CFG while choosing its short local paths.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarAdvanceArray : Array Instr := inline_code% 1 3443 3
def scalarAdvanceCode : List Instr := scalarAdvanceArray.toList
def scalarStopHead : Array Instr := inline_code% 1 3377 3
def scalarStopTail : Array Instr := inline_code% 1 3441 1
def scalarStopCode : List Instr := scalarStopHead.toList++scalarStopTail.toList
def scalarInactiveArray : Array Instr := inline_code% 1 3360 2
def scalarInactiveCode : List Instr := scalarInactiveArray.toList

theorem scalar_advance_pin : scalarAdvanceCode = (sourceCode.toList.drop 83).take 3 := by decide +kernel
theorem scalar_stop_pin : scalarStopCode = [3377,3378,3379,3441].map atScalar := by decide +kernel
theorem scalar_inactive_pin : scalarInactiveCode = [3360,3361].map atScalar := by decide +kernel

theorem scalar_advance_cursor (s : Arm64.State) :
    (Lower.execList scalarAdvanceCode s).x 5 = s.x 5+1 := by
  simp [scalarAdvanceCode,scalarAdvanceArray,Arm64.execAdd,Arm64.execLogical,
    Arm64.operand,Arm64.shift,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.readX,Arm64.State.writeX,Lower.add_value,
    show (5 : Fin 31).val = 5 from rfl]

theorem scalar_advance_pc_core (s : Arm64.State) :
    (Lower.execList [
      .addSub .x64 false false 0 5 (.imm 1),
      .logical .x64 .orr false 5 31 (.shifted 0 .lsl 0),
      .branch false 18446744073709551276#64] s).pc = s.pc-332 := by
  change s.pc+4+4+18446744073709551276#64 = s.pc-332
  rw [BitVec.sub_eq_add_neg,BitVec.add_assoc,BitVec.add_assoc]
  have constant : (4 : Addr)+4+18446744073709551276#64 = -(332 : Addr) := by decide +kernel
  exact congrArg (fun offset : Addr => s.pc+offset)
    (by simpa only [BitVec.add_assoc] using constant)

theorem scalar_advance_pc (s : Arm64.State) :
    (Lower.execList scalarAdvanceCode s).pc = s.pc-332 := by
  have parts : scalarAdvanceCode = [
      .addSub .x64 false false 0 5 (.imm 1),
      .logical .x64 .orr false 5 31 (.shifted 0 .lsl 0),
      .branch false 18446744073709551276#64] := by decide +kernel
  rw [parts]
  exact scalar_advance_pc_core s

theorem scalar_advance_gp (s : FragmentV1Machine.State) (r : Fin 31) (r0 : r.val ≠ 0) (r5 : r.val ≠ 5) :
    (Word.execute scalarAdvanceCode s).machine.x r = s.machine.x r := by
  have checked : scalarAdvanceCode.all (SShape.Split.Control.stepFrame [0,5]) = true := by decide +kernel
  apply SShape.Split.Control.execute_frame_register [0,5] scalarAdvanceCode (List.all_eq_true.mp checked) s r
  simp [r0,r5]

theorem scalar_stop_pc (s : Arm64.State) (notWord : s.x 0 ≠ 0) (notHyphen : s.x 4 ≠ 45) :
    (Lower.execList scalarStopCode s).pc = s.pc+276 := by
  have pin : scalarStopCode = scalarStopLiteral := by decide +kernel
  rw [pin]
  exact scalar_stop_core s notWord notHyphen

theorem scalar_stop_gp (s : FragmentV1Machine.State) (r : Fin 31) :
    (Word.execute scalarStopCode s).machine.x r = s.machine.x r := by
  have checked : scalarStopCode.all (SShape.Split.Control.stepFrame []) = true := by decide +kernel
  exact SShape.Split.Control.execute_frame_register [] scalarStopCode (List.all_eq_true.mp checked) s r (by simp)

theorem scalar_inactive_pc (s : Arm64.State) (inactive : s.x 7 ≤ s.x 5) :
    (Lower.execList scalarInactiveCode s).pc = s.pc+344 := by
  simp [scalarInactiveCode,scalarInactiveArray,header_flags,inactive,BitVec.add_assoc]

theorem scalar_word_branch_pc (s : Arm64.State) (word : s.x 0 = 0) :
    (Arm64.exec (atScalar 3377) s).pc = s.pc+264 := by
  simp [atScalar,sourceCode,word,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits]

#print axioms scalar_stop_pc
end SDscan.Split.InlineIdent
