import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0224_decision : searchedAccepted ⟨1409, 1, 2837, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1409, 1, 2837, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0224 : accepted blocks[224]! = true :=
(congrArg accepted (show blocks[224]! = ⟨1409, 1, 2837, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1409, 1, 2837, .unchanged⟩).trans block_0224_decision)

#print axioms block_0224_decision
#print axioms block_0224

theorem block_0225_decision : searchedAccepted ⟨1410, 9, 2838, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1410, 9, 2838, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0225 : accepted blocks[225]! = true :=
(congrArg accepted (show blocks[225]! = ⟨1410, 9, 2838, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1410, 9, 2838, .deleteJump⟩).trans block_0225_decision)

#print axioms block_0225_decision
#print axioms block_0225

theorem block_0226_decision : searchedAccepted ⟨1419, 1, 2846, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1419, 1, 2846, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0226 : accepted blocks[226]! = true :=
(congrArg accepted (show blocks[226]! = ⟨1419, 1, 2846, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1419, 1, 2846, .unchanged⟩).trans block_0226_decision)

#print axioms block_0226_decision
#print axioms block_0226

theorem block_0227_decision : searchedAccepted ⟨1420, 9, 2847, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1420, 9, 2847, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0227 : accepted blocks[227]! = true :=
(congrArg accepted (show blocks[227]! = ⟨1420, 9, 2847, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1420, 9, 2847, .deleteJump⟩).trans block_0227_decision)

#print axioms block_0227_decision
#print axioms block_0227

theorem block_0228_decision : searchedAccepted ⟨1429, 1, 2855, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1429, 1, 2855, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0228 : accepted blocks[228]! = true :=
(congrArg accepted (show blocks[228]! = ⟨1429, 1, 2855, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1429, 1, 2855, .unchanged⟩).trans block_0228_decision)

#print axioms block_0228_decision
#print axioms block_0228

theorem block_0229_decision : searchedAccepted ⟨1430, 9, 2856, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1430, 9, 2856, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0229 : accepted blocks[229]! = true :=
(congrArg accepted (show blocks[229]! = ⟨1430, 9, 2856, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1430, 9, 2856, .deleteJump⟩).trans block_0229_decision)

#print axioms block_0229_decision
#print axioms block_0229

theorem block_0230_decision : searchedAccepted ⟨1439, 1, 2864, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1439, 1, 2864, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0230 : accepted blocks[230]! = true :=
(congrArg accepted (show blocks[230]! = ⟨1439, 1, 2864, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1439, 1, 2864, .unchanged⟩).trans block_0230_decision)

#print axioms block_0230_decision
#print axioms block_0230

theorem block_0231_decision : searchedAccepted ⟨1440, 9, 2865, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1440, 9, 2865, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0231 : accepted blocks[231]! = true :=
(congrArg accepted (show blocks[231]! = ⟨1440, 9, 2865, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1440, 9, 2865, .deleteJump⟩).trans block_0231_decision)

#print axioms block_0231_decision
#print axioms block_0231

theorem block_0232_decision : searchedAccepted ⟨1449, 1, 2873, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1449, 1, 2873, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0232 : accepted blocks[232]! = true :=
(congrArg accepted (show blocks[232]! = ⟨1449, 1, 2873, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1449, 1, 2873, .unchanged⟩).trans block_0232_decision)

#print axioms block_0232_decision
#print axioms block_0232

theorem block_0233_decision : searchedAccepted ⟨1450, 9, 2874, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1450, 9, 2874, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0233 : accepted blocks[233]! = true :=
(congrArg accepted (show blocks[233]! = ⟨1450, 9, 2874, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1450, 9, 2874, .deleteJump⟩).trans block_0233_decision)

#print axioms block_0233_decision
#print axioms block_0233

theorem block_0234_decision : searchedAccepted ⟨1459, 1, 2882, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1459, 1, 2882, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0234 : accepted blocks[234]! = true :=
(congrArg accepted (show blocks[234]! = ⟨1459, 1, 2882, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1459, 1, 2882, .unchanged⟩).trans block_0234_decision)

#print axioms block_0234_decision
#print axioms block_0234

theorem block_0235_decision : searchedAccepted ⟨1460, 9, 2883, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1460, 9, 2883, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0235 : accepted blocks[235]! = true :=
(congrArg accepted (show blocks[235]! = ⟨1460, 9, 2883, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1460, 9, 2883, .deleteJump⟩).trans block_0235_decision)

#print axioms block_0235_decision
#print axioms block_0235

