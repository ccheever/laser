import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0160_decision : searchedAccepted ⟨1202, 1, 2069, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1202, 1, 2069, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0160 : accepted blocks[160]! = true :=
(congrArg accepted (show blocks[160]! = ⟨1202, 1, 2069, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1202, 1, 2069, .unchanged⟩).trans block_0160_decision)

#print axioms block_0160_decision
#print axioms block_0160

theorem block_0161_decision : searchedAccepted ⟨1203, 1, 459, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1203, 1, 459, .complement⟩).symm.trans (by decide +kernel)

theorem block_0161 : accepted blocks[161]! = true :=
(congrArg accepted (show blocks[161]! = ⟨1203, 1, 459, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1203, 1, 459, .complement⟩).trans block_0161_decision)

#print axioms block_0161_decision
#print axioms block_0161

theorem block_0162_decision : searchedAccepted ⟨1204, 1, 2683, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1204, 1, 2683, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0162 : accepted blocks[162]! = true :=
(congrArg accepted (show blocks[162]! = ⟨1204, 1, 2683, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1204, 1, 2683, .unchanged⟩).trans block_0162_decision)

#print axioms block_0162_decision
#print axioms block_0162

theorem block_0163_decision : searchedAccepted ⟨1205, 5, 460, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1205, 5, 460, .complement⟩).symm.trans (by decide +kernel)

theorem block_0163 : accepted blocks[163]! = true :=
(congrArg accepted (show blocks[163]! = ⟨1205, 5, 460, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1205, 5, 460, .complement⟩).trans block_0163_decision)

#print axioms block_0163_decision
#print axioms block_0163

theorem block_0164_decision : searchedAccepted ⟨1210, 5, 2221, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1210, 5, 2221, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0164 : accepted blocks[164]! = true :=
(congrArg accepted (show blocks[164]! = ⟨1210, 5, 2221, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1210, 5, 2221, .unchanged⟩).trans block_0164_decision)

#print axioms block_0164_decision
#print axioms block_0164

theorem block_0165_decision : searchedAccepted ⟨1215, 1, 465, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1215, 1, 465, .complement⟩).symm.trans (by decide +kernel)

theorem block_0165 : accepted blocks[165]! = true :=
(congrArg accepted (show blocks[165]! = ⟨1215, 1, 465, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1215, 1, 465, .complement⟩).trans block_0165_decision)

#print axioms block_0165_decision
#print axioms block_0165

theorem block_0166_decision : searchedAccepted ⟨1216, 5, 2684, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1216, 5, 2684, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0166 : accepted blocks[166]! = true :=
(congrArg accepted (show blocks[166]! = ⟨1216, 5, 2684, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1216, 5, 2684, .unchanged⟩).trans block_0166_decision)

#print axioms block_0166_decision
#print axioms block_0166

theorem block_0167_decision : searchedAccepted ⟨1221, 1, 466, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1221, 1, 466, .complement⟩).symm.trans (by decide +kernel)

theorem block_0167 : accepted blocks[167]! = true :=
(congrArg accepted (show blocks[167]! = ⟨1221, 1, 466, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1221, 1, 466, .complement⟩).trans block_0167_decision)

#print axioms block_0167_decision
#print axioms block_0167

theorem block_0168_decision : searchedAccepted ⟨1222, 1, 2689, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1222, 1, 2689, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0168 : accepted blocks[168]! = true :=
(congrArg accepted (show blocks[168]! = ⟨1222, 1, 2689, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1222, 1, 2689, .unchanged⟩).trans block_0168_decision)

#print axioms block_0168_decision
#print axioms block_0168

theorem block_0169_decision : searchedAccepted ⟨1223, 5, 467, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1223, 5, 467, .complement⟩).symm.trans (by decide +kernel)

theorem block_0169 : accepted blocks[169]! = true :=
(congrArg accepted (show blocks[169]! = ⟨1223, 5, 467, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1223, 5, 467, .complement⟩).trans block_0169_decision)

#print axioms block_0169_decision
#print axioms block_0169

theorem block_0170_decision : searchedAccepted ⟨1228, 5, 2690, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1228, 5, 2690, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0170 : accepted blocks[170]! = true :=
(congrArg accepted (show blocks[170]! = ⟨1228, 5, 2690, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1228, 5, 2690, .unchanged⟩).trans block_0170_decision)

#print axioms block_0170_decision
#print axioms block_0170

theorem block_0171_decision : searchedAccepted ⟨1233, 1, 472, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1233, 1, 472, .complement⟩).symm.trans (by decide +kernel)

theorem block_0171 : accepted blocks[171]! = true :=
(congrArg accepted (show blocks[171]! = ⟨1233, 1, 472, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1233, 1, 472, .complement⟩).trans block_0171_decision)

