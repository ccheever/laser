import SDscan.Split.Quote.Scalar
import Validator.Lower.FragmentV1.Memory

/-! [inferred] On exhaustion x21 is zero. The refusal suffix writes the same
status and restores LR without reading the possibly overshooting cursor.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — justify the asymmetric exhaustion continuation explicitly.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem exec_cb (s : Arm64.State) (w : Arm64.Width) (nz : Bool) (r : Arm64.Reg) (off : Addr) :
    Arm64.exec (.compareBranch w nz r off) s =
      {s with pc := if (s.read w r != 0) == nz then s.pc+off else s.pc+4} := rfl

def refusal : List Arm64.Instr := [
  .moveWide .x64 .movz 1 1 0,
  .logical .x64 .eor false 0 21 (.shifted 1 .lsl 0),
  .compareBranch .x64 false 0 20,
  .moveWide .x64 .movz 0 5 0,
  .memory false .x 0 6 (.offset 0x47e8),
  .branch false 0x9e4,
  .memory true .x 30 6 (.offset 0x49f0),
  .branchReg 30 true]

 theorem refusal_pin : (List.zip [3719,3720,3721,3722,3723,3724,4357,4358] refusal).all
    (fun pair => decide (Arm64.decode (WordTransport.wordAt 2 pair.1) = some pair.2)) = true := by decide +kernel

 theorem refusal_status (s : Arm64.State) (openQuote : s.x 21 = 0#64) :
    (execList refusal s).x 0 = 5#64 ∧ (execList refusal s).x 1 = 1#64 ∧
    (execList refusal s).mem = s.mem.writeLE (s.x 6+0x47e8) 8 5 := by
  simp +instances [refusal,execList,exec_cb,Arm64.execMoveWide,Arm64.execLogical,openQuote,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift]

 theorem refusal_cursor_dead (s t : Arm64.State)
    (left : s.x 21 = 0#64) (right : t.x 21 = 0#64)
    (frame : s.x 6 = t.x 6) (memory : s.mem = t.mem) :
    (execList refusal s).mem = (execList refusal t).mem ∧
    (execList refusal s).x 0 = (execList refusal t).x 0 ∧
    (execList refusal s).x 1 = (execList refusal t).x 1 ∧
    (execList refusal s).x 30 = (execList refusal t).x 30 ∧
    (execList refusal s).pc = (execList refusal t).pc := by
  have ls := refusal_status s left
  have rs := refusal_status t right
  refine ⟨by rw [ls.2.2,rs.2.2,frame,memory],ls.1.trans rs.1.symm,
    ls.2.1.trans rs.2.1.symm,?_,?_⟩
  all_goals simp +instances [refusal,execList,exec_cb,Arm64.execMoveWide,Arm64.execLogical,left,right,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,frame,memory,
    show (30 : Fin 31).val = 30 from rfl]

#print axioms refusal_cursor_dead
end SDscan.Split.Quote
