import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0352_decision : searchedAccepted ⟨2008, 8, 3234, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2008, 8, 3234, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0352 : accepted blocks[352]! = true :=
(congrArg accepted (show blocks[352]! = ⟨2008, 8, 3234, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2008, 8, 3234, .unchanged⟩).trans block_0352_decision)

#print axioms block_0352_decision
#print axioms block_0352

theorem block_0353_decision : searchedAccepted ⟨2016, 1, 1186, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2016, 1, 1186, .complement⟩).symm.trans (by decide +kernel)

theorem block_0353 : accepted blocks[353]! = true :=
(congrArg accepted (show blocks[353]! = ⟨2016, 1, 1186, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2016, 1, 1186, .complement⟩).trans block_0353_decision)

#print axioms block_0353_decision
#print axioms block_0353

theorem block_0354_decision : searchedAccepted ⟨2017, 8, 3242, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2017, 8, 3242, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0354 : accepted blocks[354]! = true :=
(congrArg accepted (show blocks[354]! = ⟨2017, 8, 3242, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2017, 8, 3242, .unchanged⟩).trans block_0354_decision)

#print axioms block_0354_decision
#print axioms block_0354

theorem block_0355_decision : searchedAccepted ⟨2025, 1, 1187, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2025, 1, 1187, .complement⟩).symm.trans (by decide +kernel)

theorem block_0355 : accepted blocks[355]! = true :=
(congrArg accepted (show blocks[355]! = ⟨2025, 1, 1187, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2025, 1, 1187, .complement⟩).trans block_0355_decision)

#print axioms block_0355_decision
#print axioms block_0355

theorem block_0356_decision : searchedAccepted ⟨2026, 8, 3250, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2026, 8, 3250, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0356 : accepted blocks[356]! = true :=
(congrArg accepted (show blocks[356]! = ⟨2026, 8, 3250, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2026, 8, 3250, .unchanged⟩).trans block_0356_decision)

#print axioms block_0356_decision
#print axioms block_0356

theorem block_0357_decision : searchedAccepted ⟨2034, 1, 1188, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2034, 1, 1188, .complement⟩).symm.trans (by decide +kernel)

theorem block_0357 : accepted blocks[357]! = true :=
(congrArg accepted (show blocks[357]! = ⟨2034, 1, 1188, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2034, 1, 1188, .complement⟩).trans block_0357_decision)

#print axioms block_0357_decision
#print axioms block_0357

theorem block_0358_decision : searchedAccepted ⟨2035, 8, 3258, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2035, 8, 3258, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0358 : accepted blocks[358]! = true :=
(congrArg accepted (show blocks[358]! = ⟨2035, 8, 3258, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2035, 8, 3258, .unchanged⟩).trans block_0358_decision)

#print axioms block_0358_decision
#print axioms block_0358

theorem block_0359_decision : searchedAccepted ⟨2043, 1, 1189, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2043, 1, 1189, .complement⟩).symm.trans (by decide +kernel)

theorem block_0359 : accepted blocks[359]! = true :=
(congrArg accepted (show blocks[359]! = ⟨2043, 1, 1189, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2043, 1, 1189, .complement⟩).trans block_0359_decision)

#print axioms block_0359_decision
#print axioms block_0359

theorem block_0360_decision : searchedAccepted ⟨2044, 8, 3266, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2044, 8, 3266, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0360 : accepted blocks[360]! = true :=
(congrArg accepted (show blocks[360]! = ⟨2044, 8, 3266, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2044, 8, 3266, .unchanged⟩).trans block_0360_decision)

#print axioms block_0360_decision
#print axioms block_0360

theorem block_0361_decision : searchedAccepted ⟨2052, 1, 1190, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2052, 1, 1190, .complement⟩).symm.trans (by decide +kernel)

theorem block_0361 : accepted blocks[361]! = true :=
(congrArg accepted (show blocks[361]! = ⟨2052, 1, 1190, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2052, 1, 1190, .complement⟩).trans block_0361_decision)

#print axioms block_0361_decision
#print axioms block_0361

theorem block_0362_decision : searchedAccepted ⟨2053, 2, 3274, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2053, 2, 3274, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0362 : accepted blocks[362]! = true :=
(congrArg accepted (show blocks[362]! = ⟨2053, 2, 3274, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2053, 2, 3274, .unchanged⟩).trans block_0362_decision)

#print axioms block_0362_decision
#print axioms block_0362

theorem block_0363_decision : searchedAccepted ⟨2055, 7, 1191, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2055, 7, 1191, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0363 : accepted blocks[363]! = true :=
(congrArg accepted (show blocks[363]! = ⟨2055, 7, 1191, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2055, 7, 1191, .unchanged⟩).trans block_0363_decision)

#print axioms block_0363_decision
#print axioms block_0363