#print axioms block_0171_decision
#print axioms block_0171

theorem block_0172_decision : searchedAccepted ⟨1234, 5, 2695, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1234, 5, 2695, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0172 : accepted blocks[172]! = true :=
(congrArg accepted (show blocks[172]! = ⟨1234, 5, 2695, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1234, 5, 2695, .unchanged⟩).trans block_0172_decision)

#print axioms block_0172_decision
#print axioms block_0172

theorem block_0173_decision : searchedAccepted ⟨1239, 1, 473, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1239, 1, 473, .complement⟩).symm.trans (by decide +kernel)

theorem block_0173 : accepted blocks[173]! = true :=
(congrArg accepted (show blocks[173]! = ⟨1239, 1, 473, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1239, 1, 473, .complement⟩).trans block_0173_decision)

#print axioms block_0173_decision
#print axioms block_0173

theorem block_0174_decision : searchedAccepted ⟨1240, 3, 2700, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1240, 3, 2700, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0174 : accepted blocks[174]! = true :=
(congrArg accepted (show blocks[174]! = ⟨1240, 3, 2700, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1240, 3, 2700, .unchanged⟩).trans block_0174_decision)

#print axioms block_0174_decision
#print axioms block_0174

theorem block_0175_decision : searchedAccepted ⟨1243, 1, 2703, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1243, 1, 2703, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0175 : accepted blocks[175]! = true :=
(congrArg accepted (show blocks[175]! = ⟨1243, 1, 2703, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1243, 1, 2703, .unchanged⟩).trans block_0175_decision)

#print axioms block_0175_decision
#print axioms block_0175

theorem block_0176_decision : searchedAccepted ⟨1244, 1, 474, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1244, 1, 474, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0176 : accepted blocks[176]! = true :=
(congrArg accepted (show blocks[176]! = ⟨1244, 1, 474, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1244, 1, 474, .deleteJump⟩).trans block_0176_decision)

#print axioms block_0176_decision
#print axioms block_0176

theorem block_0177_decision : searchedAccepted ⟨1245, 1, 474, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1245, 1, 474, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0177 : accepted blocks[177]! = true :=
(congrArg accepted (show blocks[177]! = ⟨1245, 1, 474, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1245, 1, 474, .deleteJump⟩).trans block_0177_decision)

#print axioms block_0177_decision
#print axioms block_0177

theorem block_0178_decision : searchedAccepted ⟨1246, 1, 2704, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1246, 1, 2704, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0178 : accepted blocks[178]! = true :=
(congrArg accepted (show blocks[178]! = ⟨1246, 1, 2704, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1246, 1, 2704, .unchanged⟩).trans block_0178_decision)

#print axioms block_0178_decision
#print axioms block_0178

theorem block_0179_decision : searchedAccepted ⟨1247, 3, 474, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1247, 3, 474, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0179 : accepted blocks[179]! = true :=
(congrArg accepted (show blocks[179]! = ⟨1247, 3, 474, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1247, 3, 474, .deleteJump⟩).trans block_0179_decision)

#print axioms block_0179_decision
#print axioms block_0179

theorem block_0180_decision : searchedAccepted ⟨1250, 2, 476, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1250, 2, 476, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0180 : accepted blocks[180]! = true :=
(congrArg accepted (show blocks[180]! = ⟨1250, 2, 476, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1250, 2, 476, .unchanged⟩).trans block_0180_decision)

#print axioms block_0180_decision
#print axioms block_0180

theorem block_0181_decision : searchedAccepted ⟨1252, 6, 2705, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1252, 6, 2705, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0181 : accepted blocks[181]! = true :=
(congrArg accepted (show blocks[181]! = ⟨1252, 6, 2705, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1252, 6, 2705, .unchanged⟩).trans block_0181_decision)

#print axioms block_0181_decision
#print axioms block_0181

theorem block_0182_decision : searchedAccepted ⟨1258, 1, 2711, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1258, 1, 2711, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0182 : accepted blocks[182]! = true :=
(congrArg accepted (show blocks[182]! = ⟨1258, 1, 2711, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1258, 1, 2711, .unchanged⟩).trans block_0182_decision)

#print axioms block_0182_decision
#print axioms block_0182

theorem block_0183_decision : searchedAccepted ⟨1259, 3, 2712, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1259, 3, 2712, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0183 : accepted blocks[183]! = true :=
(congrArg accepted (show blocks[183]! = ⟨1259, 3, 2712, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1259, 3, 2712, .unchanged⟩).trans block_0183_decision)

#print axioms block_0183_decision
#print axioms block_0183

