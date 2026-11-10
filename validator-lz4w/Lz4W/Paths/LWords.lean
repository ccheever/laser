import Lz4W.Paths.LCommon

-- @ref LLP 0010.002#2-choices — reuse Image.decoded_eq without changing statements.

/-! [observed] Kernel-checked literal-word lookup equations.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — pin every local execution to the image.
-/
namespace Lz4W.Paths.L
open Validator Arm64
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem word_of_decode (j : Nat) (w : BitVec 32) (i : Instr)
    (hw : Image.words[j]? = some w) (hd : decode w = some i) : word j = i := by
  have h := congrArg (fun xs : List (Option Instr) => xs[j]?) Image.decodes
  simp only [List.getElem?_map,hw,hd,Option.map_some] at h
  unfold word
  cases hi : Image.instructions[j]? with
  | none => simp only [hi,Option.map_none,reduceCtorEq] at h
  | some i' =>
    simp only [hi,Option.map_some,Option.some.injEq] at h
    simpa only [Option.getD_some] using h.symm

@[simp] theorem word_64 : word 64 = .addSub .x64 true false 12 1 (.shifted 0 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_65 : word 65 = .addSub .x64 true true 31 7 (.shifted 12 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_66 : word 66 = .branchCond 8 (BitVec.ofInt 64 672) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_67 : word 67 = .addSub .x64 true false 13 3 (.shifted 2 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_68 : word 68 = .addSub .x64 true true 31 7 (.shifted 13 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_69 : word 69 = .branchCond 8 (BitVec.ofInt 64 660) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_70 : word 70 = .addSub .x64 false false 11 0 (.shifted 7 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_71 : word 71 = .addSub .x64 false false 10 2 (.shifted 7 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_72 : word 72 = .addSub .x64 true false 12 12 (.shifted 7 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_73 : word 73 = .addSub .x64 true false 13 13 (.shifted 7 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_74 : word 74 = .addSub .x64 true true 31 12 (.imm 31) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_75 : word 75 = .condCompare .x64 true 13 (.imm 31) 8 0 := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_76 : word 76 = .branchCond 9 (BitVec.ofInt 64 40) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_77 : word 77 = .memory true .q 0 0 (.post 16) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_78 : word 78 = .memory true .q 1 0 (.post 16) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_79 : word 79 = .memory false .q 0 2 (.post 16) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_80 : word 80 = .memory false .q 1 2 (.post 16) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_81 : word 81 = .addSub .x64 true true 31 2 (.shifted 10 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_82 : word 82 = .branchCond 3 (BitVec.ofInt 64 (-20)) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_83 : word 83 = .logical .x64 .orr false 0 31 (.shifted 11 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_84 : word 84 = .logical .x64 .orr false 2 31 (.shifted 10 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_85 : word 85 = .branch false (BitVec.ofInt 64 92) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_86 : word 86 = .addSub .x64 true true 31 7 (.imm 16) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_87 : word 87 = .branchCond 3 (BitVec.ofInt 64 24) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_88 : word 88 = .memory true .q 0 0 (.post 16) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_89 : word 89 = .memory false .q 0 2 (.post 16) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_90 : word 90 = .addSub .x64 true false 7 7 (.imm 16) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_91 : word 91 = .addSub .x64 true true 31 7 (.imm 16) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_92 : word 92 = .branchCond 2 (BitVec.ofInt 64 (-16)) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_93 : word 93 = .testBranch false 7 3 (BitVec.ofInt 64 12) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_94 : word 94 = .memory true .x 12 0 (.post 8) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_95 : word 95 = .memory false .x 12 2 (.post 8) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_96 : word 96 = .testBranch false 7 2 (BitVec.ofInt 64 12) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_97 : word 97 = .memory true .w 12 0 (.post 4) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_98 : word 98 = .memory false .w 12 2 (.post 4) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_99 : word 99 = .testBranch false 7 1 (BitVec.ofInt 64 12) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_100 : word 100 = .memory true .h 12 0 (.post 2) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_101 : word 101 = .memory false .h 12 2 (.post 2) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_102 : word 102 = .testBranch false 7 0 (BitVec.ofInt 64 12) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_103 : word 103 = .memory true .b 12 0 (.post 1) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_104 : word 104 = .memory false .b 12 2 (.post 1) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_105 : word 105 = .bitfield .w32 false 7 6 4 31 := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_106 : word 106 = .addSub .x64 true true 31 0 (.shifted 1 .lsl 0) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

@[simp] theorem word_107 : word 107 = .branchCond 0 (BitVec.ofInt 64 516) := by
  unfold word
  rw [Image.lookup_eq]
  rfl

end Lz4W.Paths.L
