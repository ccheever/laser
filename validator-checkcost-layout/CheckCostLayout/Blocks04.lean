import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0128_decision : searchedAccepted ⟨1098, 1, 2655, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1098, 1, 2655, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0128 : accepted blocks[128]! = true :=
(congrArg accepted (show blocks[128]! = ⟨1098, 1, 2655, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1098, 1, 2655, .unchanged⟩).trans block_0128_decision)

#print axioms block_0128_decision
#print axioms block_0128

theorem block_0129_decision : searchedAccepted ⟨1099, 7, 414, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1099, 7, 414, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0129 : accepted blocks[129]! = true :=
(congrArg accepted (show blocks[129]! = ⟨1099, 7, 414, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1099, 7, 414, .unchanged⟩).trans block_0129_decision)

#print axioms block_0129_decision
#print axioms block_0129

theorem block_0130_decision : searchedAccepted ⟨1106, 8, 421, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1106, 8, 421, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0130 : accepted blocks[130]! = true :=
(congrArg accepted (show blocks[130]! = ⟨1106, 8, 421, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1106, 8, 421, .deleteJump⟩).trans block_0130_decision)

#print axioms block_0130_decision
#print axioms block_0130

theorem block_0131_decision : searchedAccepted ⟨1114, 1, 428, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1114, 1, 428, .complement⟩).symm.trans (by decide +kernel)

theorem block_0131 : accepted blocks[131]! = true :=
(congrArg accepted (show blocks[131]! = ⟨1114, 1, 428, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1114, 1, 428, .complement⟩).trans block_0131_decision)

#print axioms block_0131_decision
#print axioms block_0131

theorem block_0132_decision : searchedAccepted ⟨1115, 4, 2656, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1115, 4, 2656, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0132 : accepted blocks[132]! = true :=
(congrArg accepted (show blocks[132]! = ⟨1115, 4, 2656, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1115, 4, 2656, .unchanged⟩).trans block_0132_decision)

#print axioms block_0132_decision
#print axioms block_0132

theorem block_0133_decision : searchedAccepted ⟨1119, 1, 2660, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1119, 1, 2660, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0133 : accepted blocks[133]! = true :=
(congrArg accepted (show blocks[133]! = ⟨1119, 1, 2660, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1119, 1, 2660, .unchanged⟩).trans block_0133_decision)

#print axioms block_0133_decision
#print axioms block_0133

theorem block_0134_decision : searchedAccepted ⟨1120, 3, 2661, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1120, 3, 2661, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0134 : accepted blocks[134]! = true :=
(congrArg accepted (show blocks[134]! = ⟨1120, 3, 2661, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1120, 3, 2661, .unchanged⟩).trans block_0134_decision)

#print axioms block_0134_decision
#print axioms block_0134

theorem block_0135_decision : searchedAccepted ⟨1123, 1, 2664, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1123, 1, 2664, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0135 : accepted blocks[135]! = true :=
(congrArg accepted (show blocks[135]! = ⟨1123, 1, 2664, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1123, 1, 2664, .unchanged⟩).trans block_0135_decision)

#print axioms block_0135_decision
#print axioms block_0135

theorem block_0136_decision : searchedAccepted ⟨1124, 1, 429, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1124, 1, 429, .complement⟩).symm.trans (by decide +kernel)

theorem block_0136 : accepted blocks[136]! = true :=
(congrArg accepted (show blocks[136]! = ⟨1124, 1, 429, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1124, 1, 429, .complement⟩).trans block_0136_decision)

#print axioms block_0136_decision
#print axioms block_0136

theorem block_0137_decision : searchedAccepted ⟨1125, 3, 2665, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1125, 3, 2665, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0137 : accepted blocks[137]! = true :=
(congrArg accepted (show blocks[137]! = ⟨1125, 3, 2665, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1125, 3, 2665, .unchanged⟩).trans block_0137_decision)

#print axioms block_0137_decision
#print axioms block_0137

theorem block_0138_decision : searchedAccepted ⟨1128, 1, 2668, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1128, 1, 2668, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0138 : accepted blocks[138]! = true :=
(congrArg accepted (show blocks[138]! = ⟨1128, 1, 2668, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1128, 1, 2668, .unchanged⟩).trans block_0138_decision)

#print axioms block_0138_decision
#print axioms block_0138

theorem block_0139_decision : searchedAccepted ⟨1129, 7, 430, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1129, 7, 430, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0139 : accepted blocks[139]! = true :=
(congrArg accepted (show blocks[139]! = ⟨1129, 7, 430, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1129, 7, 430, .unchanged⟩).trans block_0139_decision)

#print axioms block_0139_decision
#print axioms block_0139

theorem block_0140_decision : searchedAccepted ⟨1136, 14, 437, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1136, 14, 437, .complement⟩).symm.trans (by decide +kernel)