theorem block_0364_decision : searchedAccepted ⟨2062, 8, 1198, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2062, 8, 1198, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0364 : accepted blocks[364]! = true :=
(congrArg accepted (show blocks[364]! = ⟨2062, 8, 1198, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2062, 8, 1198, .deleteJump⟩).trans block_0364_decision)

#print axioms block_0364_decision
#print axioms block_0364

theorem block_0365_decision : searchedAccepted ⟨2070, 1, 1205, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2070, 1, 1205, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0365 : accepted blocks[365]! = true :=
(congrArg accepted (show blocks[365]! = ⟨2070, 1, 1205, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2070, 1, 1205, .unchanged⟩).trans block_0365_decision)

#print axioms block_0365_decision
#print axioms block_0365

theorem block_0366_decision : searchedAccepted ⟨2071, 8, 1206, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2071, 8, 1206, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0366 : accepted blocks[366]! = true :=
(congrArg accepted (show blocks[366]! = ⟨2071, 8, 1206, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2071, 8, 1206, .deleteJump⟩).trans block_0366_decision)

#print axioms block_0366_decision
#print axioms block_0366

theorem block_0367_decision : searchedAccepted ⟨2079, 1, 1213, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2079, 1, 1213, .complement⟩).symm.trans (by decide +kernel)

theorem block_0367 : accepted blocks[367]! = true :=
(congrArg accepted (show blocks[367]! = ⟨2079, 1, 1213, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2079, 1, 1213, .complement⟩).trans block_0367_decision)

#print axioms block_0367_decision
#print axioms block_0367

theorem block_0368_decision : searchedAccepted ⟨2080, 8, 2003, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2080, 8, 2003, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0368 : accepted blocks[368]! = true :=
(congrArg accepted (show blocks[368]! = ⟨2080, 8, 2003, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2080, 8, 2003, .unchanged⟩).trans block_0368_decision)

#print axioms block_0368_decision
#print axioms block_0368

theorem block_0369_decision : searchedAccepted ⟨2088, 1, 1214, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2088, 1, 1214, .complement⟩).symm.trans (by decide +kernel)

theorem block_0369 : accepted blocks[369]! = true :=
(congrArg accepted (show blocks[369]! = ⟨2088, 1, 1214, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2088, 1, 1214, .complement⟩).trans block_0369_decision)

#print axioms block_0369_decision
#print axioms block_0369

theorem block_0370_decision : searchedAccepted ⟨2089, 8, 2011, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2089, 8, 2011, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0370 : accepted blocks[370]! = true :=
(congrArg accepted (show blocks[370]! = ⟨2089, 8, 2011, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2089, 8, 2011, .unchanged⟩).trans block_0370_decision)

#print axioms block_0370_decision
#print axioms block_0370

theorem block_0371_decision : searchedAccepted ⟨2097, 1, 1215, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2097, 1, 1215, .complement⟩).symm.trans (by decide +kernel)

theorem block_0371 : accepted blocks[371]! = true :=
(congrArg accepted (show blocks[371]! = ⟨2097, 1, 1215, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2097, 1, 1215, .complement⟩).trans block_0371_decision)

#print axioms block_0371_decision
#print axioms block_0371

theorem block_0372_decision : searchedAccepted ⟨2098, 8, 2019, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2098, 8, 2019, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0372 : accepted blocks[372]! = true :=
(congrArg accepted (show blocks[372]! = ⟨2098, 8, 2019, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2098, 8, 2019, .unchanged⟩).trans block_0372_decision)

#print axioms block_0372_decision
#print axioms block_0372

theorem block_0373_decision : searchedAccepted ⟨2106, 1, 1216, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2106, 1, 1216, .complement⟩).symm.trans (by decide +kernel)

theorem block_0373 : accepted blocks[373]! = true :=
(congrArg accepted (show blocks[373]! = ⟨2106, 1, 1216, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2106, 1, 1216, .complement⟩).trans block_0373_decision)

#print axioms block_0373_decision
#print axioms block_0373

theorem block_0374_decision : searchedAccepted ⟨2107, 8, 2027, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2107, 8, 2027, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0374 : accepted blocks[374]! = true :=
(congrArg accepted (show blocks[374]! = ⟨2107, 8, 2027, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2107, 8, 2027, .unchanged⟩).trans block_0374_decision)

#print axioms block_0374_decision
#print axioms block_0374

theorem block_0375_decision : searchedAccepted ⟨2115, 1, 1217, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2115, 1, 1217, .complement⟩).symm.trans (by decide +kernel)

theorem block_0375 : accepted blocks[375]! = true :=
(congrArg accepted (show blocks[375]! = ⟨2115, 1, 1217, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2115, 1, 1217, .complement⟩).trans block_0375_decision)

#print axioms block_0375_decision
#print axioms block_0375

