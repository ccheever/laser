import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0288_decision : searchedAccepted ⟨1709, 3, 3110, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1709, 3, 3110, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0288 : accepted blocks[288]! = true :=
(congrArg accepted (show blocks[288]! = ⟨1709, 3, 3110, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1709, 3, 3110, .deleteJump⟩).trans block_0288_decision)

#print axioms block_0288_decision
#print axioms block_0288

theorem block_0289_decision : searchedAccepted ⟨1712, 2, 3112, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1712, 2, 3112, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0289 : accepted blocks[289]! = true :=
(congrArg accepted (show blocks[289]! = ⟨1712, 2, 3112, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1712, 2, 3112, .unchanged⟩).trans block_0289_decision)

#print axioms block_0289_decision
#print axioms block_0289

theorem block_0290_decision : searchedAccepted ⟨1714, 11, 3114, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1714, 11, 3114, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0290 : accepted blocks[290]! = true :=
(congrArg accepted (show blocks[290]! = ⟨1714, 11, 3114, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1714, 11, 3114, .unchanged⟩).trans block_0290_decision)

#print axioms block_0290_decision
#print axioms block_0290

theorem block_0291_decision : searchedAccepted ⟨1725, 44, 3125, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1725, 44, 3125, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0291 : accepted blocks[291]! = true :=
(congrArg accepted (show blocks[291]! = ⟨1725, 44, 3125, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1725, 44, 3125, .deleteJump⟩).trans block_0291_decision)

#print axioms block_0291_decision
#print axioms block_0291

theorem block_0292_decision : searchedAccepted ⟨1769, 1, 3168, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1769, 1, 3168, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0292 : accepted blocks[292]! = true :=
(congrArg accepted (show blocks[292]! = ⟨1769, 1, 3168, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1769, 1, 3168, .deleteJump⟩).trans block_0292_decision)

#print axioms block_0292_decision
#print axioms block_0292

theorem block_0293_decision : searchedAccepted ⟨1770, 2, 3168, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1770, 2, 3168, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0293 : accepted blocks[293]! = true :=
(congrArg accepted (show blocks[293]! = ⟨1770, 2, 3168, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1770, 2, 3168, .unchanged⟩).trans block_0293_decision)

#print axioms block_0293_decision
#print axioms block_0293

theorem block_0294_decision : searchedAccepted ⟨1772, 7, 3170, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1772, 7, 3170, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0294 : accepted blocks[294]! = true :=
(congrArg accepted (show blocks[294]! = ⟨1772, 7, 3170, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1772, 7, 3170, .unchanged⟩).trans block_0294_decision)

#print axioms block_0294_decision
#print axioms block_0294

theorem block_0295_decision : searchedAccepted ⟨1779, 5, 3177, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1779, 5, 3177, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0295 : accepted blocks[295]! = true :=
(congrArg accepted (show blocks[295]! = ⟨1779, 5, 3177, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1779, 5, 3177, .deleteJump⟩).trans block_0295_decision)

#print axioms block_0295_decision
#print axioms block_0295

theorem block_0296_decision : searchedAccepted ⟨1784, 3, 3181, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1784, 3, 3181, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0296 : accepted blocks[296]! = true :=
(congrArg accepted (show blocks[296]! = ⟨1784, 3, 3181, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1784, 3, 3181, .unchanged⟩).trans block_0296_decision)

#print axioms block_0296_decision
#print axioms block_0296

theorem block_0297_decision : searchedAccepted ⟨1787, 1, 3184, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1787, 1, 3184, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0297 : accepted blocks[297]! = true :=
(congrArg accepted (show blocks[297]! = ⟨1787, 1, 3184, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1787, 1, 3184, .unchanged⟩).trans block_0297_decision)

#print axioms block_0297_decision
#print axioms block_0297

theorem block_0298_decision : searchedAccepted ⟨1788, 7, 3185, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1788, 7, 3185, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0298 : accepted blocks[298]! = true :=
(congrArg accepted (show blocks[298]! = ⟨1788, 7, 3185, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1788, 7, 3185, .unchanged⟩).trans block_0298_decision)

#print axioms block_0298_decision
#print axioms block_0298

theorem block_0299_decision : searchedAccepted ⟨1795, 6, 3192, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1795, 6, 3192, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0299 : accepted blocks[299]! = true :=
(congrArg accepted (show blocks[299]! = ⟨1795, 6, 3192, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1795, 6, 3192, .deleteJump⟩).trans block_0299_decision)

#print axioms block_0299_decision
#print axioms block_0299