theorem block_0140 : accepted blocks[140]! = true :=
(congrArg accepted (show blocks[140]! = ⟨1136, 14, 437, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1136, 14, 437, .complement⟩).trans block_0140_decision)

#print axioms block_0140_decision
#print axioms block_0140

theorem block_0141_decision : searchedAccepted ⟨1150, 5, 2669, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1150, 5, 2669, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0141 : accepted blocks[141]! = true :=
(congrArg accepted (show blocks[141]! = ⟨1150, 5, 2669, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1150, 5, 2669, .unchanged⟩).trans block_0141_decision)

#print axioms block_0141_decision
#print axioms block_0141

theorem block_0142_decision : searchedAccepted ⟨1155, 1, 451, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1155, 1, 451, .complement⟩).symm.trans (by decide +kernel)

theorem block_0142 : accepted blocks[142]! = true :=
(congrArg accepted (show blocks[142]! = ⟨1155, 1, 451, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1155, 1, 451, .complement⟩).trans block_0142_decision)

#print axioms block_0142_decision
#print axioms block_0142

theorem block_0143_decision : searchedAccepted ⟨1156, 5, 2674, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1156, 5, 2674, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0143 : accepted blocks[143]! = true :=
(congrArg accepted (show blocks[143]! = ⟨1156, 5, 2674, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1156, 5, 2674, .unchanged⟩).trans block_0143_decision)

#print axioms block_0143_decision
#print axioms block_0143

theorem block_0144_decision : searchedAccepted ⟨1161, 1, 452, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1161, 1, 452, .complement⟩).symm.trans (by decide +kernel)

theorem block_0144 : accepted blocks[144]! = true :=
(congrArg accepted (show blocks[144]! = ⟨1161, 1, 452, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1161, 1, 452, .complement⟩).trans block_0144_decision)

#print axioms block_0144_decision
#print axioms block_0144

theorem block_0145_decision : searchedAccepted ⟨1162, 1, 2679, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1162, 1, 2679, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0145 : accepted blocks[145]! = true :=
(congrArg accepted (show blocks[145]! = ⟨1162, 1, 2679, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1162, 1, 2679, .unchanged⟩).trans block_0145_decision)

#print axioms block_0145_decision
#print axioms block_0145

theorem block_0146_decision : searchedAccepted ⟨1163, 5, 453, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1163, 5, 453, .complement⟩).symm.trans (by decide +kernel)

theorem block_0146 : accepted blocks[146]! = true :=
(congrArg accepted (show blocks[146]! = ⟨1163, 5, 453, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1163, 5, 453, .complement⟩).trans block_0146_decision)

#print axioms block_0146_decision
#print axioms block_0146

theorem block_0147_decision : searchedAccepted ⟨1168, 5, 2216, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1168, 5, 2216, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0147 : accepted blocks[147]! = true :=
(congrArg accepted (show blocks[147]! = ⟨1168, 5, 2216, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1168, 5, 2216, .unchanged⟩).trans block_0147_decision)

#print axioms block_0147_decision
#print axioms block_0147

theorem block_0148_decision : searchedAccepted ⟨1173, 1, 458, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1173, 1, 458, .complement⟩).symm.trans (by decide +kernel)

theorem block_0148 : accepted blocks[148]! = true :=
(congrArg accepted (show blocks[148]! = ⟨1173, 1, 458, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1173, 1, 458, .complement⟩).trans block_0148_decision)

#print axioms block_0148_decision
#print axioms block_0148

theorem block_0149_decision : searchedAccepted ⟨1174, 5, 2045, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1174, 5, 2045, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0149 : accepted blocks[149]! = true :=
(congrArg accepted (show blocks[149]! = ⟨1174, 5, 2045, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1174, 5, 2045, .unchanged⟩).trans block_0149_decision)

#print axioms block_0149_decision
#print axioms block_0149

theorem block_0150_decision : searchedAccepted ⟨1179, 5, 2050, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1179, 5, 2050, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0150 : accepted blocks[150]! = true :=
(congrArg accepted (show blocks[150]! = ⟨1179, 5, 2050, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1179, 5, 2050, .deleteJump⟩).trans block_0150_decision)

#print axioms block_0150_decision
#print axioms block_0150

theorem block_0151_decision : searchedAccepted ⟨1184, 1, 2054, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1184, 1, 2054, .complement⟩).symm.trans (by decide +kernel)

theorem block_0151 : accepted blocks[151]! = true :=
(congrArg accepted (show blocks[151]! = ⟨1184, 1, 2054, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1184, 1, 2054, .complement⟩).trans block_0151_decision)

#print axioms block_0151_decision
#print axioms block_0151

