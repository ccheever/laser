import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 128–159.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0128 : accepted blocks[128]! = true :=
  (congrArg accepted (show blocks[128]! = ⟨1098, 1, 2655, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1098, 1, 2655, .unchanged⟩).trans (by decide +kernel))
theorem block_0129 : accepted blocks[129]! = true :=
  (congrArg accepted (show blocks[129]! = ⟨1099, 7, 414, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1099, 7, 414, .unchanged⟩).trans (by decide +kernel))
theorem block_0130 : accepted blocks[130]! = true :=
  (congrArg accepted (show blocks[130]! = ⟨1106, 8, 421, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1106, 8, 421, .deleteJump⟩).trans (by decide +kernel))
theorem block_0131 : accepted blocks[131]! = true :=
  (congrArg accepted (show blocks[131]! = ⟨1114, 1, 428, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1114, 1, 428, .complement⟩).trans (by decide +kernel))
theorem block_0132 : accepted blocks[132]! = true :=
  (congrArg accepted (show blocks[132]! = ⟨1115, 4, 2656, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1115, 4, 2656, .unchanged⟩).trans (by decide +kernel))
theorem block_0133 : accepted blocks[133]! = true :=
  (congrArg accepted (show blocks[133]! = ⟨1119, 1, 2660, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1119, 1, 2660, .unchanged⟩).trans (by decide +kernel))
theorem block_0134 : accepted blocks[134]! = true :=
  (congrArg accepted (show blocks[134]! = ⟨1120, 3, 2661, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1120, 3, 2661, .unchanged⟩).trans (by decide +kernel))
theorem block_0135 : accepted blocks[135]! = true :=
  (congrArg accepted (show blocks[135]! = ⟨1123, 1, 2664, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1123, 1, 2664, .unchanged⟩).trans (by decide +kernel))
theorem block_0136 : accepted blocks[136]! = true :=
  (congrArg accepted (show blocks[136]! = ⟨1124, 1, 429, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1124, 1, 429, .complement⟩).trans (by decide +kernel))
theorem block_0137 : accepted blocks[137]! = true :=
  (congrArg accepted (show blocks[137]! = ⟨1125, 3, 2665, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1125, 3, 2665, .unchanged⟩).trans (by decide +kernel))
theorem block_0138 : accepted blocks[138]! = true :=
  (congrArg accepted (show blocks[138]! = ⟨1128, 1, 2668, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1128, 1, 2668, .unchanged⟩).trans (by decide +kernel))
theorem block_0139 : accepted blocks[139]! = true :=
  (congrArg accepted (show blocks[139]! = ⟨1129, 7, 430, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1129, 7, 430, .unchanged⟩).trans (by decide +kernel))
theorem block_0140 : accepted blocks[140]! = true :=
  (congrArg accepted (show blocks[140]! = ⟨1136, 14, 437, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1136, 14, 437, .complement⟩).trans (by decide +kernel))
theorem block_0141 : accepted blocks[141]! = true :=
  (congrArg accepted (show blocks[141]! = ⟨1150, 5, 2669, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1150, 5, 2669, .unchanged⟩).trans (by decide +kernel))
theorem block_0142 : accepted blocks[142]! = true :=
  (congrArg accepted (show blocks[142]! = ⟨1155, 1, 451, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1155, 1, 451, .complement⟩).trans (by decide +kernel))
theorem block_0143 : accepted blocks[143]! = true :=
  (congrArg accepted (show blocks[143]! = ⟨1156, 5, 2674, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1156, 5, 2674, .unchanged⟩).trans (by decide +kernel))
theorem block_0144 : accepted blocks[144]! = true :=
  (congrArg accepted (show blocks[144]! = ⟨1161, 1, 452, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1161, 1, 452, .complement⟩).trans (by decide +kernel))
theorem block_0145 : accepted blocks[145]! = true :=
  (congrArg accepted (show blocks[145]! = ⟨1162, 1, 2679, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1162, 1, 2679, .unchanged⟩).trans (by decide +kernel))
theorem block_0146 : accepted blocks[146]! = true :=
  (congrArg accepted (show blocks[146]! = ⟨1163, 5, 453, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1163, 5, 453, .complement⟩).trans (by decide +kernel))
theorem block_0147 : accepted blocks[147]! = true :=
  (congrArg accepted (show blocks[147]! = ⟨1168, 5, 2216, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1168, 5, 2216, .unchanged⟩).trans (by decide +kernel))
