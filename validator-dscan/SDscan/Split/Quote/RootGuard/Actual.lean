import SDscan.Split.Quote.RootGuard.Frame

/-! [observed] Small literal root instruction facts and their arithmetic.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve exact CMP flags at the root guards.
-/
namespace SDscan.Split.Quote.RootGuard
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem code68 : Dead.code 68 = .memory true .x 0 6 (.offset 0x4a40) := by decide +kernel
theorem code110 : Dead.code 110 = .memory true .x 0 6 (.offset 0x4a40) := by decide +kernel
theorem code69 : Dead.code 69 = .addSub .x64 true true 31 0 (.shifted 9 .lsl 0) := by decide +kernel
theorem code70 : Dead.code 70 = .branchCond 2 0xd40 := by decide +kernel
theorem code75 : Dead.code 75 = .memory true .x 13 6 (.offset 0x4a40) := by decide +kernel
theorem code76 : Dead.code 76 = .addSub .x64 true true 31 13 (.shifted 9 .lsl 0) := by decide +kernel
theorem code77 : Dead.code 77 = .branchCond 2 28 := by decide +kernel
theorem code82 : Dead.code 82 = .addSub .x64 false false 13 13 (.imm 1) := by decide +kernel

theorem flags69 (state : FragmentV1Machine.State) :
    (Word.exec (Dead.code 69) state).machine.flags = quoteFlags (state.machine.x 0) (state.machine.x 9) := by
  rw [code69]
  change (Arm64.execAdd state.machine .x64 true true 31 0 (.shifted 9 .lsl 0)).flags = _
  simp [exec_sub,stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.operand,Arm64.shift,Arm64.Width.bits]

theorem flags76 (state : FragmentV1Machine.State) :
    (Word.exec (Dead.code 76) state).machine.flags = quoteFlags (state.machine.x 13) (state.machine.x 9) := by
  rw [code76]
  change (Arm64.execAdd state.machine .x64 true true 31 13 (.shifted 9 .lsl 0)).flags = _
  simp [exec_sub,stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.operand,Arm64.shift,Arm64.Width.bits]

theorem cursor82 (state : FragmentV1Machine.State) :
    (Word.exec (Dead.code 82) state).machine.x 13 = state.machine.x 13+1 := by
  rw [code82]
  change (Arm64.execAdd state.machine .x64 false false 13 13 (.imm 1)).x 13 = _
  simp +instances [exec_add,stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.operand,Arm64.Width.bits,show (13 : Fin 31).val = 13 from rfl]

end SDscan.Split.Quote.RootGuard
