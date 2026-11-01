import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 192–223.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0192 : accepted blocks[192]! = true :=
  (congrArg accepted (show blocks[192]! = ⟨1288, 4, 2727, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1288, 4, 2727, .deleteJump⟩).trans (by decide +kernel))
theorem block_0193 : accepted blocks[193]! = true :=
  (congrArg accepted (show blocks[193]! = ⟨1292, 3, 2730, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1292, 3, 2730, .unchanged⟩).trans (by decide +kernel))
theorem block_0194 : accepted blocks[194]! = true :=
  (congrArg accepted (show blocks[194]! = ⟨1295, 1, 2733, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1295, 1, 2733, .unchanged⟩).trans (by decide +kernel))
theorem block_0195 : accepted blocks[195]! = true :=
  (congrArg accepted (show blocks[195]! = ⟨1296, 7, 2734, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1296, 7, 2734, .unchanged⟩).trans (by decide +kernel))
theorem block_0196 : accepted blocks[196]! = true :=
  (congrArg accepted (show blocks[196]! = ⟨1303, 6, 2741, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1303, 6, 2741, .deleteJump⟩).trans (by decide +kernel))
theorem block_0197 : accepted blocks[197]! = true :=
  (congrArg accepted (show blocks[197]! = ⟨1309, 1, 2746, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1309, 1, 2746, .unchanged⟩).trans (by decide +kernel))
theorem block_0198 : accepted blocks[198]! = true :=
  (congrArg accepted (show blocks[198]! = ⟨1310, 3, 2747, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1310, 3, 2747, .deleteJump⟩).trans (by decide +kernel))
theorem block_0199 : accepted blocks[199]! = true :=
  (congrArg accepted (show blocks[199]! = ⟨1313, 2, 2749, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1313, 2, 2749, .unchanged⟩).trans (by decide +kernel))
theorem block_0200 : accepted blocks[200]! = true :=
  (congrArg accepted (show blocks[200]! = ⟨1315, 6, 2751, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1315, 6, 2751, .unchanged⟩).trans (by decide +kernel))
theorem block_0201 : accepted blocks[201]! = true :=
  (congrArg accepted (show blocks[201]! = ⟨1321, 4, 2757, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1321, 4, 2757, .deleteJump⟩).trans (by decide +kernel))
theorem block_0202 : accepted blocks[202]! = true :=
  (congrArg accepted (show blocks[202]! = ⟨1325, 3, 2760, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1325, 3, 2760, .deleteJump⟩).trans (by decide +kernel))
theorem block_0203 : accepted blocks[203]! = true :=
  (congrArg accepted (show blocks[203]! = ⟨1328, 2, 2762, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1328, 2, 2762, .unchanged⟩).trans (by decide +kernel))
theorem block_0204 : accepted blocks[204]! = true :=
  (congrArg accepted (show blocks[204]! = ⟨1330, 4, 2764, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1330, 4, 2764, .unchanged⟩).trans (by decide +kernel))
theorem block_0205 : accepted blocks[205]! = true :=
  (congrArg accepted (show blocks[205]! = ⟨1334, 4, 2768, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1334, 4, 2768, .unchanged⟩).trans (by decide +kernel))
theorem block_0206 : accepted blocks[206]! = true :=
  (congrArg accepted (show blocks[206]! = ⟨1338, 10, 2772, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1338, 10, 2772, .unchanged⟩).trans (by decide +kernel))
theorem block_0207 : accepted blocks[207]! = true :=
  (congrArg accepted (show blocks[207]! = ⟨1348, 4, 2782, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1348, 4, 2782, .deleteJump⟩).trans (by decide +kernel))
theorem block_0208 : accepted blocks[208]! = true :=
  (congrArg accepted (show blocks[208]! = ⟨1352, 2, 2785, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1352, 2, 2785, .unchanged⟩).trans (by decide +kernel))
theorem block_0209 : accepted blocks[209]! = true :=
  (congrArg accepted (show blocks[209]! = ⟨1354, 1, 2787, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1354, 1, 2787, .unchanged⟩).trans (by decide +kernel))
theorem block_0210 : accepted blocks[210]! = true :=
  (congrArg accepted (show blocks[210]! = ⟨1355, 4, 2788, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1355, 4, 2788, .unchanged⟩).trans (by decide +kernel))
theorem block_0211 : accepted blocks[211]! = true :=
  (congrArg accepted (show blocks[211]! = ⟨1359, 4, 2792, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1359, 4, 2792, .deleteJump⟩).trans (by decide +kernel))
