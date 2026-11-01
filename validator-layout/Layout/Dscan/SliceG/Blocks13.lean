import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 416–447.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0416 : accepted blocks[416]! = true :=
  (congrArg accepted (show blocks[416]! = ⟨2360, 5, 3310, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2360, 5, 3310, .unchanged⟩).trans (by decide +kernel))
theorem block_0417 : accepted blocks[417]! = true :=
  (congrArg accepted (show blocks[417]! = ⟨2365, 8, 3315, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2365, 8, 3315, .deleteJump⟩).trans (by decide +kernel))
theorem block_0418 : accepted blocks[418]! = true :=
  (congrArg accepted (show blocks[418]! = ⟨2373, 1, 3322, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2373, 1, 3322, .unchanged⟩).trans (by decide +kernel))
theorem block_0419 : accepted blocks[419]! = true :=
  (congrArg accepted (show blocks[419]! = ⟨2374, 8, 3323, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2374, 8, 3323, .deleteJump⟩).trans (by decide +kernel))
theorem block_0420 : accepted blocks[420]! = true :=
  (congrArg accepted (show blocks[420]! = ⟨2382, 1, 3330, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2382, 1, 3330, .unchanged⟩).trans (by decide +kernel))
theorem block_0421 : accepted blocks[421]! = true :=
  (congrArg accepted (show blocks[421]! = ⟨2383, 7, 3331, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2383, 7, 3331, .unchanged⟩).trans (by decide +kernel))
theorem block_0422 : accepted blocks[422]! = true :=
  (congrArg accepted (show blocks[422]! = ⟨2390, 2, 3338, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2390, 2, 3338, .unchanged⟩).trans (by decide +kernel))
theorem block_0423 : accepted blocks[423]! = true :=
  (congrArg accepted (show blocks[423]! = ⟨2392, 1, 3340, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2392, 1, 3340, .deleteJump⟩).trans (by decide +kernel))
theorem block_0424 : accepted blocks[424]! = true :=
  (congrArg accepted (show blocks[424]! = ⟨2393, 3, 3340, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2393, 3, 3340, .unchanged⟩).trans (by decide +kernel))
theorem block_0425 : accepted blocks[425]! = true :=
  (congrArg accepted (show blocks[425]! = ⟨2396, 3, 3343, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2396, 3, 3343, .deleteJump⟩).trans (by decide +kernel))
theorem block_0426 : accepted blocks[426]! = true :=
  (congrArg accepted (show blocks[426]! = ⟨2399, 3, 3345, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2399, 3, 3345, .unchanged⟩).trans (by decide +kernel))
theorem block_0427 : accepted blocks[427]! = true :=
  (congrArg accepted (show blocks[427]! = ⟨2402, 3, 3348, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2402, 3, 3348, .deleteJump⟩).trans (by decide +kernel))
theorem block_0428 : accepted blocks[428]! = true :=
  (congrArg accepted (show blocks[428]! = ⟨2405, 1, 3350, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2405, 1, 3350, .unchanged⟩).trans (by decide +kernel))
theorem block_0429 : accepted blocks[429]! = true :=
  (congrArg accepted (show blocks[429]! = ⟨2406, 3, 3351, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2406, 3, 3351, .unchanged⟩).trans (by decide +kernel))
theorem block_0430 : accepted blocks[430]! = true :=
  (congrArg accepted (show blocks[430]! = ⟨2409, 1, 3354, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2409, 1, 3354, .deleteJump⟩).trans (by decide +kernel))
theorem block_0431 : accepted blocks[431]! = true :=
  (congrArg accepted (show blocks[431]! = ⟨2410, 3, 3354, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2410, 3, 3354, .unchanged⟩).trans (by decide +kernel))
theorem block_0432 : accepted blocks[432]! = true :=
  (congrArg accepted (show blocks[432]! = ⟨2413, 19, 3357, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2413, 19, 3357, .unchanged⟩).trans (by decide +kernel))
theorem block_0433 : accepted blocks[433]! = true :=
  (congrArg accepted (show blocks[433]! = ⟨2432, 21, 3376, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2432, 21, 3376, .unchanged⟩).trans (by decide +kernel))
theorem block_0434 : accepted blocks[434]! = true :=
  (congrArg accepted (show blocks[434]! = ⟨2453, 6, 3397, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2453, 6, 3397, .unchanged⟩).trans (by decide +kernel))
theorem block_0435 : accepted blocks[435]! = true :=
  (congrArg accepted (show blocks[435]! = ⟨2459, 4, 3403, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2459, 4, 3403, .unchanged⟩).trans (by decide +kernel))
