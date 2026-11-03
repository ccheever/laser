import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0256_decision : searchedAccepted ⟨1561, 1, 2975, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1561, 1, 2975, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0256 : accepted blocks[256]! = true :=
(congrArg accepted (show blocks[256]! = ⟨1561, 1, 2975, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1561, 1, 2975, .unchanged⟩).trans block_0256_decision)

#print axioms block_0256_decision
#print axioms block_0256

theorem block_0257_decision : searchedAccepted ⟨1562, 9, 2976, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1562, 9, 2976, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0257 : accepted blocks[257]! = true :=
(congrArg accepted (show blocks[257]! = ⟨1562, 9, 2976, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1562, 9, 2976, .deleteJump⟩).trans block_0257_decision)

#print axioms block_0257_decision
#print axioms block_0257

theorem block_0258_decision : searchedAccepted ⟨1571, 1, 2984, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1571, 1, 2984, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0258 : accepted blocks[258]! = true :=
(congrArg accepted (show blocks[258]! = ⟨1571, 1, 2984, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1571, 1, 2984, .unchanged⟩).trans block_0258_decision)

#print axioms block_0258_decision
#print axioms block_0258

theorem block_0259_decision : searchedAccepted ⟨1572, 9, 2985, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1572, 9, 2985, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0259 : accepted blocks[259]! = true :=
(congrArg accepted (show blocks[259]! = ⟨1572, 9, 2985, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1572, 9, 2985, .deleteJump⟩).trans block_0259_decision)

#print axioms block_0259_decision
#print axioms block_0259

theorem block_0260_decision : searchedAccepted ⟨1581, 1, 2993, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1581, 1, 2993, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0260 : accepted blocks[260]! = true :=
(congrArg accepted (show blocks[260]! = ⟨1581, 1, 2993, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1581, 1, 2993, .unchanged⟩).trans block_0260_decision)

#print axioms block_0260_decision
#print axioms block_0260

theorem block_0261_decision : searchedAccepted ⟨1582, 1, 2994, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1582, 1, 2994, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0261 : accepted blocks[261]! = true :=
(congrArg accepted (show blocks[261]! = ⟨1582, 1, 2994, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1582, 1, 2994, .unchanged⟩).trans block_0261_decision)

#print axioms block_0261_decision
#print axioms block_0261

theorem block_0262_decision : searchedAccepted ⟨1583, 5, 2995, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1583, 5, 2995, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0262 : accepted blocks[262]! = true :=
(congrArg accepted (show blocks[262]! = ⟨1583, 5, 2995, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1583, 5, 2995, .unchanged⟩).trans block_0262_decision)

#print axioms block_0262_decision
#print axioms block_0262

theorem block_0263_decision : searchedAccepted ⟨1588, 9, 3000, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1588, 9, 3000, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0263 : accepted blocks[263]! = true :=
(congrArg accepted (show blocks[263]! = ⟨1588, 9, 3000, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1588, 9, 3000, .deleteJump⟩).trans block_0263_decision)

#print axioms block_0263_decision
#print axioms block_0263

theorem block_0264_decision : searchedAccepted ⟨1597, 1, 3008, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1597, 1, 3008, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0264 : accepted blocks[264]! = true :=
(congrArg accepted (show blocks[264]! = ⟨1597, 1, 3008, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1597, 1, 3008, .unchanged⟩).trans block_0264_decision)

#print axioms block_0264_decision
#print axioms block_0264

theorem block_0265_decision : searchedAccepted ⟨1598, 9, 3009, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1598, 9, 3009, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0265 : accepted blocks[265]! = true :=
(congrArg accepted (show blocks[265]! = ⟨1598, 9, 3009, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1598, 9, 3009, .deleteJump⟩).trans block_0265_decision)

#print axioms block_0265_decision
#print axioms block_0265

theorem block_0266_decision : searchedAccepted ⟨1607, 1, 3017, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1607, 1, 3017, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0266 : accepted blocks[266]! = true :=
(congrArg accepted (show blocks[266]! = ⟨1607, 1, 3017, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1607, 1, 3017, .unchanged⟩).trans block_0266_decision)

#print axioms block_0266_decision
#print axioms block_0266

theorem block_0267_decision : searchedAccepted ⟨1608, 9, 3018, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1608, 9, 3018, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0267 : accepted blocks[267]! = true :=
(congrArg accepted (show blocks[267]! = ⟨1608, 9, 3018, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1608, 9, 3018, .deleteJump⟩).trans block_0267_decision)

#print axioms block_0267_decision
#print axioms block_0267