theorem block_0300_decision : searchedAccepted ⟨1801, 1, 3197, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1801, 1, 3197, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0300 : accepted blocks[300]! = true :=
(congrArg accepted (show blocks[300]! = ⟨1801, 1, 3197, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1801, 1, 3197, .unchanged⟩).trans block_0300_decision)

#print axioms block_0300_decision
#print axioms block_0300

theorem block_0301_decision : searchedAccepted ⟨1802, 3, 3198, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1802, 3, 3198, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0301 : accepted blocks[301]! = true :=
(congrArg accepted (show blocks[301]! = ⟨1802, 3, 3198, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1802, 3, 3198, .unchanged⟩).trans block_0301_decision)

#print axioms block_0301_decision
#print axioms block_0301

theorem block_0302_decision : searchedAccepted ⟨1805, 1, 3201, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1805, 1, 3201, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0302 : accepted blocks[302]! = true :=
(congrArg accepted (show blocks[302]! = ⟨1805, 1, 3201, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1805, 1, 3201, .unchanged⟩).trans block_0302_decision)

#print axioms block_0302_decision
#print axioms block_0302

theorem block_0303_decision : searchedAccepted ⟨1806, 5, 3202, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1806, 5, 3202, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0303 : accepted blocks[303]! = true :=
(congrArg accepted (show blocks[303]! = ⟨1806, 5, 3202, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1806, 5, 3202, .unchanged⟩).trans block_0303_decision)

#print axioms block_0303_decision
#print axioms block_0303

theorem block_0304_decision : searchedAccepted ⟨1811, 4, 3207, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1811, 4, 3207, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0304 : accepted blocks[304]! = true :=
(congrArg accepted (show blocks[304]! = ⟨1811, 4, 3207, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1811, 4, 3207, .deleteJump⟩).trans block_0304_decision)

#print axioms block_0304_decision
#print axioms block_0304

theorem block_0305_decision : searchedAccepted ⟨1815, 1, 3210, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1815, 1, 3210, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0305 : accepted blocks[305]! = true :=
(congrArg accepted (show blocks[305]! = ⟨1815, 1, 3210, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1815, 1, 3210, .unchanged⟩).trans block_0305_decision)

#print axioms block_0305_decision
#print axioms block_0305

theorem block_0306_decision : searchedAccepted ⟨1816, 2, 3211, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1816, 2, 3211, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0306 : accepted blocks[306]! = true :=
(congrArg accepted (show blocks[306]! = ⟨1816, 2, 3211, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1816, 2, 3211, .unchanged⟩).trans block_0306_decision)

#print axioms block_0306_decision
#print axioms block_0306

theorem block_0307_decision : searchedAccepted ⟨1818, 1, 3213, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1818, 1, 3213, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0307 : accepted blocks[307]! = true :=
(congrArg accepted (show blocks[307]! = ⟨1818, 1, 3213, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1818, 1, 3213, .unchanged⟩).trans block_0307_decision)

#print axioms block_0307_decision
#print axioms block_0307

theorem block_0308_decision : searchedAccepted ⟨1819, 4, 3214, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1819, 4, 3214, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0308 : accepted blocks[308]! = true :=
(congrArg accepted (show blocks[308]! = ⟨1819, 4, 3214, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1819, 4, 3214, .unchanged⟩).trans block_0308_decision)

#print axioms block_0308_decision
#print axioms block_0308

theorem block_0309_decision : searchedAccepted ⟨1823, 3, 3218, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1823, 3, 3218, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0309 : accepted blocks[309]! = true :=
(congrArg accepted (show blocks[309]! = ⟨1823, 3, 3218, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1823, 3, 3218, .deleteJump⟩).trans block_0309_decision)

#print axioms block_0309_decision
#print axioms block_0309

theorem block_0310_decision : searchedAccepted ⟨1826, 2, 3220, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1826, 2, 3220, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0310 : accepted blocks[310]! = true :=
(congrArg accepted (show blocks[310]! = ⟨1826, 2, 3220, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1826, 2, 3220, .unchanged⟩).trans block_0310_decision)

#print axioms block_0310_decision
#print axioms block_0310

theorem block_0311_decision : searchedAccepted ⟨1828, 4, 1811, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1828, 4, 1811, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0311 : accepted blocks[311]! = true :=
(congrArg accepted (show blocks[311]! = ⟨1828, 4, 1811, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1828, 4, 1811, .unchanged⟩).trans block_0311_decision)

#print axioms block_0311_decision
#print axioms block_0311

theorem block_0312_decision : searchedAccepted ⟨1832, 2, 1815, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1832, 2, 1815, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0312 : accepted blocks[312]! = true :=
(congrArg accepted (show blocks[312]! = ⟨1832, 2, 1815, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1832, 2, 1815, .unchanged⟩).trans block_0312_decision)