theorem block_0212 : accepted blocks[212]! = true :=
  (congrArg accepted (show blocks[212]! = ⟨1363, 1, 2795, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1363, 1, 2795, .unchanged⟩).trans (by decide +kernel))
theorem block_0213 : accepted blocks[213]! = true :=
  (congrArg accepted (show blocks[213]! = ⟨1364, 1, 2796, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1364, 1, 2796, .unchanged⟩).trans (by decide +kernel))
theorem block_0214 : accepted blocks[214]! = true :=
  (congrArg accepted (show blocks[214]! = ⟨1365, 6, 2797, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1365, 6, 2797, .unchanged⟩).trans (by decide +kernel))
theorem block_0215 : accepted blocks[215]! = true :=
  (congrArg accepted (show blocks[215]! = ⟨1371, 3, 2803, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1371, 3, 2803, .deleteJump⟩).trans (by decide +kernel))
theorem block_0216 : accepted blocks[216]! = true :=
  (congrArg accepted (show blocks[216]! = ⟨1374, 1, 2805, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1374, 1, 2805, .unchanged⟩).trans (by decide +kernel))
theorem block_0217 : accepted blocks[217]! = true :=
  (congrArg accepted (show blocks[217]! = ⟨1375, 2, 2806, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1375, 2, 2806, .deleteJump⟩).trans (by decide +kernel))
theorem block_0218 : accepted blocks[218]! = true :=
  (congrArg accepted (show blocks[218]! = ⟨1377, 1, 2807, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1377, 1, 2807, .unchanged⟩).trans (by decide +kernel))
theorem block_0219 : accepted blocks[219]! = true :=
  (congrArg accepted (show blocks[219]! = ⟨1378, 3, 2808, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1378, 3, 2808, .unchanged⟩).trans (by decide +kernel))
theorem block_0220 : accepted blocks[220]! = true :=
  (congrArg accepted (show blocks[220]! = ⟨1381, 9, 2811, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1381, 9, 2811, .unchanged⟩).trans (by decide +kernel))
theorem block_0221 : accepted blocks[221]! = true :=
  (congrArg accepted (show blocks[221]! = ⟨1390, 9, 2820, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1390, 9, 2820, .deleteJump⟩).trans (by decide +kernel))
theorem block_0222 : accepted blocks[222]! = true :=
  (congrArg accepted (show blocks[222]! = ⟨1399, 1, 2828, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1399, 1, 2828, .unchanged⟩).trans (by decide +kernel))
theorem block_0223 : accepted blocks[223]! = true :=
  (congrArg accepted (show blocks[223]! = ⟨1400, 9, 2829, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1400, 9, 2829, .deleteJump⟩).trans (by decide +kernel))

theorem group_06 : checkedRange 192 32 :=
  (range_cons (start := 192) (count := 31) block_0192 (range_cons (start := 193) (count := 30) block_0193 (range_cons (start := 194) (count := 29) block_0194 (range_cons (start := 195) (count := 28) block_0195 (range_cons (start := 196) (count := 27) block_0196 (range_cons (start := 197) (count := 26) block_0197 (range_cons (start := 198) (count := 25) block_0198 (range_cons (start := 199) (count := 24) block_0199 (range_cons (start := 200) (count := 23) block_0200 (range_cons (start := 201) (count := 22) block_0201 (range_cons (start := 202) (count := 21) block_0202 (range_cons (start := 203) (count := 20) block_0203 (range_cons (start := 204) (count := 19) block_0204 (range_cons (start := 205) (count := 18) block_0205 (range_cons (start := 206) (count := 17) block_0206 (range_cons (start := 207) (count := 16) block_0207 (range_cons (start := 208) (count := 15) block_0208 (range_cons (start := 209) (count := 14) block_0209 (range_cons (start := 210) (count := 13) block_0210 (range_cons (start := 211) (count := 12) block_0211 (range_cons (start := 212) (count := 11) block_0212 (range_cons (start := 213) (count := 10) block_0213 (range_cons (start := 214) (count := 9) block_0214 (range_cons (start := 215) (count := 8) block_0215 (range_cons (start := 216) (count := 7) block_0216 (range_cons (start := 217) (count := 6) block_0217 (range_cons (start := 218) (count := 5) block_0218 (range_cons (start := 219) (count := 4) block_0219 (range_cons (start := 220) (count := 3) block_0220 (range_cons (start := 221) (count := 2) block_0221 (range_cons (start := 222) (count := 1) block_0222 (range_cons (start := 223) (count := 0) block_0223 (range_nil 224)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