theorem block_0268_decision : searchedAccepted ⟨1617, 1, 3026, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1617, 1, 3026, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0268 : accepted blocks[268]! = true :=
(congrArg accepted (show blocks[268]! = ⟨1617, 1, 3026, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1617, 1, 3026, .unchanged⟩).trans block_0268_decision)

#print axioms block_0268_decision
#print axioms block_0268

theorem block_0269_decision : searchedAccepted ⟨1618, 9, 3027, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1618, 9, 3027, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0269 : accepted blocks[269]! = true :=
(congrArg accepted (show blocks[269]! = ⟨1618, 9, 3027, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1618, 9, 3027, .deleteJump⟩).trans block_0269_decision)

#print axioms block_0269_decision
#print axioms block_0269

theorem block_0270_decision : searchedAccepted ⟨1627, 1, 3035, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1627, 1, 3035, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0270 : accepted blocks[270]! = true :=
(congrArg accepted (show blocks[270]! = ⟨1627, 1, 3035, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1627, 1, 3035, .unchanged⟩).trans block_0270_decision)

#print axioms block_0270_decision
#print axioms block_0270

theorem block_0271_decision : searchedAccepted ⟨1628, 9, 3036, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1628, 9, 3036, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0271 : accepted blocks[271]! = true :=
(congrArg accepted (show blocks[271]! = ⟨1628, 9, 3036, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1628, 9, 3036, .deleteJump⟩).trans block_0271_decision)

#print axioms block_0271_decision
#print axioms block_0271

theorem block_0272_decision : searchedAccepted ⟨1637, 1, 3044, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1637, 1, 3044, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0272 : accepted blocks[272]! = true :=
(congrArg accepted (show blocks[272]! = ⟨1637, 1, 3044, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1637, 1, 3044, .unchanged⟩).trans block_0272_decision)

#print axioms block_0272_decision
#print axioms block_0272

theorem block_0273_decision : searchedAccepted ⟨1638, 1, 3045, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1638, 1, 3045, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0273 : accepted blocks[273]! = true :=
(congrArg accepted (show blocks[273]! = ⟨1638, 1, 3045, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1638, 1, 3045, .unchanged⟩).trans block_0273_decision)

#print axioms block_0273_decision
#print axioms block_0273

theorem block_0274_decision : searchedAccepted ⟨1639, 5, 3046, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1639, 5, 3046, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0274 : accepted blocks[274]! = true :=
(congrArg accepted (show blocks[274]! = ⟨1639, 5, 3046, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1639, 5, 3046, .unchanged⟩).trans block_0274_decision)

#print axioms block_0274_decision
#print axioms block_0274

theorem block_0275_decision : searchedAccepted ⟨1644, 9, 3051, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1644, 9, 3051, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0275 : accepted blocks[275]! = true :=
(congrArg accepted (show blocks[275]! = ⟨1644, 9, 3051, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1644, 9, 3051, .deleteJump⟩).trans block_0275_decision)

#print axioms block_0275_decision
#print axioms block_0275

theorem block_0276_decision : searchedAccepted ⟨1653, 1, 3059, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1653, 1, 3059, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0276 : accepted blocks[276]! = true :=
(congrArg accepted (show blocks[276]! = ⟨1653, 1, 3059, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1653, 1, 3059, .unchanged⟩).trans block_0276_decision)

#print axioms block_0276_decision
#print axioms block_0276

theorem block_0277_decision : searchedAccepted ⟨1654, 9, 3060, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1654, 9, 3060, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0277 : accepted blocks[277]! = true :=
(congrArg accepted (show blocks[277]! = ⟨1654, 9, 3060, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1654, 9, 3060, .deleteJump⟩).trans block_0277_decision)

#print axioms block_0277_decision
#print axioms block_0277

theorem block_0278_decision : searchedAccepted ⟨1663, 1, 3068, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1663, 1, 3068, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0278 : accepted blocks[278]! = true :=
(congrArg accepted (show blocks[278]! = ⟨1663, 1, 3068, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1663, 1, 3068, .unchanged⟩).trans block_0278_decision)

#print axioms block_0278_decision
#print axioms block_0278

theorem block_0279_decision : searchedAccepted ⟨1664, 1, 3069, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1664, 1, 3069, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0279 : accepted blocks[279]! = true :=
(congrArg accepted (show blocks[279]! = ⟨1664, 1, 3069, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1664, 1, 3069, .unchanged⟩).trans block_0279_decision)

#print axioms block_0279_decision
#print axioms block_0279

theorem block_0280_decision : searchedAccepted ⟨1665, 5, 3070, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1665, 5, 3070, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0280 : accepted blocks[280]! = true :=
(congrArg accepted (show blocks[280]! = ⟨1665, 5, 3070, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1665, 5, 3070, .unchanged⟩).trans block_0280_decision)