theorem block_0436 : accepted blocks[436]! = true :=
  (congrArg accepted (show blocks[436]! = ⟨2463, 2, 3407, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2463, 2, 3407, .deleteJump⟩).trans (by decide +kernel))
theorem block_0437 : accepted blocks[437]! = true :=
  (congrArg accepted (show blocks[437]! = ⟨2465, 1, 3408, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2465, 1, 3408, .deleteJump⟩).trans (by decide +kernel))
theorem block_0438 : accepted blocks[438]! = true :=
  (congrArg accepted (show blocks[438]! = ⟨2466, 3, 3408, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2466, 3, 3408, .unchanged⟩).trans (by decide +kernel))
theorem block_0439 : accepted blocks[439]! = true :=
  (congrArg accepted (show blocks[439]! = ⟨2469, 4, 3411, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2469, 4, 3411, .unchanged⟩).trans (by decide +kernel))
theorem block_0440 : accepted blocks[440]! = true :=
  (congrArg accepted (show blocks[440]! = ⟨2473, 3, 3415, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2473, 3, 3415, .unchanged⟩).trans (by decide +kernel))
theorem block_0441 : accepted blocks[441]! = true :=
  (congrArg accepted (show blocks[441]! = ⟨2476, 1, 3418, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2476, 1, 3418, .deleteJump⟩).trans (by decide +kernel))
theorem block_0442 : accepted blocks[442]! = true :=
  (congrArg accepted (show blocks[442]! = ⟨2477, 5, 3418, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2477, 5, 3418, .unchanged⟩).trans (by decide +kernel))
theorem block_0443 : accepted blocks[443]! = true :=
  (congrArg accepted (show blocks[443]! = ⟨2482, 11, 3423, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2482, 11, 3423, .unchanged⟩).trans (by decide +kernel))
theorem block_0444 : accepted blocks[444]! = true :=
  (congrArg accepted (show blocks[444]! = ⟨2493, 1, 3434, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2493, 1, 3434, .unchanged⟩).trans (by decide +kernel))
theorem block_0445 : accepted blocks[445]! = true :=
  (congrArg accepted (show blocks[445]! = ⟨2494, 4, 3435, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2494, 4, 3435, .unchanged⟩).trans (by decide +kernel))
theorem block_0446 : accepted blocks[446]! = true :=
  (congrArg accepted (show blocks[446]! = ⟨2498, 1, 3439, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2498, 1, 3439, .unchanged⟩).trans (by decide +kernel))
theorem block_0447 : accepted blocks[447]! = true :=
  (congrArg accepted (show blocks[447]! = ⟨2499, 3, 3440, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2499, 3, 3440, .deleteJump⟩).trans (by decide +kernel))

theorem group_13 : checkedRange 416 32 :=
  (range_cons (start := 416) (count := 31) block_0416 (range_cons (start := 417) (count := 30) block_0417 (range_cons (start := 418) (count := 29) block_0418 (range_cons (start := 419) (count := 28) block_0419 (range_cons (start := 420) (count := 27) block_0420 (range_cons (start := 421) (count := 26) block_0421 (range_cons (start := 422) (count := 25) block_0422 (range_cons (start := 423) (count := 24) block_0423 (range_cons (start := 424) (count := 23) block_0424 (range_cons (start := 425) (count := 22) block_0425 (range_cons (start := 426) (count := 21) block_0426 (range_cons (start := 427) (count := 20) block_0427 (range_cons (start := 428) (count := 19) block_0428 (range_cons (start := 429) (count := 18) block_0429 (range_cons (start := 430) (count := 17) block_0430 (range_cons (start := 431) (count := 16) block_0431 (range_cons (start := 432) (count := 15) block_0432 (range_cons (start := 433) (count := 14) block_0433 (range_cons (start := 434) (count := 13) block_0434 (range_cons (start := 435) (count := 12) block_0435 (range_cons (start := 436) (count := 11) block_0436 (range_cons (start := 437) (count := 10) block_0437 (range_cons (start := 438) (count := 9) block_0438 (range_cons (start := 439) (count := 8) block_0439 (range_cons (start := 440) (count := 7) block_0440 (range_cons (start := 441) (count := 6) block_0441 (range_cons (start := 442) (count := 5) block_0442 (range_cons (start := 443) (count := 4) block_0443 (range_cons (start := 444) (count := 3) block_0444 (range_cons (start := 445) (count := 2) block_0445 (range_cons (start := 446) (count := 1) block_0446 (range_cons (start := 447) (count := 0) block_0447 (range_nil 448)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
