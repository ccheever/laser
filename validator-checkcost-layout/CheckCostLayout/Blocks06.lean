import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0192_decision : searchedAccepted ⟨1288, 4, 2727, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1288, 4, 2727, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0192 : accepted blocks[192]! = true :=
(congrArg accepted (show blocks[192]! = ⟨1288, 4, 2727, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1288, 4, 2727, .deleteJump⟩).trans block_0192_decision)

#print axioms block_0192_decision
#print axioms block_0192

theorem block_0193_decision : searchedAccepted ⟨1292, 3, 2730, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1292, 3, 2730, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0193 : accepted blocks[193]! = true :=
(congrArg accepted (show blocks[193]! = ⟨1292, 3, 2730, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1292, 3, 2730, .unchanged⟩).trans block_0193_decision)

#print axioms block_0193_decision
#print axioms block_0193

theorem block_0194_decision : searchedAccepted ⟨1295, 1, 2733, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1295, 1, 2733, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0194 : accepted blocks[194]! = true :=
(congrArg accepted (show blocks[194]! = ⟨1295, 1, 2733, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1295, 1, 2733, .unchanged⟩).trans block_0194_decision)

#print axioms block_0194_decision
#print axioms block_0194

theorem block_0195_decision : searchedAccepted ⟨1296, 7, 2734, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1296, 7, 2734, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0195 : accepted blocks[195]! = true :=
(congrArg accepted (show blocks[195]! = ⟨1296, 7, 2734, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1296, 7, 2734, .unchanged⟩).trans block_0195_decision)

#print axioms block_0195_decision
#print axioms block_0195

theorem block_0196_decision : searchedAccepted ⟨1303, 6, 2741, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1303, 6, 2741, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0196 : accepted blocks[196]! = true :=
(congrArg accepted (show blocks[196]! = ⟨1303, 6, 2741, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1303, 6, 2741, .deleteJump⟩).trans block_0196_decision)

#print axioms block_0196_decision
#print axioms block_0196

theorem block_0197_decision : searchedAccepted ⟨1309, 1, 2746, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1309, 1, 2746, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0197 : accepted blocks[197]! = true :=
(congrArg accepted (show blocks[197]! = ⟨1309, 1, 2746, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1309, 1, 2746, .unchanged⟩).trans block_0197_decision)

#print axioms block_0197_decision
#print axioms block_0197

theorem block_0198_decision : searchedAccepted ⟨1310, 3, 2747, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1310, 3, 2747, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0198 : accepted blocks[198]! = true :=
(congrArg accepted (show blocks[198]! = ⟨1310, 3, 2747, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1310, 3, 2747, .deleteJump⟩).trans block_0198_decision)

#print axioms block_0198_decision
#print axioms block_0198

theorem block_0199_decision : searchedAccepted ⟨1313, 2, 2749, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1313, 2, 2749, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0199 : accepted blocks[199]! = true :=
(congrArg accepted (show blocks[199]! = ⟨1313, 2, 2749, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1313, 2, 2749, .unchanged⟩).trans block_0199_decision)

#print axioms block_0199_decision
#print axioms block_0199

theorem block_0200_decision : searchedAccepted ⟨1315, 6, 2751, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1315, 6, 2751, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0200 : accepted blocks[200]! = true :=
(congrArg accepted (show blocks[200]! = ⟨1315, 6, 2751, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1315, 6, 2751, .unchanged⟩).trans block_0200_decision)

#print axioms block_0200_decision
#print axioms block_0200

theorem block_0201_decision : searchedAccepted ⟨1321, 4, 2757, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1321, 4, 2757, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0201 : accepted blocks[201]! = true :=
(congrArg accepted (show blocks[201]! = ⟨1321, 4, 2757, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1321, 4, 2757, .deleteJump⟩).trans block_0201_decision)

#print axioms block_0201_decision
#print axioms block_0201

theorem block_0202_decision : searchedAccepted ⟨1325, 3, 2760, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1325, 3, 2760, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0202 : accepted blocks[202]! = true :=
(congrArg accepted (show blocks[202]! = ⟨1325, 3, 2760, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1325, 3, 2760, .deleteJump⟩).trans block_0202_decision)

#print axioms block_0202_decision
#print axioms block_0202

theorem block_0203_decision : searchedAccepted ⟨1328, 2, 2762, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1328, 2, 2762, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0203 : accepted blocks[203]! = true :=
(congrArg accepted (show blocks[203]! = ⟨1328, 2, 2762, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1328, 2, 2762, .unchanged⟩).trans block_0203_decision)

#print axioms block_0203_decision
#print axioms block_0203

