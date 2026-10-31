import Lz4W.Paths.LCommon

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
  exact word_of_decode 64 0xcb00002c (.addSub .x64 true false 12 1 (.shifted 0 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_65 : word 65 = .addSub .x64 true true 31 7 (.shifted 12 .lsl 0) := by
  exact word_of_decode 65 0xeb0c00ff (.addSub .x64 true true 31 7 (.shifted 12 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_66 : word 66 = .branchCond 8 (BitVec.ofInt 64 672) := by
  exact word_of_decode 66 0x54001508 (.branchCond 8 (BitVec.ofInt 64 672)) (by rfl) (by decide)

@[simp] theorem word_67 : word 67 = .addSub .x64 true false 13 3 (.shifted 2 .lsl 0) := by
  exact word_of_decode 67 0xcb02006d (.addSub .x64 true false 13 3 (.shifted 2 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_68 : word 68 = .addSub .x64 true true 31 7 (.shifted 13 .lsl 0) := by
  exact word_of_decode 68 0xeb0d00ff (.addSub .x64 true true 31 7 (.shifted 13 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_69 : word 69 = .branchCond 8 (BitVec.ofInt 64 660) := by
  exact word_of_decode 69 0x540014a8 (.branchCond 8 (BitVec.ofInt 64 660)) (by rfl) (by decide)

@[simp] theorem word_70 : word 70 = .addSub .x64 false false 11 0 (.shifted 7 .lsl 0) := by
  exact word_of_decode 70 0x8b07000b (.addSub .x64 false false 11 0 (.shifted 7 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_71 : word 71 = .addSub .x64 false false 10 2 (.shifted 7 .lsl 0) := by
  exact word_of_decode 71 0x8b07004a (.addSub .x64 false false 10 2 (.shifted 7 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_72 : word 72 = .addSub .x64 true false 12 12 (.shifted 7 .lsl 0) := by
  exact word_of_decode 72 0xcb07018c (.addSub .x64 true false 12 12 (.shifted 7 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_73 : word 73 = .addSub .x64 true false 13 13 (.shifted 7 .lsl 0) := by
  exact word_of_decode 73 0xcb0701ad (.addSub .x64 true false 13 13 (.shifted 7 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_74 : word 74 = .addSub .x64 true true 31 12 (.imm 31) := by
  exact word_of_decode 74 0xf1007d9f (.addSub .x64 true true 31 12 (.imm 31)) (by rfl) (by decide)

@[simp] theorem word_75 : word 75 = .condCompare .x64 true 13 (.imm 31) 8 0 := by
  exact word_of_decode 75 0xfa5f89a0 (.condCompare .x64 true 13 (.imm 31) 8 0) (by rfl) (by decide)

@[simp] theorem word_76 : word 76 = .branchCond 9 (BitVec.ofInt 64 40) := by
  exact word_of_decode 76 0x54000149 (.branchCond 9 (BitVec.ofInt 64 40)) (by rfl) (by decide)

@[simp] theorem word_77 : word 77 = .memory true .q 0 0 (.post 16) := by
  exact word_of_decode 77 0x3cc10400 (.memory true .q 0 0 (.post 16)) (by rfl) (by decide)

@[simp] theorem word_78 : word 78 = .memory true .q 1 0 (.post 16) := by
  exact word_of_decode 78 0x3cc10401 (.memory true .q 1 0 (.post 16)) (by rfl) (by decide)

@[simp] theorem word_79 : word 79 = .memory false .q 0 2 (.post 16) := by
  exact word_of_decode 79 0x3c810440 (.memory false .q 0 2 (.post 16)) (by rfl) (by decide)

@[simp] theorem word_80 : word 80 = .memory false .q 1 2 (.post 16) := by
  exact word_of_decode 80 0x3c810441 (.memory false .q 1 2 (.post 16)) (by rfl) (by decide)

@[simp] theorem word_81 : word 81 = .addSub .x64 true true 31 2 (.shifted 10 .lsl 0) := by
  exact word_of_decode 81 0xeb0a005f (.addSub .x64 true true 31 2 (.shifted 10 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_82 : word 82 = .branchCond 3 (BitVec.ofInt 64 (-20)) := by
  exact word_of_decode 82 0x54ffff63 (.branchCond 3 (BitVec.ofInt 64 (-20))) (by rfl) (by decide)

@[simp] theorem word_83 : word 83 = .logical .x64 .orr false 0 31 (.shifted 11 .lsl 0) := by
  exact word_of_decode 83 0xaa0b03e0 (.logical .x64 .orr false 0 31 (.shifted 11 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_84 : word 84 = .logical .x64 .orr false 2 31 (.shifted 10 .lsl 0) := by
  exact word_of_decode 84 0xaa0a03e2 (.logical .x64 .orr false 2 31 (.shifted 10 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_85 : word 85 = .branch false (BitVec.ofInt 64 92) := by
  exact word_of_decode 85 0x14000017 (.branch false (BitVec.ofInt 64 92)) (by rfl) (by decide)

@[simp] theorem word_86 : word 86 = .addSub .x64 true true 31 7 (.imm 16) := by
  exact word_of_decode 86 0xf10040ff (.addSub .x64 true true 31 7 (.imm 16)) (by rfl) (by decide)

@[simp] theorem word_87 : word 87 = .branchCond 3 (BitVec.ofInt 64 24) := by
  exact word_of_decode 87 0x540000c3 (.branchCond 3 (BitVec.ofInt 64 24)) (by rfl) (by decide)

@[simp] theorem word_88 : word 88 = .memory true .q 0 0 (.post 16) := by
  exact word_of_decode 88 0x3cc10400 (.memory true .q 0 0 (.post 16)) (by rfl) (by decide)

@[simp] theorem word_89 : word 89 = .memory false .q 0 2 (.post 16) := by
  exact word_of_decode 89 0x3c810440 (.memory false .q 0 2 (.post 16)) (by rfl) (by decide)

@[simp] theorem word_90 : word 90 = .addSub .x64 true false 7 7 (.imm 16) := by
  exact word_of_decode 90 0xd10040e7 (.addSub .x64 true false 7 7 (.imm 16)) (by rfl) (by decide)

@[simp] theorem word_91 : word 91 = .addSub .x64 true true 31 7 (.imm 16) := by
  exact word_of_decode 91 0xf10040ff (.addSub .x64 true true 31 7 (.imm 16)) (by rfl) (by decide)

@[simp] theorem word_92 : word 92 = .branchCond 2 (BitVec.ofInt 64 (-16)) := by
  exact word_of_decode 92 0x54ffff82 (.branchCond 2 (BitVec.ofInt 64 (-16))) (by rfl) (by decide)

@[simp] theorem word_93 : word 93 = .testBranch false 7 3 (BitVec.ofInt 64 12) := by
  exact word_of_decode 93 0x36180067 (.testBranch false 7 3 (BitVec.ofInt 64 12)) (by rfl) (by decide)

@[simp] theorem word_94 : word 94 = .memory true .x 12 0 (.post 8) := by
  exact word_of_decode 94 0xf840840c (.memory true .x 12 0 (.post 8)) (by rfl) (by decide)

@[simp] theorem word_95 : word 95 = .memory false .x 12 2 (.post 8) := by
  exact word_of_decode 95 0xf800844c (.memory false .x 12 2 (.post 8)) (by rfl) (by decide)

@[simp] theorem word_96 : word 96 = .testBranch false 7 2 (BitVec.ofInt 64 12) := by
  exact word_of_decode 96 0x36100067 (.testBranch false 7 2 (BitVec.ofInt 64 12)) (by rfl) (by decide)

@[simp] theorem word_97 : word 97 = .memory true .w 12 0 (.post 4) := by
  exact word_of_decode 97 0xb840440c (.memory true .w 12 0 (.post 4)) (by rfl) (by decide)

@[simp] theorem word_98 : word 98 = .memory false .w 12 2 (.post 4) := by
  exact word_of_decode 98 0xb800444c (.memory false .w 12 2 (.post 4)) (by rfl) (by decide)

@[simp] theorem word_99 : word 99 = .testBranch false 7 1 (BitVec.ofInt 64 12) := by
  exact word_of_decode 99 0x36080067 (.testBranch false 7 1 (BitVec.ofInt 64 12)) (by rfl) (by decide)

@[simp] theorem word_100 : word 100 = .memory true .h 12 0 (.post 2) := by
  exact word_of_decode 100 0x7840240c (.memory true .h 12 0 (.post 2)) (by rfl) (by decide)

@[simp] theorem word_101 : word 101 = .memory false .h 12 2 (.post 2) := by
  exact word_of_decode 101 0x7800244c (.memory false .h 12 2 (.post 2)) (by rfl) (by decide)

@[simp] theorem word_102 : word 102 = .testBranch false 7 0 (BitVec.ofInt 64 12) := by
  exact word_of_decode 102 0x36000067 (.testBranch false 7 0 (BitVec.ofInt 64 12)) (by rfl) (by decide)

@[simp] theorem word_103 : word 103 = .memory true .b 12 0 (.post 1) := by
  exact word_of_decode 103 0x3840140c (.memory true .b 12 0 (.post 1)) (by rfl) (by decide)

@[simp] theorem word_104 : word 104 = .memory false .b 12 2 (.post 1) := by
  exact word_of_decode 104 0x3800144c (.memory false .b 12 2 (.post 1)) (by rfl) (by decide)

@[simp] theorem word_105 : word 105 = .bitfield .w32 false 7 6 4 31 := by
  exact word_of_decode 105 0x53047cc7 (.bitfield .w32 false 7 6 4 31) (by rfl) (by decide)

@[simp] theorem word_106 : word 106 = .addSub .x64 true true 31 0 (.shifted 1 .lsl 0) := by
  exact word_of_decode 106 0xeb01001f (.addSub .x64 true true 31 0 (.shifted 1 .lsl 0)) (by rfl) (by decide)

@[simp] theorem word_107 : word 107 = .branchCond 0 (BitVec.ofInt 64 516) := by
  exact word_of_decode 107 0x54001020 (.branchCond 0 (BitVec.ofInt 64 516)) (by rfl) (by decide)

end Lz4W.Paths.L