#print axioms block_0280_decision
#print axioms block_0280

theorem block_0281_decision : searchedAccepted ⟨1670, 9, 3075, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1670, 9, 3075, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0281 : accepted blocks[281]! = true :=
(congrArg accepted (show blocks[281]! = ⟨1670, 9, 3075, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1670, 9, 3075, .deleteJump⟩).trans block_0281_decision)

#print axioms block_0281_decision
#print axioms block_0281

theorem block_0282_decision : searchedAccepted ⟨1679, 1, 3083, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1679, 1, 3083, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0282 : accepted blocks[282]! = true :=
(congrArg accepted (show blocks[282]! = ⟨1679, 1, 3083, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1679, 1, 3083, .unchanged⟩).trans block_0282_decision)

#print axioms block_0282_decision
#print axioms block_0282

theorem block_0283_decision : searchedAccepted ⟨1680, 9, 3084, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1680, 9, 3084, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0283 : accepted blocks[283]! = true :=
(congrArg accepted (show blocks[283]! = ⟨1680, 9, 3084, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1680, 9, 3084, .deleteJump⟩).trans block_0283_decision)

#print axioms block_0283_decision
#print axioms block_0283

theorem block_0284_decision : searchedAccepted ⟨1689, 1, 3092, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1689, 1, 3092, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0284 : accepted blocks[284]! = true :=
(congrArg accepted (show blocks[284]! = ⟨1689, 1, 3092, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1689, 1, 3092, .unchanged⟩).trans block_0284_decision)

#print axioms block_0284_decision
#print axioms block_0284

theorem block_0285_decision : searchedAccepted ⟨1690, 9, 3093, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1690, 9, 3093, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0285 : accepted blocks[285]! = true :=
(congrArg accepted (show blocks[285]! = ⟨1690, 9, 3093, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1690, 9, 3093, .deleteJump⟩).trans block_0285_decision)

#print axioms block_0285_decision
#print axioms block_0285

theorem block_0286_decision : searchedAccepted ⟨1699, 1, 3101, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1699, 1, 3101, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0286 : accepted blocks[286]! = true :=
(congrArg accepted (show blocks[286]! = ⟨1699, 1, 3101, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1699, 1, 3101, .unchanged⟩).trans block_0286_decision)

#print axioms block_0286_decision
#print axioms block_0286

theorem block_0287_decision : searchedAccepted ⟨1700, 9, 3102, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1700, 9, 3102, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0287 : accepted blocks[287]! = true :=
(congrArg accepted (show blocks[287]! = ⟨1700, 9, 3102, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1700, 9, 3102, .deleteJump⟩).trans block_0287_decision)

#print axioms block_0287_decision
#print axioms block_0287

theorem group_08 : checkedRange 256 32 :=
  (range_cons (start := 256) (count := 31) block_0256 (range_cons (start := 257) (count := 30) block_0257 (range_cons (start := 258) (count := 29) block_0258 (range_cons (start := 259) (count := 28) block_0259 (range_cons (start := 260) (count := 27) block_0260 (range_cons (start := 261) (count := 26) block_0261 (range_cons (start := 262) (count := 25) block_0262 (range_cons (start := 263) (count := 24) block_0263 (range_cons (start := 264) (count := 23) block_0264 (range_cons (start := 265) (count := 22) block_0265 (range_cons (start := 266) (count := 21) block_0266 (range_cons (start := 267) (count := 20) block_0267 (range_cons (start := 268) (count := 19) block_0268 (range_cons (start := 269) (count := 18) block_0269 (range_cons (start := 270) (count := 17) block_0270 (range_cons (start := 271) (count := 16) block_0271 (range_cons (start := 272) (count := 15) block_0272 (range_cons (start := 273) (count := 14) block_0273 (range_cons (start := 274) (count := 13) block_0274 (range_cons (start := 275) (count := 12) block_0275 (range_cons (start := 276) (count := 11) block_0276 (range_cons (start := 277) (count := 10) block_0277 (range_cons (start := 278) (count := 9) block_0278 (range_cons (start := 279) (count := 8) block_0279 (range_cons (start := 280) (count := 7) block_0280 (range_cons (start := 281) (count := 6) block_0281 (range_cons (start := 282) (count := 5) block_0282 (range_cons (start := 283) (count := 4) block_0283 (range_cons (start := 284) (count := 3) block_0284 (range_cons (start := 285) (count := 2) block_0285 (range_cons (start := 286) (count := 1) block_0286 (range_cons (start := 287) (count := 0) block_0287 (range_nil 288)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
