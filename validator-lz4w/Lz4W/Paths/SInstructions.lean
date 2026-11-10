import Lz4W.Paths.SMemory
import Validator.Lower.Conditions

-- @ref LLP 0010.002#2-choices — reuse Image.decoded_eq without changing statements.

/-! [observed] The shortcut's words and a local list-to-actual-run bridge.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — execute only the frozen image.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def instr (j : Nat) : Instr := Image.instructions[j]?.getD (.branch false 0)

theorem instr_spec (j : Nat) (hj : j < 250) : Image.instructions[j]? = some (instr j) := by
  have hb : j < Image.instructions.length := by simpa [Image.size_instructions] using hj
  simp [instr, List.getElem?_eq_getElem hb]

@[simp] theorem instr_26 : instr 26 = (.memory true .q 0 0 (.offset 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_27 : instr 27 = (.memory false .q 0 2 (.offset 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_28 : instr 28 = (.addSub .x64 false false 0 0 (.shifted 7 .lsl 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_29 : instr 29 = (.addSub .x64 false false 2 2 (.shifted 7 .lsl 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_30 : instr 30 = (.memory true .h 8 0 (.post 2) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_31 : instr 31 = (.addSub .x64 true false 12 2 (.shifted 4 .lsl 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_32 : instr 32 = (.addSub .x64 true true 31 8 (.shifted 12 .lsl 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_33 : instr 33 = (.condCompare .x64 true 8 (.imm 0) 9 4 : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_34 : instr 34 = (.branchCond 0 800 : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_35 : instr 35 = (.addSub .x64 true false 9 2 (.shifted 8 .lsl 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_36 : instr 36 = (.logical .x64 .and false 7 6 (.imm 15) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_37 : instr 37 = (.logical .x64 .orr false 5 31 (.shifted 2 .lsl 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_38 : instr 38 = (.addSub .w32 true true 31 7 (.imm 15) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_39 : instr 39 = (.branchCond 0 336 : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_40 : instr 40 = (.addSub .x64 false false 7 7 (.imm 4) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_41 : instr 41 = (.addSub .x64 false false 10 2 (.shifted 7 .lsl 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_42 : instr 42 = (.addSub .w32 true true 31 8 (.imm 8) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_43 : instr 43 = (.branchCond 3 436 : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_44 : instr 44 = (.memory true .x 12 9 (.offset 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_45 : instr 45 = (.memory false .x 12 2 (.offset 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_46 : instr 46 = (.memory true .x 13 9 (.offset 8) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_47 : instr 47 = (.memory false .x 13 2 (.offset 8) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_48 : instr 48 = (.memory true .h 12 9 (.offset 16) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_49 : instr 49 = (.memory false .h 12 2 (.offset 16) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_50 : instr 50 = (.logical .x64 .orr false 2 31 (.shifted 10 .lsl 0) : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl
@[simp] theorem instr_51 : instr 51 = (.branch false 0xffffffffffffff80 : Instr) := by
  unfold instr
  rw [Image.lookup_eq]
  rfl

end Lz4W.Paths.S
