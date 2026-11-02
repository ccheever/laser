import CheckCost.Lz4.Table
import Lz4W.Paths.LWords

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.LWords
open Validator Arm64 Lz4W Lz4W.Paths.L
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem word_64 : word 64 = .addSub .x64 true false 12 1 (.shifted 0 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_64

theorem word_65 : word 65 = .addSub .x64 true true 31 7 (.shifted 12 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_65

theorem word_66 : word 66 = .branchCond 8 (BitVec.ofInt 64 672) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_66

theorem word_67 : word 67 = .addSub .x64 true false 13 3 (.shifted 2 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_67

theorem word_68 : word 68 = .addSub .x64 true true 31 7 (.shifted 13 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_68

theorem word_69 : word 69 = .branchCond 8 (BitVec.ofInt 64 660) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_69

theorem word_70 : word 70 = .addSub .x64 false false 11 0 (.shifted 7 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_70

theorem word_71 : word 71 = .addSub .x64 false false 10 2 (.shifted 7 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_71

theorem word_72 : word 72 = .addSub .x64 true false 12 12 (.shifted 7 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_72

theorem word_73 : word 73 = .addSub .x64 true false 13 13 (.shifted 7 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_73

theorem word_74 : word 74 = .addSub .x64 true true 31 12 (.imm 31) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_74

theorem word_75 : word 75 = .condCompare .x64 true 13 (.imm 31) 8 0 := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_75

theorem word_76 : word 76 = .branchCond 9 (BitVec.ofInt 64 40) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_76

theorem word_77 : word 77 = .memory true .q 0 0 (.post 16) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_77

theorem word_78 : word 78 = .memory true .q 1 0 (.post 16) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_78

theorem word_79 : word 79 = .memory false .q 0 2 (.post 16) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_79

theorem word_80 : word 80 = .memory false .q 1 2 (.post 16) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_80

theorem word_81 : word 81 = .addSub .x64 true true 31 2 (.shifted 10 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_81

theorem word_82 : word 82 = .branchCond 3 (BitVec.ofInt 64 (-20)) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_82

theorem word_83 : word 83 = .logical .x64 .orr false 0 31 (.shifted 11 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_83

theorem word_84 : word 84 = .logical .x64 .orr false 2 31 (.shifted 10 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_84

theorem word_85 : word 85 = .branch false (BitVec.ofInt 64 92) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_85

theorem word_86 : word 86 = .addSub .x64 true true 31 7 (.imm 16) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_86

theorem word_87 : word 87 = .branchCond 3 (BitVec.ofInt 64 24) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_87

theorem word_88 : word 88 = .memory true .q 0 0 (.post 16) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_88

theorem word_89 : word 89 = .memory false .q 0 2 (.post 16) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_89

theorem word_90 : word 90 = .addSub .x64 true false 7 7 (.imm 16) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_90

theorem word_91 : word 91 = .addSub .x64 true true 31 7 (.imm 16) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_91

theorem word_92 : word 92 = .branchCond 2 (BitVec.ofInt 64 (-16)) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_92

theorem word_93 : word 93 = .testBranch false 7 3 (BitVec.ofInt 64 12) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_93

theorem word_94 : word 94 = .memory true .x 12 0 (.post 8) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_94

theorem word_95 : word 95 = .memory false .x 12 2 (.post 8) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_95

theorem word_96 : word 96 = .testBranch false 7 2 (BitVec.ofInt 64 12) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_96

theorem word_97 : word 97 = .memory true .w 12 0 (.post 4) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_97

theorem word_98 : word 98 = .memory false .w 12 2 (.post 4) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_98

theorem word_99 : word 99 = .testBranch false 7 1 (BitVec.ofInt 64 12) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_99

theorem word_100 : word 100 = .memory true .h 12 0 (.post 2) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_100

theorem word_101 : word 101 = .memory false .h 12 2 (.post 2) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_101

theorem word_102 : word 102 = .testBranch false 7 0 (BitVec.ofInt 64 12) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_102

theorem word_103 : word 103 = .memory true .b 12 0 (.post 1) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_103

theorem word_104 : word 104 = .memory false .b 12 2 (.post 1) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_104

theorem word_105 : word 105 = .bitfield .w32 false 7 6 4 31 := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_105

theorem word_106 : word 106 = .addSub .x64 true true 31 0 (.shifted 1 .lsl 0) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_106

theorem word_107 : word 107 = .branchCond 0 (BitVec.ofInt 64 516) := by
  unfold word
  rw [array_lookup_eq]
  rfl

#print axioms word_107

end CheckCost.Lz4.ArrayFacts.LWords