theorem block_0376_decision : searchedAccepted ⟨2116, 8, 2035, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2116, 8, 2035, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0376 : accepted blocks[376]! = true :=
(congrArg accepted (show blocks[376]! = ⟨2116, 8, 2035, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2116, 8, 2035, .unchanged⟩).trans block_0376_decision)

#print axioms block_0376_decision
#print axioms block_0376

theorem block_0377_decision : searchedAccepted ⟨2124, 1, 1218, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2124, 1, 1218, .complement⟩).symm.trans (by decide +kernel)

theorem block_0377 : accepted blocks[377]! = true :=
(congrArg accepted (show blocks[377]! = ⟨2124, 1, 1218, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2124, 1, 1218, .complement⟩).trans block_0377_decision)

#print axioms block_0377_decision
#print axioms block_0377

theorem block_0378_decision : searchedAccepted ⟨2125, 2, 2043, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2125, 2, 2043, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0378 : accepted blocks[378]! = true :=
(congrArg accepted (show blocks[378]! = ⟨2125, 2, 2043, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2125, 2, 2043, .unchanged⟩).trans block_0378_decision)

#print axioms block_0378_decision
#print axioms block_0378

theorem block_0379_decision : searchedAccepted ⟨2127, 5, 1219, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2127, 5, 1219, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0379 : accepted blocks[379]! = true :=
(congrArg accepted (show blocks[379]! = ⟨2127, 5, 1219, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2127, 5, 1219, .unchanged⟩).trans block_0379_decision)

#print axioms block_0379_decision
#print axioms block_0379

theorem block_0380_decision : searchedAccepted ⟨2132, 1, 1224, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2132, 1, 1224, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0380 : accepted blocks[380]! = true :=
(congrArg accepted (show blocks[380]! = ⟨2132, 1, 1224, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2132, 1, 1224, .deleteJump⟩).trans block_0380_decision)

#print axioms block_0380_decision
#print axioms block_0380

theorem block_0381_decision : searchedAccepted ⟨2133, 27, 1863, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2133, 27, 1863, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0381 : accepted blocks[381]! = true :=
(congrArg accepted (show blocks[381]! = ⟨2133, 27, 1863, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2133, 27, 1863, .unchanged⟩).trans block_0381_decision)

#print axioms block_0381_decision
#print axioms block_0381

theorem block_0382_decision : searchedAccepted ⟨2160, 21, 1890, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2160, 21, 1890, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0382 : accepted blocks[382]! = true :=
(congrArg accepted (show blocks[382]! = ⟨2160, 21, 1890, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2160, 21, 1890, .unchanged⟩).trans block_0382_decision)

#print axioms block_0382_decision
#print axioms block_0382

theorem block_0383_decision : searchedAccepted ⟨2181, 3, 1911, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2181, 3, 1911, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0383 : accepted blocks[383]! = true :=
(congrArg accepted (show blocks[383]! = ⟨2181, 3, 1911, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2181, 3, 1911, .deleteJump⟩).trans block_0383_decision)

#print axioms block_0383_decision
#print axioms block_0383

theorem group_11 : checkedRange 352 32 :=
  (range_cons (start := 352) (count := 31) block_0352 (range_cons (start := 353) (count := 30) block_0353 (range_cons (start := 354) (count := 29) block_0354 (range_cons (start := 355) (count := 28) block_0355 (range_cons (start := 356) (count := 27) block_0356 (range_cons (start := 357) (count := 26) block_0357 (range_cons (start := 358) (count := 25) block_0358 (range_cons (start := 359) (count := 24) block_0359 (range_cons (start := 360) (count := 23) block_0360 (range_cons (start := 361) (count := 22) block_0361 (range_cons (start := 362) (count := 21) block_0362 (range_cons (start := 363) (count := 20) block_0363 (range_cons (start := 364) (count := 19) block_0364 (range_cons (start := 365) (count := 18) block_0365 (range_cons (start := 366) (count := 17) block_0366 (range_cons (start := 367) (count := 16) block_0367 (range_cons (start := 368) (count := 15) block_0368 (range_cons (start := 369) (count := 14) block_0369 (range_cons (start := 370) (count := 13) block_0370 (range_cons (start := 371) (count := 12) block_0371 (range_cons (start := 372) (count := 11) block_0372 (range_cons (start := 373) (count := 10) block_0373 (range_cons (start := 374) (count := 9) block_0374 (range_cons (start := 375) (count := 8) block_0375 (range_cons (start := 376) (count := 7) block_0376 (range_cons (start := 377) (count := 6) block_0377 (range_cons (start := 378) (count := 5) block_0378 (range_cons (start := 379) (count := 4) block_0379 (range_cons (start := 380) (count := 3) block_0380 (range_cons (start := 381) (count := 2) block_0381 (range_cons (start := 382) (count := 1) block_0382 (range_cons (start := 383) (count := 0) block_0383 (range_nil 384)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