#print axioms block_0312_decision
#print axioms block_0312

theorem block_0313_decision : searchedAccepted ⟨1834, 8, 1817, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1834, 8, 1817, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0313 : accepted blocks[313]! = true :=
(congrArg accepted (show blocks[313]! = ⟨1834, 8, 1817, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1834, 8, 1817, .unchanged⟩).trans block_0313_decision)

#print axioms block_0313_decision
#print axioms block_0313

theorem block_0314_decision : searchedAccepted ⟨1842, 25, 1825, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1842, 25, 1825, .complement⟩).symm.trans (by decide +kernel)

theorem block_0314 : accepted blocks[314]! = true :=
(congrArg accepted (show blocks[314]! = ⟨1842, 25, 1825, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1842, 25, 1825, .complement⟩).trans block_0314_decision)

#print axioms block_0314_decision
#print axioms block_0314

theorem block_0315_decision : searchedAccepted ⟨1867, 2, 2119, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1867, 2, 2119, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0315 : accepted blocks[315]! = true :=
(congrArg accepted (show blocks[315]! = ⟨1867, 2, 2119, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1867, 2, 2119, .unchanged⟩).trans block_0315_decision)

#print axioms block_0315_decision
#print axioms block_0315

theorem block_0316_decision : searchedAccepted ⟨1869, 5, 1850, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1869, 5, 1850, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0316 : accepted blocks[316]! = true :=
(congrArg accepted (show blocks[316]! = ⟨1869, 5, 1850, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1869, 5, 1850, .unchanged⟩).trans block_0316_decision)

#print axioms block_0316_decision
#print axioms block_0316

theorem block_0317_decision : searchedAccepted ⟨1874, 1, 1855, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1874, 1, 1855, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0317 : accepted blocks[317]! = true :=
(congrArg accepted (show blocks[317]! = ⟨1874, 1, 1855, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1874, 1, 1855, .deleteJump⟩).trans block_0317_decision)

#print axioms block_0317_decision
#print axioms block_0317

theorem block_0318_decision : searchedAccepted ⟨1875, 3, 3222, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1875, 3, 3222, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0318 : accepted blocks[318]! = true :=
(congrArg accepted (show blocks[318]! = ⟨1875, 3, 3222, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1875, 3, 3222, .unchanged⟩).trans block_0318_decision)

#print axioms block_0318_decision
#print axioms block_0318

theorem block_0319_decision : searchedAccepted ⟨1878, 1, 3225, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨1878, 1, 3225, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0319 : accepted blocks[319]! = true :=
(congrArg accepted (show blocks[319]! = ⟨1878, 1, 3225, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1878, 1, 3225, .unchanged⟩).trans block_0319_decision)

#print axioms block_0319_decision
#print axioms block_0319

theorem group_09 : checkedRange 288 32 :=
  (range_cons (start := 288) (count := 31) block_0288 (range_cons (start := 289) (count := 30) block_0289 (range_cons (start := 290) (count := 29) block_0290 (range_cons (start := 291) (count := 28) block_0291 (range_cons (start := 292) (count := 27) block_0292 (range_cons (start := 293) (count := 26) block_0293 (range_cons (start := 294) (count := 25) block_0294 (range_cons (start := 295) (count := 24) block_0295 (range_cons (start := 296) (count := 23) block_0296 (range_cons (start := 297) (count := 22) block_0297 (range_cons (start := 298) (count := 21) block_0298 (range_cons (start := 299) (count := 20) block_0299 (range_cons (start := 300) (count := 19) block_0300 (range_cons (start := 301) (count := 18) block_0301 (range_cons (start := 302) (count := 17) block_0302 (range_cons (start := 303) (count := 16) block_0303 (range_cons (start := 304) (count := 15) block_0304 (range_cons (start := 305) (count := 14) block_0305 (range_cons (start := 306) (count := 13) block_0306 (range_cons (start := 307) (count := 12) block_0307 (range_cons (start := 308) (count := 11) block_0308 (range_cons (start := 309) (count := 10) block_0309 (range_cons (start := 310) (count := 9) block_0310 (range_cons (start := 311) (count := 8) block_0311 (range_cons (start := 312) (count := 7) block_0312 (range_cons (start := 313) (count := 6) block_0313 (range_cons (start := 314) (count := 5) block_0314 (range_cons (start := 315) (count := 4) block_0315 (range_cons (start := 316) (count := 3) block_0316 (range_cons (start := 317) (count := 2) block_0317 (range_cons (start := 318) (count := 1) block_0318 (range_cons (start := 319) (count := 0) block_0319 (range_nil 320)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