theorem block_0236_decision : searchedAccepted ⟨1469, 1, 2891, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1469, 1, 2891, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0236 : accepted blocks[236]! = true :=
(congrArg accepted (show blocks[236]! = ⟨1469, 1, 2891, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1469, 1, 2891, .unchanged⟩).trans block_0236_decision)

#print axioms block_0236_decision
#print axioms block_0236

theorem block_0237_decision : searchedAccepted ⟨1470, 9, 2892, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1470, 9, 2892, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0237 : accepted blocks[237]! = true :=
(congrArg accepted (show blocks[237]! = ⟨1470, 9, 2892, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1470, 9, 2892, .deleteJump⟩).trans block_0237_decision)

#print axioms block_0237_decision
#print axioms block_0237

theorem block_0238_decision : searchedAccepted ⟨1479, 1, 2900, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1479, 1, 2900, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0238 : accepted blocks[238]! = true :=
(congrArg accepted (show blocks[238]! = ⟨1479, 1, 2900, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1479, 1, 2900, .unchanged⟩).trans block_0238_decision)

#print axioms block_0238_decision
#print axioms block_0238

theorem block_0239_decision : searchedAccepted ⟨1480, 1, 2901, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1480, 1, 2901, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0239 : accepted blocks[239]! = true :=
(congrArg accepted (show blocks[239]! = ⟨1480, 1, 2901, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1480, 1, 2901, .unchanged⟩).trans block_0239_decision)

#print axioms block_0239_decision
#print axioms block_0239

theorem block_0240_decision : searchedAccepted ⟨1481, 5, 2902, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1481, 5, 2902, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0240 : accepted blocks[240]! = true :=
(congrArg accepted (show blocks[240]! = ⟨1481, 5, 2902, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1481, 5, 2902, .unchanged⟩).trans block_0240_decision)

#print axioms block_0240_decision
#print axioms block_0240

theorem block_0241_decision : searchedAccepted ⟨1486, 9, 2907, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1486, 9, 2907, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0241 : accepted blocks[241]! = true :=
(congrArg accepted (show blocks[241]! = ⟨1486, 9, 2907, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1486, 9, 2907, .deleteJump⟩).trans block_0241_decision)

#print axioms block_0241_decision
#print axioms block_0241

theorem block_0242_decision : searchedAccepted ⟨1495, 1, 2915, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1495, 1, 2915, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0242 : accepted blocks[242]! = true :=
(congrArg accepted (show blocks[242]! = ⟨1495, 1, 2915, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1495, 1, 2915, .unchanged⟩).trans block_0242_decision)

#print axioms block_0242_decision
#print axioms block_0242

theorem block_0243_decision : searchedAccepted ⟨1496, 9, 2916, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1496, 9, 2916, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0243 : accepted blocks[243]! = true :=
(congrArg accepted (show blocks[243]! = ⟨1496, 9, 2916, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1496, 9, 2916, .deleteJump⟩).trans block_0243_decision)

#print axioms block_0243_decision
#print axioms block_0243

theorem block_0244_decision : searchedAccepted ⟨1505, 1, 2924, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1505, 1, 2924, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0244 : accepted blocks[244]! = true :=
(congrArg accepted (show blocks[244]! = ⟨1505, 1, 2924, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1505, 1, 2924, .unchanged⟩).trans block_0244_decision)

#print axioms block_0244_decision
#print axioms block_0244

theorem block_0245_decision : searchedAccepted ⟨1506, 9, 2925, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1506, 9, 2925, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0245 : accepted blocks[245]! = true :=
(congrArg accepted (show blocks[245]! = ⟨1506, 9, 2925, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1506, 9, 2925, .deleteJump⟩).trans block_0245_decision)

#print axioms block_0245_decision
#print axioms block_0245

theorem block_0246_decision : searchedAccepted ⟨1515, 1, 2933, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1515, 1, 2933, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0246 : accepted blocks[246]! = true :=
(congrArg accepted (show blocks[246]! = ⟨1515, 1, 2933, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1515, 1, 2933, .unchanged⟩).trans block_0246_decision)

#print axioms block_0246_decision
#print axioms block_0246

theorem block_0247_decision : searchedAccepted ⟨1516, 9, 2934, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1516, 9, 2934, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0247 : accepted blocks[247]! = true :=
(congrArg accepted (show blocks[247]! = ⟨1516, 9, 2934, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1516, 9, 2934, .deleteJump⟩).trans block_0247_decision)

#print axioms block_0247_decision
#print axioms block_0247

theorem block_0248_decision : searchedAccepted ⟨1525, 1, 2942, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1525, 1, 2942, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0248 : accepted blocks[248]! = true :=
(congrArg accepted (show blocks[248]! = ⟨1525, 1, 2942, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1525, 1, 2942, .unchanged⟩).trans block_0248_decision)

