import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 384–415.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0384 : accepted blocks[384]! = true :=
  (congrArg accepted (show blocks[384]! = ⟨2184, 1, 1913, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2184, 1, 1913, .complement⟩).trans (by decide +kernel))
theorem block_0385 : accepted blocks[385]! = true :=
  (congrArg accepted (show blocks[385]! = ⟨2185, 1, 3276, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2185, 1, 3276, .unchanged⟩).trans (by decide +kernel))
theorem block_0386 : accepted blocks[386]! = true :=
  (congrArg accepted (show blocks[386]! = ⟨2186, 3, 1914, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2186, 3, 1914, .unchanged⟩).trans (by decide +kernel))
theorem block_0387 : accepted blocks[387]! = true :=
  (congrArg accepted (show blocks[387]! = ⟨2189, 3, 1917, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2189, 3, 1917, .deleteJump⟩).trans (by decide +kernel))
theorem block_0388 : accepted blocks[388]! = true :=
  (congrArg accepted (show blocks[388]! = ⟨2192, 2, 1919, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨2192, 2, 1919, .insertJump⟩).trans (by decide +kernel))
theorem block_0389 : accepted blocks[389]! = true :=
  (congrArg accepted (show blocks[389]! = ⟨2194, 1, 1224, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2194, 1, 1224, .unchanged⟩).trans (by decide +kernel))
theorem block_0390 : accepted blocks[390]! = true :=
  (congrArg accepted (show blocks[390]! = ⟨2195, 3, 1225, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2195, 3, 1225, .deleteJump⟩).trans (by decide +kernel))
theorem block_0391 : accepted blocks[391]! = true :=
  (congrArg accepted (show blocks[391]! = ⟨2198, 1, 3277, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2198, 1, 3277, .unchanged⟩).trans (by decide +kernel))
theorem block_0392 : accepted blocks[392]! = true :=
  (congrArg accepted (show blocks[392]! = ⟨2199, 29, 1599, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2199, 29, 1599, .unchanged⟩).trans (by decide +kernel))
theorem block_0393 : accepted blocks[393]! = true :=
  (congrArg accepted (show blocks[393]! = ⟨2228, 17, 1628, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2228, 17, 1628, .unchanged⟩).trans (by decide +kernel))
theorem block_0394 : accepted blocks[394]! = true :=
  (congrArg accepted (show blocks[394]! = ⟨2245, 5, 1645, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2245, 5, 1645, .unchanged⟩).trans (by decide +kernel))
theorem block_0395 : accepted blocks[395]! = true :=
  (congrArg accepted (show blocks[395]! = ⟨2250, 6, 1650, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2250, 6, 1650, .complement⟩).trans (by decide +kernel))
theorem block_0396 : accepted blocks[396]! = true :=
  (congrArg accepted (show blocks[396]! = ⟨2256, 1, 3278, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2256, 1, 3278, .unchanged⟩).trans (by decide +kernel))
theorem block_0397 : accepted blocks[397]! = true :=
  (congrArg accepted (show blocks[397]! = ⟨2257, 2, 1656, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2257, 2, 1656, .unchanged⟩).trans (by decide +kernel))
theorem block_0398 : accepted blocks[398]! = true :=
  (congrArg accepted (show blocks[398]! = ⟨2259, 2, 1658, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2259, 2, 1658, .deleteJump⟩).trans (by decide +kernel))
theorem block_0399 : accepted blocks[399]! = true :=
  (congrArg accepted (show blocks[399]! = ⟨2261, 1, 1659, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2261, 1, 1659, .complement⟩).trans (by decide +kernel))
theorem block_0400 : accepted blocks[400]! = true :=
  (congrArg accepted (show blocks[400]! = ⟨2262, 3, 3279, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2262, 3, 3279, .unchanged⟩).trans (by decide +kernel))
theorem block_0401 : accepted blocks[401]! = true :=
  (congrArg accepted (show blocks[401]! = ⟨2265, 6, 1660, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2265, 6, 1660, .unchanged⟩).trans (by decide +kernel))
theorem block_0402 : accepted blocks[402]! = true :=
  (congrArg accepted (show blocks[402]! = ⟨2271, 7, 1666, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2271, 7, 1666, .deleteJump⟩).trans (by decide +kernel))
theorem block_0403 : accepted blocks[403]! = true :=
  (congrArg accepted (show blocks[403]! = ⟨2278, 1, 1672, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2278, 1, 1672, .unchanged⟩).trans (by decide +kernel))