theorem block_0204_decision : searchedAccepted ⟨1330, 4, 2764, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1330, 4, 2764, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0204 : accepted blocks[204]! = true :=
(congrArg accepted (show blocks[204]! = ⟨1330, 4, 2764, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1330, 4, 2764, .unchanged⟩).trans block_0204_decision)

#print axioms block_0204_decision
#print axioms block_0204

theorem block_0205_decision : searchedAccepted ⟨1334, 4, 2768, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1334, 4, 2768, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0205 : accepted blocks[205]! = true :=
(congrArg accepted (show blocks[205]! = ⟨1334, 4, 2768, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1334, 4, 2768, .unchanged⟩).trans block_0205_decision)

#print axioms block_0205_decision
#print axioms block_0205

theorem block_0206_decision : searchedAccepted ⟨1338, 10, 2772, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1338, 10, 2772, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0206 : accepted blocks[206]! = true :=
(congrArg accepted (show blocks[206]! = ⟨1338, 10, 2772, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1338, 10, 2772, .unchanged⟩).trans block_0206_decision)

#print axioms block_0206_decision
#print axioms block_0206

theorem block_0207_decision : searchedAccepted ⟨1348, 4, 2782, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1348, 4, 2782, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0207 : accepted blocks[207]! = true :=
(congrArg accepted (show blocks[207]! = ⟨1348, 4, 2782, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1348, 4, 2782, .deleteJump⟩).trans block_0207_decision)

#print axioms block_0207_decision
#print axioms block_0207

theorem block_0208_decision : searchedAccepted ⟨1352, 2, 2785, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1352, 2, 2785, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0208 : accepted blocks[208]! = true :=
(congrArg accepted (show blocks[208]! = ⟨1352, 2, 2785, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1352, 2, 2785, .unchanged⟩).trans block_0208_decision)

#print axioms block_0208_decision
#print axioms block_0208

theorem block_0209_decision : searchedAccepted ⟨1354, 1, 2787, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1354, 1, 2787, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0209 : accepted blocks[209]! = true :=
(congrArg accepted (show blocks[209]! = ⟨1354, 1, 2787, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1354, 1, 2787, .unchanged⟩).trans block_0209_decision)

#print axioms block_0209_decision
#print axioms block_0209

theorem block_0210_decision : searchedAccepted ⟨1355, 4, 2788, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1355, 4, 2788, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0210 : accepted blocks[210]! = true :=
(congrArg accepted (show blocks[210]! = ⟨1355, 4, 2788, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1355, 4, 2788, .unchanged⟩).trans block_0210_decision)

#print axioms block_0210_decision
#print axioms block_0210

theorem block_0211_decision : searchedAccepted ⟨1359, 4, 2792, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1359, 4, 2792, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0211 : accepted blocks[211]! = true :=
(congrArg accepted (show blocks[211]! = ⟨1359, 4, 2792, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1359, 4, 2792, .deleteJump⟩).trans block_0211_decision)

#print axioms block_0211_decision
#print axioms block_0211

theorem block_0212_decision : searchedAccepted ⟨1363, 1, 2795, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1363, 1, 2795, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0212 : accepted blocks[212]! = true :=
(congrArg accepted (show blocks[212]! = ⟨1363, 1, 2795, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1363, 1, 2795, .unchanged⟩).trans block_0212_decision)

#print axioms block_0212_decision
#print axioms block_0212

theorem block_0213_decision : searchedAccepted ⟨1364, 1, 2796, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1364, 1, 2796, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0213 : accepted blocks[213]! = true :=
(congrArg accepted (show blocks[213]! = ⟨1364, 1, 2796, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1364, 1, 2796, .unchanged⟩).trans block_0213_decision)

#print axioms block_0213_decision
#print axioms block_0213

theorem block_0214_decision : searchedAccepted ⟨1365, 6, 2797, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1365, 6, 2797, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0214 : accepted blocks[214]! = true :=
(congrArg accepted (show blocks[214]! = ⟨1365, 6, 2797, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1365, 6, 2797, .unchanged⟩).trans block_0214_decision)

#print axioms block_0214_decision
#print axioms block_0214

theorem block_0215_decision : searchedAccepted ⟨1371, 3, 2803, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1371, 3, 2803, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0215 : accepted blocks[215]! = true :=
(congrArg accepted (show blocks[215]! = ⟨1371, 3, 2803, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1371, 3, 2803, .deleteJump⟩).trans block_0215_decision)

#print axioms block_0215_decision
#print axioms block_0215

theorem block_0216_decision : searchedAccepted ⟨1374, 1, 2805, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1374, 1, 2805, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0216 : accepted blocks[216]! = true :=
(congrArg accepted (show blocks[216]! = ⟨1374, 1, 2805, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1374, 1, 2805, .unchanged⟩).trans block_0216_decision)