#print axioms block_0248_decision
#print axioms block_0248

theorem block_0249_decision : searchedAccepted ⟨1526, 1, 2943, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1526, 1, 2943, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0249 : accepted blocks[249]! = true :=
(congrArg accepted (show blocks[249]! = ⟨1526, 1, 2943, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1526, 1, 2943, .unchanged⟩).trans block_0249_decision)

#print axioms block_0249_decision
#print axioms block_0249

theorem block_0250_decision : searchedAccepted ⟨1527, 5, 2944, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1527, 5, 2944, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0250 : accepted blocks[250]! = true :=
(congrArg accepted (show blocks[250]! = ⟨1527, 5, 2944, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1527, 5, 2944, .unchanged⟩).trans block_0250_decision)

#print axioms block_0250_decision
#print axioms block_0250

theorem block_0251_decision : searchedAccepted ⟨1532, 9, 2949, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1532, 9, 2949, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0251 : accepted blocks[251]! = true :=
(congrArg accepted (show blocks[251]! = ⟨1532, 9, 2949, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1532, 9, 2949, .deleteJump⟩).trans block_0251_decision)

#print axioms block_0251_decision
#print axioms block_0251

theorem block_0252_decision : searchedAccepted ⟨1541, 1, 2957, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1541, 1, 2957, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0252 : accepted blocks[252]! = true :=
(congrArg accepted (show blocks[252]! = ⟨1541, 1, 2957, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1541, 1, 2957, .unchanged⟩).trans block_0252_decision)

#print axioms block_0252_decision
#print axioms block_0252

theorem block_0253_decision : searchedAccepted ⟨1542, 9, 2958, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1542, 9, 2958, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0253 : accepted blocks[253]! = true :=
(congrArg accepted (show blocks[253]! = ⟨1542, 9, 2958, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1542, 9, 2958, .deleteJump⟩).trans block_0253_decision)

#print axioms block_0253_decision
#print axioms block_0253

theorem block_0254_decision : searchedAccepted ⟨1551, 1, 2966, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1551, 1, 2966, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0254 : accepted blocks[254]! = true :=
(congrArg accepted (show blocks[254]! = ⟨1551, 1, 2966, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1551, 1, 2966, .unchanged⟩).trans block_0254_decision)

#print axioms block_0254_decision
#print axioms block_0254

theorem block_0255_decision : searchedAccepted ⟨1552, 9, 2967, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1552, 9, 2967, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0255 : accepted blocks[255]! = true :=
(congrArg accepted (show blocks[255]! = ⟨1552, 9, 2967, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1552, 9, 2967, .deleteJump⟩).trans block_0255_decision)

#print axioms block_0255_decision
#print axioms block_0255

theorem group_07 : checkedRange 224 32 :=
  (range_cons (start := 224) (count := 31) block_0224 (range_cons (start := 225) (count := 30) block_0225 (range_cons (start := 226) (count := 29) block_0226 (range_cons (start := 227) (count := 28) block_0227 (range_cons (start := 228) (count := 27) block_0228 (range_cons (start := 229) (count := 26) block_0229 (range_cons (start := 230) (count := 25) block_0230 (range_cons (start := 231) (count := 24) block_0231 (range_cons (start := 232) (count := 23) block_0232 (range_cons (start := 233) (count := 22) block_0233 (range_cons (start := 234) (count := 21) block_0234 (range_cons (start := 235) (count := 20) block_0235 (range_cons (start := 236) (count := 19) block_0236 (range_cons (start := 237) (count := 18) block_0237 (range_cons (start := 238) (count := 17) block_0238 (range_cons (start := 239) (count := 16) block_0239 (range_cons (start := 240) (count := 15) block_0240 (range_cons (start := 241) (count := 14) block_0241 (range_cons (start := 242) (count := 13) block_0242 (range_cons (start := 243) (count := 12) block_0243 (range_cons (start := 244) (count := 11) block_0244 (range_cons (start := 245) (count := 10) block_0245 (range_cons (start := 246) (count := 9) block_0246 (range_cons (start := 247) (count := 8) block_0247 (range_cons (start := 248) (count := 7) block_0248 (range_cons (start := 249) (count := 6) block_0249 (range_cons (start := 250) (count := 5) block_0250 (range_cons (start := 251) (count := 4) block_0251 (range_cons (start := 252) (count := 3) block_0252 (range_cons (start := 253) (count := 2) block_0253 (range_cons (start := 254) (count := 1) block_0254 (range_cons (start := 255) (count := 0) block_0255 (range_nil 256)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
