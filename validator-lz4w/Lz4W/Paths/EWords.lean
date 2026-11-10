import Lz4W.Paths.ESupport

-- @ref LLP 0010.002#2-choices — reuse Image.decoded_eq without changing statements.

/-! [observed] Slice E's decoded words, each checked against the frozen image.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — concrete per-word certificates.
-/
namespace Lz4W.Paths.E
open Validator Arm64
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def i0 : Instr := .moveWide .x64 .movz 12 0x4000 16
theorem word0 : Image.instructions[0]? = some i0 := by
  rw [Image.lookup_eq]
  rfl

def i1 : Instr := .addSub .x64 true true 31 1 (.shifted 12 .lsl 0)
theorem word1 : Image.instructions[1]? = some i1 := by
  rw [Image.lookup_eq]
  rfl

def i2 : Instr := .branchCond 8 928
theorem word2 : Image.instructions[2]? = some i2 := by
  rw [Image.lookup_eq]
  rfl

def i3 : Instr := .addSub .x64 true true 31 3 (.shifted 12 .lsl 0)
theorem word3 : Image.instructions[3]? = some i3 := by
  rw [Image.lookup_eq]
  rfl

def i4 : Instr := .branchCond 8 920
theorem word4 : Image.instructions[4]? = some i4 := by
  rw [Image.lookup_eq]
  rfl

def i5 : Instr := .compareBranch .x64 false 1 916
theorem word5 : Image.instructions[5]? = some i5 := by
  rw [Image.lookup_eq]
  rfl

def i6 : Instr := .compareBranch .x64 false 3 956
theorem word6 : Image.instructions[6]? = some i6 := by
  rw [Image.lookup_eq]
  rfl

def i7 : Instr := .logical .x64 .orr false 4 31 (.shifted 2 .lsl 0)
theorem word7 : Image.instructions[7]? = some i7 := by
  rw [Image.lookup_eq]
  rfl

def i8 : Instr := .logical .x64 .orr false 5 31 (.shifted 2 .lsl 0)
theorem word8 : Image.instructions[8]? = some i8 := by
  rw [Image.lookup_eq]
  rfl

def i9 : Instr := .addSub .x64 true false 16 1 (.imm 17)
theorem word9 : Image.instructions[9]? = some i9 := by
  rw [Image.lookup_eq]
  rfl

def i10 : Instr := .addSub .x64 true true 31 1 (.imm 17)
theorem word10 : Image.instructions[10]? = some i10 := by
  rw [Image.lookup_eq]
  rfl

def i11 : Instr := .select .x64 .csel 16 16 31 2
theorem word11 : Image.instructions[11]? = some i11 := by
  rw [Image.lookup_eq]
  rfl

def i12 : Instr := .addSub .x64 false false 16 0 (.shifted 16 .lsl 0)
theorem word12 : Image.instructions[12]? = some i12 := by
  rw [Image.lookup_eq]
  rfl

def i13 : Instr := .addSub .x64 true false 17 3 (.imm 32)
theorem word13 : Image.instructions[13]? = some i13 := by
  rw [Image.lookup_eq]
  rfl

def i14 : Instr := .addSub .x64 true true 31 3 (.imm 32)
theorem word14 : Image.instructions[14]? = some i14 := by
  rw [Image.lookup_eq]
  rfl

def i15 : Instr := .select .x64 .csel 17 17 31 2
theorem word15 : Image.instructions[15]? = some i15 := by
  rw [Image.lookup_eq]
  rfl

def i16 : Instr := .addSub .x64 false false 17 2 (.shifted 17 .lsl 0)
theorem word16 : Image.instructions[16]? = some i16 := by
  rw [Image.lookup_eq]
  rfl

def i17 : Instr := .addSub .x64 false false 1 0 (.shifted 1 .lsl 0)
theorem word17 : Image.instructions[17]? = some i17 := by
  rw [Image.lookup_eq]
  rfl