#print axioms block_0216_decision
#print axioms block_0216

theorem block_0217_decision : searchedAccepted ⟨1375, 2, 2806, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1375, 2, 2806, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0217 : accepted blocks[217]! = true :=
(congrArg accepted (show blocks[217]! = ⟨1375, 2, 2806, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1375, 2, 2806, .deleteJump⟩).trans block_0217_decision)

#print axioms block_0217_decision
#print axioms block_0217

theorem block_0218_decision : searchedAccepted ⟨1377, 1, 2807, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1377, 1, 2807, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0218 : accepted blocks[218]! = true :=
(congrArg accepted (show blocks[218]! = ⟨1377, 1, 2807, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1377, 1, 2807, .unchanged⟩).trans block_0218_decision)

#print axioms block_0218_decision
#print axioms block_0218

theorem block_0219_decision : searchedAccepted ⟨1378, 3, 2808, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1378, 3, 2808, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0219 : accepted blocks[219]! = true :=
(congrArg accepted (show blocks[219]! = ⟨1378, 3, 2808, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1378, 3, 2808, .unchanged⟩).trans block_0219_decision)

#print axioms block_0219_decision
#print axioms block_0219

theorem block_0220_decision : searchedAccepted ⟨1381, 9, 2811, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1381, 9, 2811, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0220 : accepted blocks[220]! = true :=
(congrArg accepted (show blocks[220]! = ⟨1381, 9, 2811, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1381, 9, 2811, .unchanged⟩).trans block_0220_decision)

#print axioms block_0220_decision
#print axioms block_0220

theorem block_0221_decision : searchedAccepted ⟨1390, 9, 2820, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1390, 9, 2820, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0221 : accepted blocks[221]! = true :=
(congrArg accepted (show blocks[221]! = ⟨1390, 9, 2820, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1390, 9, 2820, .deleteJump⟩).trans block_0221_decision)

#print axioms block_0221_decision
#print axioms block_0221

theorem block_0222_decision : searchedAccepted ⟨1399, 1, 2828, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1399, 1, 2828, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0222 : accepted blocks[222]! = true :=
(congrArg accepted (show blocks[222]! = ⟨1399, 1, 2828, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1399, 1, 2828, .unchanged⟩).trans block_0222_decision)

#print axioms block_0222_decision
#print axioms block_0222

theorem block_0223_decision : searchedAccepted ⟨1400, 9, 2829, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1400, 9, 2829, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0223 : accepted blocks[223]! = true :=
(congrArg accepted (show blocks[223]! = ⟨1400, 9, 2829, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1400, 9, 2829, .deleteJump⟩).trans block_0223_decision)

#print axioms block_0223_decision
#print axioms block_0223

theorem group_06 : checkedRange 192 32 :=
  (range_cons (start := 192) (count := 31) block_0192 (range_cons (start := 193) (count := 30) block_0193 (range_cons (start := 194) (count := 29) block_0194 (range_cons (start := 195) (count := 28) block_0195 (range_cons (start := 196) (count := 27) block_0196 (range_cons (start := 197) (count := 26) block_0197 (range_cons (start := 198) (count := 25) block_0198 (range_cons (start := 199) (count := 24) block_0199 (range_cons (start := 200) (count := 23) block_0200 (range_cons (start := 201) (count := 22) block_0201 (range_cons (start := 202) (count := 21) block_0202 (range_cons (start := 203) (count := 20) block_0203 (range_cons (start := 204) (count := 19) block_0204 (range_cons (start := 205) (count := 18) block_0205 (range_cons (start := 206) (count := 17) block_0206 (range_cons (start := 207) (count := 16) block_0207 (range_cons (start := 208) (count := 15) block_0208 (range_cons (start := 209) (count := 14) block_0209 (range_cons (start := 210) (count := 13) block_0210 (range_cons (start := 211) (count := 12) block_0211 (range_cons (start := 212) (count := 11) block_0212 (range_cons (start := 213) (count := 10) block_0213 (range_cons (start := 214) (count := 9) block_0214 (range_cons (start := 215) (count := 8) block_0215 (range_cons (start := 216) (count := 7) block_0216 (range_cons (start := 217) (count := 6) block_0217 (range_cons (start := 218) (count := 5) block_0218 (range_cons (start := 219) (count := 4) block_0219 (range_cons (start := 220) (count := 3) block_0220 (range_cons (start := 221) (count := 2) block_0221 (range_cons (start := 222) (count := 1) block_0222 (range_cons (start := 223) (count := 0) block_0223 (range_nil 224)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