theorem block_0148 : accepted blocks[148]! = true :=
  (congrArg accepted (show blocks[148]! = ⟨1173, 1, 458, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1173, 1, 458, .complement⟩).trans (by decide +kernel))
theorem block_0149 : accepted blocks[149]! = true :=
  (congrArg accepted (show blocks[149]! = ⟨1174, 5, 2045, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1174, 5, 2045, .unchanged⟩).trans (by decide +kernel))
theorem block_0150 : accepted blocks[150]! = true :=
  (congrArg accepted (show blocks[150]! = ⟨1179, 5, 2050, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1179, 5, 2050, .deleteJump⟩).trans (by decide +kernel))
theorem block_0151 : accepted blocks[151]! = true :=
  (congrArg accepted (show blocks[151]! = ⟨1184, 1, 2054, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1184, 1, 2054, .complement⟩).trans (by decide +kernel))
theorem block_0152 : accepted blocks[152]! = true :=
  (congrArg accepted (show blocks[152]! = ⟨1185, 1, 2680, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1185, 1, 2680, .unchanged⟩).trans (by decide +kernel))
theorem block_0153 : accepted blocks[153]! = true :=
  (congrArg accepted (show blocks[153]! = ⟨1186, 4, 2055, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1186, 4, 2055, .unchanged⟩).trans (by decide +kernel))
theorem block_0154 : accepted blocks[154]! = true :=
  (congrArg accepted (show blocks[154]! = ⟨1190, 1, 2059, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1190, 1, 2059, .complement⟩).trans (by decide +kernel))
theorem block_0155 : accepted blocks[155]! = true :=
  (congrArg accepted (show blocks[155]! = ⟨1191, 1, 2681, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1191, 1, 2681, .unchanged⟩).trans (by decide +kernel))
theorem block_0156 : accepted blocks[156]! = true :=
  (congrArg accepted (show blocks[156]! = ⟨1192, 4, 2060, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1192, 4, 2060, .unchanged⟩).trans (by decide +kernel))
theorem block_0157 : accepted blocks[157]! = true :=
  (congrArg accepted (show blocks[157]! = ⟨1196, 1, 2064, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1196, 1, 2064, .complement⟩).trans (by decide +kernel))
theorem block_0158 : accepted blocks[158]! = true :=
  (congrArg accepted (show blocks[158]! = ⟨1197, 1, 2682, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1197, 1, 2682, .unchanged⟩).trans (by decide +kernel))
theorem block_0159 : accepted blocks[159]! = true :=
  (congrArg accepted (show blocks[159]! = ⟨1198, 4, 2065, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1198, 4, 2065, .unchanged⟩).trans (by decide +kernel))

theorem group_04 : checkedRange 128 32 :=
  (range_cons (start := 128) (count := 31) block_0128 (range_cons (start := 129) (count := 30) block_0129 (range_cons (start := 130) (count := 29) block_0130 (range_cons (start := 131) (count := 28) block_0131 (range_cons (start := 132) (count := 27) block_0132 (range_cons (start := 133) (count := 26) block_0133 (range_cons (start := 134) (count := 25) block_0134 (range_cons (start := 135) (count := 24) block_0135 (range_cons (start := 136) (count := 23) block_0136 (range_cons (start := 137) (count := 22) block_0137 (range_cons (start := 138) (count := 21) block_0138 (range_cons (start := 139) (count := 20) block_0139 (range_cons (start := 140) (count := 19) block_0140 (range_cons (start := 141) (count := 18) block_0141 (range_cons (start := 142) (count := 17) block_0142 (range_cons (start := 143) (count := 16) block_0143 (range_cons (start := 144) (count := 15) block_0144 (range_cons (start := 145) (count := 14) block_0145 (range_cons (start := 146) (count := 13) block_0146 (range_cons (start := 147) (count := 12) block_0147 (range_cons (start := 148) (count := 11) block_0148 (range_cons (start := 149) (count := 10) block_0149 (range_cons (start := 150) (count := 9) block_0150 (range_cons (start := 151) (count := 8) block_0151 (range_cons (start := 152) (count := 7) block_0152 (range_cons (start := 153) (count := 6) block_0153 (range_cons (start := 154) (count := 5) block_0154 (range_cons (start := 155) (count := 4) block_0155 (range_cons (start := 156) (count := 3) block_0156 (range_cons (start := 157) (count := 2) block_0157 (range_cons (start := 158) (count := 1) block_0158 (range_cons (start := 159) (count := 0) block_0159 (range_nil 160)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