def i18 : Instr := .addSub .x64 false false 3 2 (.shifted 3 .lsl 0)
theorem word18 : Image.instructions[18]? = some i18 := by
  rw [Image.lookup_eq]
  rfl

def i19 : Instr := .memory true .b 6 0 (.post 1)
theorem word19 : Image.instructions[19]? = some i19 := by
  rw [Image.lookup_eq]
  rfl

def i20 : Instr := .bitfield .w32 false 7 6 4 31
theorem word20 : Image.instructions[20]? = some i20 := by
  rw [Image.lookup_eq]
  rfl

def i21 : Instr := .addSub .w32 true true 31 7 (.imm 15)
theorem word21 : Image.instructions[21]? = some i21 := by
  rw [Image.lookup_eq]
  rfl

def i22 : Instr := .branchCond 0 120
theorem word22 : Image.instructions[22]? = some i22 := by
  rw [Image.lookup_eq]
  rfl

def i23 : Instr := .addSub .x64 true true 31 0 (.shifted 16 .lsl 0)
theorem word23 : Image.instructions[23]? = some i23 := by
  rw [Image.lookup_eq]
  rfl

def i24 : Instr := .condCompare .x64 true 2 (.shifted 17 .lsl 0) 9 2
theorem word24 : Image.instructions[24]? = some i24 := by
  rw [Image.lookup_eq]
  rfl

def i25 : Instr := .branchCond 2 156
theorem word25 : Image.instructions[25]? = some i25 := by
  rw [Image.lookup_eq]
  rfl

def i64 : Instr := .addSub .x64 true false 12 1 (.shifted 0 .lsl 0)
theorem word64 : Image.instructions[64]? = some i64 := by
  rw [Image.lookup_eq]
  rfl

def i65 : Instr := .addSub .x64 true true 31 7 (.shifted 12 .lsl 0)
theorem word65 : Image.instructions[65]? = some i65 := by
  rw [Image.lookup_eq]
  rfl

def i66 : Instr := .branchCond 8 672
theorem word66 : Image.instructions[66]? = some i66 := by
  rw [Image.lookup_eq]
  rfl

def i67 : Instr := .addSub .x64 true false 13 3 (.shifted 2 .lsl 0)
theorem word67 : Image.instructions[67]? = some i67 := by
  rw [Image.lookup_eq]
  rfl

def i68 : Instr := .addSub .x64 true true 31 7 (.shifted 13 .lsl 0)
theorem word68 : Image.instructions[68]? = some i68 := by
  rw [Image.lookup_eq]
  rfl

def i69 : Instr := .branchCond 8 660
theorem word69 : Image.instructions[69]? = some i69 := by
  rw [Image.lookup_eq]
  rfl

def i234 : Instr := .moveWide .w32 .movn 0 0 0
theorem word234 : Image.instructions[234]? = some i234 := by
  rw [Image.lookup_eq]
  rfl

def i235 : Instr := .branchReg 30 true
theorem word235 : Image.instructions[235]? = some i235 := by
  rw [Image.lookup_eq]
  rfl

def i245 : Instr := .addSub .x64 true true 31 1 (.imm 1)
theorem word245 : Image.instructions[245]? = some i245 := by
  rw [Image.lookup_eq]
  rfl

def i246 : Instr := .branchCond 1 (BitVec.ofInt 64 (-48))
theorem word246 : Image.instructions[246]? = some i246 := by
  rw [Image.lookup_eq]
  rfl

def i247 : Instr := .memory true .b 0 0 (.offset 0)
theorem word247 : Image.instructions[247]? = some i247 := by
  rw [Image.lookup_eq]
  rfl

def i248 : Instr := .compareBranch .w32 true 0 (BitVec.ofInt 64 (-56))
theorem word248 : Image.instructions[248]? = some i248 := by
  rw [Image.lookup_eq]
  rfl

def i249 : Instr := .branchReg 30 true
theorem word249 : Image.instructions[249]? = some i249 := by
  rw [Image.lookup_eq]
  rfl

end Lz4W.Paths.E