theorem block_0404 : accepted blocks[404]! = true :=
  (congrArg accepted (show blocks[404]! = ⟨2279, 26, 1673, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2279, 26, 1673, .unchanged⟩).trans (by decide +kernel))
theorem block_0405 : accepted blocks[405]! = true :=
  (congrArg accepted (show blocks[405]! = ⟨2305, 18, 1699, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2305, 18, 1699, .deleteJump⟩).trans (by decide +kernel))
theorem block_0406 : accepted blocks[406]! = true :=
  (congrArg accepted (show blocks[406]! = ⟨2323, 1, 1716, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2323, 1, 1716, .unchanged⟩).trans (by decide +kernel))
theorem block_0407 : accepted blocks[407]! = true :=
  (congrArg accepted (show blocks[407]! = ⟨2324, 2, 1717, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2324, 2, 1717, .deleteJump⟩).trans (by decide +kernel))
theorem block_0408 : accepted blocks[408]! = true :=
  (congrArg accepted (show blocks[408]! = ⟨2326, 1, 3282, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨2326, 1, 3282, .insertJump⟩).trans (by decide +kernel))
theorem block_0409 : accepted blocks[409]! = true :=
  (congrArg accepted (show blocks[409]! = ⟨2327, 3, 1718, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2327, 3, 1718, .unchanged⟩).trans (by decide +kernel))
theorem block_0410 : accepted blocks[410]! = true :=
  (congrArg accepted (show blocks[410]! = ⟨2330, 2, 1227, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2330, 2, 1227, .unchanged⟩).trans (by decide +kernel))
theorem block_0411 : accepted blocks[411]! = true :=
  (congrArg accepted (show blocks[411]! = ⟨2332, 5, 3284, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2332, 5, 3284, .unchanged⟩).trans (by decide +kernel))
theorem block_0412 : accepted blocks[412]! = true :=
  (congrArg accepted (show blocks[412]! = ⟨2337, 3, 3289, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2337, 3, 3289, .deleteJump⟩).trans (by decide +kernel))
theorem block_0413 : accepted blocks[413]! = true :=
  (congrArg accepted (show blocks[413]! = ⟨2340, 5, 3291, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2340, 5, 3291, .deleteJump⟩).trans (by decide +kernel))
theorem block_0414 : accepted blocks[414]! = true :=
  (congrArg accepted (show blocks[414]! = ⟨2345, 2, 3295, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2345, 2, 3295, .unchanged⟩).trans (by decide +kernel))
theorem block_0415 : accepted blocks[415]! = true :=
  (congrArg accepted (show blocks[415]! = ⟨2347, 13, 3297, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2347, 13, 3297, .unchanged⟩).trans (by decide +kernel))

theorem group_12 : checkedRange 384 32 :=
  (range_cons (start := 384) (count := 31) block_0384 (range_cons (start := 385) (count := 30) block_0385 (range_cons (start := 386) (count := 29) block_0386 (range_cons (start := 387) (count := 28) block_0387 (range_cons (start := 388) (count := 27) block_0388 (range_cons (start := 389) (count := 26) block_0389 (range_cons (start := 390) (count := 25) block_0390 (range_cons (start := 391) (count := 24) block_0391 (range_cons (start := 392) (count := 23) block_0392 (range_cons (start := 393) (count := 22) block_0393 (range_cons (start := 394) (count := 21) block_0394 (range_cons (start := 395) (count := 20) block_0395 (range_cons (start := 396) (count := 19) block_0396 (range_cons (start := 397) (count := 18) block_0397 (range_cons (start := 398) (count := 17) block_0398 (range_cons (start := 399) (count := 16) block_0399 (range_cons (start := 400) (count := 15) block_0400 (range_cons (start := 401) (count := 14) block_0401 (range_cons (start := 402) (count := 13) block_0402 (range_cons (start := 403) (count := 12) block_0403 (range_cons (start := 404) (count := 11) block_0404 (range_cons (start := 405) (count := 10) block_0405 (range_cons (start := 406) (count := 9) block_0406 (range_cons (start := 407) (count := 8) block_0407 (range_cons (start := 408) (count := 7) block_0408 (range_cons (start := 409) (count := 6) block_0409 (range_cons (start := 410) (count := 5) block_0410 (range_cons (start := 411) (count := 4) block_0411 (range_cons (start := 412) (count := 3) block_0412 (range_cons (start := 413) (count := 2) block_0413 (range_cons (start := 414) (count := 1) block_0414 (range_cons (start := 415) (count := 0) block_0415 (range_nil 416)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