theorem block_0152_decision : searchedAccepted ⟨1185, 1, 2680, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1185, 1, 2680, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0152 : accepted blocks[152]! = true :=
(congrArg accepted (show blocks[152]! = ⟨1185, 1, 2680, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1185, 1, 2680, .unchanged⟩).trans block_0152_decision)

#print axioms block_0152_decision
#print axioms block_0152

theorem block_0153_decision : searchedAccepted ⟨1186, 4, 2055, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1186, 4, 2055, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0153 : accepted blocks[153]! = true :=
(congrArg accepted (show blocks[153]! = ⟨1186, 4, 2055, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1186, 4, 2055, .unchanged⟩).trans block_0153_decision)

#print axioms block_0153_decision
#print axioms block_0153

theorem block_0154_decision : searchedAccepted ⟨1190, 1, 2059, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1190, 1, 2059, .complement⟩).symm.trans (by decide +kernel)

theorem block_0154 : accepted blocks[154]! = true :=
(congrArg accepted (show blocks[154]! = ⟨1190, 1, 2059, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1190, 1, 2059, .complement⟩).trans block_0154_decision)

#print axioms block_0154_decision
#print axioms block_0154

theorem block_0155_decision : searchedAccepted ⟨1191, 1, 2681, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1191, 1, 2681, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0155 : accepted blocks[155]! = true :=
(congrArg accepted (show blocks[155]! = ⟨1191, 1, 2681, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1191, 1, 2681, .unchanged⟩).trans block_0155_decision)

#print axioms block_0155_decision
#print axioms block_0155

theorem block_0156_decision : searchedAccepted ⟨1192, 4, 2060, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1192, 4, 2060, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0156 : accepted blocks[156]! = true :=
(congrArg accepted (show blocks[156]! = ⟨1192, 4, 2060, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1192, 4, 2060, .unchanged⟩).trans block_0156_decision)

#print axioms block_0156_decision
#print axioms block_0156

theorem block_0157_decision : searchedAccepted ⟨1196, 1, 2064, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1196, 1, 2064, .complement⟩).symm.trans (by decide +kernel)

theorem block_0157 : accepted blocks[157]! = true :=
(congrArg accepted (show blocks[157]! = ⟨1196, 1, 2064, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1196, 1, 2064, .complement⟩).trans block_0157_decision)

#print axioms block_0157_decision
#print axioms block_0157

theorem block_0158_decision : searchedAccepted ⟨1197, 1, 2682, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1197, 1, 2682, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0158 : accepted blocks[158]! = true :=
(congrArg accepted (show blocks[158]! = ⟨1197, 1, 2682, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1197, 1, 2682, .unchanged⟩).trans block_0158_decision)

#print axioms block_0158_decision
#print axioms block_0158

theorem block_0159_decision : searchedAccepted ⟨1198, 4, 2065, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1198, 4, 2065, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0159 : accepted blocks[159]! = true :=
(congrArg accepted (show blocks[159]! = ⟨1198, 4, 2065, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1198, 4, 2065, .unchanged⟩).trans block_0159_decision)

#print axioms block_0159_decision
#print axioms block_0159

theorem group_04 : checkedRange 128 32 :=
  (range_cons (start := 128) (count := 31) block_0128 (range_cons (start := 129) (count := 30) block_0129 (range_cons (start := 130) (count := 29) block_0130 (range_cons (start := 131) (count := 28) block_0131 (range_cons (start := 132) (count := 27) block_0132 (range_cons (start := 133) (count := 26) block_0133 (range_cons (start := 134) (count := 25) block_0134 (range_cons (start := 135) (count := 24) block_0135 (range_cons (start := 136) (count := 23) block_0136 (range_cons (start := 137) (count := 22) block_0137 (range_cons (start := 138) (count := 21) block_0138 (range_cons (start := 139) (count := 20) block_0139 (range_cons (start := 140) (count := 19) block_0140 (range_cons (start := 141) (count := 18) block_0141 (range_cons (start := 142) (count := 17) block_0142 (range_cons (start := 143) (count := 16) block_0143 (range_cons (start := 144) (count := 15) block_0144 (range_cons (start := 145) (count := 14) block_0145 (range_cons (start := 146) (count := 13) block_0146 (range_cons (start := 147) (count := 12) block_0147 (range_cons (start := 148) (count := 11) block_0148 (range_cons (start := 149) (count := 10) block_0149 (range_cons (start := 150) (count := 9) block_0150 (range_cons (start := 151) (count := 8) block_0151 (range_cons (start := 152) (count := 7) block_0152 (range_cons (start := 153) (count := 6) block_0153 (range_cons (start := 154) (count := 5) block_0154 (range_cons (start := 155) (count := 4) block_0155 (range_cons (start := 156) (count := 3) block_0156 (range_cons (start := 157) (count := 2) block_0157 (range_cons (start := 158) (count := 1) block_0158 (range_cons (start := 159) (count := 0) block_0159 (range_nil 160)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
