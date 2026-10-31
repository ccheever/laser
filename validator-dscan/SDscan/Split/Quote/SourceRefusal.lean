import SDscan.Split.Quote.AtCode
import SDscan.Split.Quote.CommonExhaustion

/-! [inferred] Locate the exact refusal and root recovery instructions. The
status store cannot overwrite the distinct saved-LR word, even modulo 2^64.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the actual exhaustion return path.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def refusalIds : List Nat := [3719,3720,3721,3722,3723,3724,4357,4358]
def recoveryIds : List Nat := (List.range 23).map (738+·)

theorem refusal_source_words : sourceWords refusalIds = refusal := by decide +kernel
theorem recovery_source_words : sourceWords recoveryIds = recovery := by decide +kernel

theorem refusal_atCode (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3719))
    (openQuote : state.machine.x 21 = 0#64) : AtCode refusalIds refusal state := by
  simp +instances [AtCode,refusalIds,refusal,Word.exec,exec_cb,Arm64.execMoveWide,Arm64.execLogical,
    openQuote,pc,Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,BitVec.add_assoc]

theorem refusal_located (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3719))
    (openQuote : state.machine.x 21 = 0#64) : Word.Located sourceImage refusal state := by
  apply atCode_located refusalIds refusal state refusal_source_words (refusal_atCode state pc openQuote)
  have checked : refusalIds.all (fun i => decide (i < 4359)) = true := by decide +kernel
  intro i member
  exact of_decide_eq_true (List.all_eq_true.mp checked i member)

theorem refusal_saved_lr (s : Arm64.State) (openQuote : s.x 21 = 0#64) :
    (execList refusal s).pc = s.mem.readLE (s.x 6+0x49f0) 8 := by
  rw [(refusal_lr s openQuote).2,(refusal_lr s openQuote).1,(refusal_status s openQuote).2.2]
  apply Lower.FragmentV1.readLE_writeLE_frame
  intro i hi j hj equal
  rw [BitVec.add_assoc,BitVec.add_assoc] at equal
  have canceled := (BitVec.add_right_inj (s.x 6)).mp equal
  have numeric := congrArg BitVec.toNat canceled
  have left : ((0x49f0 : Addr)+BitVec.ofNat 64 i).toNat = 0x49f0+i := Lower.add_toNat _ i (by change 0x49f0+i < 2^64; omega)
  have right : ((0x47e8 : Addr)+BitVec.ofNat 64 j).toNat = 0x47e8+j := Lower.add_toNat _ j (by change 0x47e8+j < 2^64; omega)
  rw [left,right] at numeric
  omega

theorem recovery_atCode (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*738))
    (status : state.machine.mem.readLE (state.machine.x 6+0x47e8) 8 = 5#64) :
    AtCode recoveryIds recovery state := by
  have statusLit : state.machine.mem.readLE (state.machine.x 6+0x47e8#64) 8 = 5#64 := status
  change AtCode [738,739,740,741,742,743,744,745,746,747,748,749,750,751,752,753,754,755,756,757,758,759,760] recovery state
  simp +instances (maxSteps := 200000) [AtCode,recovery,Word.exec,exec_sub,stackOperand,condition0,
    Arm64.execMemory,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,pc,status,statusLit,BitVec.add_assoc,BitVec.ofNat_eq_ofNat]

theorem recovery_located (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*738))
    (status : state.machine.mem.readLE (state.machine.x 6+0x47e8) 8 = 5#64) :
    Word.Located sourceImage recovery state := by
  apply atCode_located recoveryIds recovery state recovery_source_words (recovery_atCode state pc status)
  have checked : recoveryIds.all (fun i => decide (i < 4359)) = true := by decide +kernel
  intro i member
  exact of_decide_eq_true (List.all_eq_true.mp checked i member)

theorem recovery_finished (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*738))
    (status : state.machine.mem.readLE (state.machine.x 6+0x47e8) 8 = 5#64) :
    (Word.execute recovery state).machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*761) := by
  have statusLit : state.machine.mem.readLE (state.machine.x 6+0x47e8#64) 8 = 5#64 := status
  rw [Word.execute_machine]
  simp +instances (maxSteps := 200000) [recovery,execList,exec_sub,stackOperand,condition0,
    Arm64.execMemory,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,pc,status,statusLit,BitVec.add_assoc,BitVec.ofNat_eq_ofNat]

#print axioms refusal_saved_lr
#print axioms recovery_located
end SDscan.Split.Quote