theorem block_0184_decision : searchedAccepted ⟨1262, 3, 2715, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1262, 3, 2715, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0184 : accepted blocks[184]! = true :=
(congrArg accepted (show blocks[184]! = ⟨1262, 3, 2715, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1262, 3, 2715, .deleteJump⟩).trans block_0184_decision)

#print axioms block_0184_decision
#print axioms block_0184

theorem block_0185_decision : searchedAccepted ⟨1265, 2, 2717, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1265, 2, 2717, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0185 : accepted blocks[185]! = true :=
(congrArg accepted (show blocks[185]! = ⟨1265, 2, 2717, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1265, 2, 2717, .unchanged⟩).trans block_0185_decision)

#print axioms block_0185_decision
#print axioms block_0185

theorem block_0186_decision : searchedAccepted ⟨1267, 6, 1114, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1267, 6, 1114, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0186 : accepted blocks[186]! = true :=
(congrArg accepted (show blocks[186]! = ⟨1267, 6, 1114, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1267, 6, 1114, .unchanged⟩).trans block_0186_decision)

#print axioms block_0186_decision
#print axioms block_0186

theorem block_0187_decision : searchedAccepted ⟨1273, 3, 1120, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1273, 3, 1120, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0187 : accepted blocks[187]! = true :=
(congrArg accepted (show blocks[187]! = ⟨1273, 3, 1120, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1273, 3, 1120, .deleteJump⟩).trans block_0187_decision)

#print axioms block_0187_decision
#print axioms block_0187

theorem block_0188_decision : searchedAccepted ⟨1276, 1, 2719, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1276, 1, 2719, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0188 : accepted blocks[188]! = true :=
(congrArg accepted (show blocks[188]! = ⟨1276, 1, 2719, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨1276, 1, 2719, .insertJump⟩).trans block_0188_decision)

#print axioms block_0188_decision
#print axioms block_0188

theorem block_0189_decision : searchedAccepted ⟨1277, 3, 1122, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1277, 3, 1122, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0189 : accepted blocks[189]! = true :=
(congrArg accepted (show blocks[189]! = ⟨1277, 3, 1122, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1277, 3, 1122, .deleteJump⟩).trans block_0189_decision)

#print axioms block_0189_decision
#print axioms block_0189

theorem block_0190_decision : searchedAccepted ⟨1280, 2, 1124, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1280, 2, 1124, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0190 : accepted blocks[190]! = true :=
(congrArg accepted (show blocks[190]! = ⟨1280, 2, 1124, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1280, 2, 1124, .unchanged⟩).trans block_0190_decision)

#print axioms block_0190_decision
#print axioms block_0190

theorem block_0191_decision : searchedAccepted ⟨1282, 6, 2721, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1282, 6, 2721, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0191 : accepted blocks[191]! = true :=
(congrArg accepted (show blocks[191]! = ⟨1282, 6, 2721, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1282, 6, 2721, .unchanged⟩).trans block_0191_decision)

#print axioms block_0191_decision
#print axioms block_0191

theorem group_05 : checkedRange 160 32 :=
  (range_cons (start := 160) (count := 31) block_0160 (range_cons (start := 161) (count := 30) block_0161 (range_cons (start := 162) (count := 29) block_0162 (range_cons (start := 163) (count := 28) block_0163 (range_cons (start := 164) (count := 27) block_0164 (range_cons (start := 165) (count := 26) block_0165 (range_cons (start := 166) (count := 25) block_0166 (range_cons (start := 167) (count := 24) block_0167 (range_cons (start := 168) (count := 23) block_0168 (range_cons (start := 169) (count := 22) block_0169 (range_cons (start := 170) (count := 21) block_0170 (range_cons (start := 171) (count := 20) block_0171 (range_cons (start := 172) (count := 19) block_0172 (range_cons (start := 173) (count := 18) block_0173 (range_cons (start := 174) (count := 17) block_0174 (range_cons (start := 175) (count := 16) block_0175 (range_cons (start := 176) (count := 15) block_0176 (range_cons (start := 177) (count := 14) block_0177 (range_cons (start := 178) (count := 13) block_0178 (range_cons (start := 179) (count := 12) block_0179 (range_cons (start := 180) (count := 11) block_0180 (range_cons (start := 181) (count := 10) block_0181 (range_cons (start := 182) (count := 9) block_0182 (range_cons (start := 183) (count := 8) block_0183 (range_cons (start := 184) (count := 7) block_0184 (range_cons (start := 185) (count := 6) block_0185 (range_cons (start := 186) (count := 5) block_0186 (range_cons (start := 187) (count := 4) block_0187 (range_cons (start := 188) (count := 3) block_0188 (range_cons (start := 189) (count := 2) block_0189 (range_cons (start := 190) (count := 1) block_0190 (range_cons (start := 191) (count := 0) block_0191 (range_nil 192)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
