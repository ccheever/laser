import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0448_decision : searchedAccepted ⟨2502, 4, 3442, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2502, 4, 3442, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0448 : accepted blocks[448]! = true :=
(congrArg accepted (show blocks[448]! = ⟨2502, 4, 3442, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2502, 4, 3442, .unchanged⟩).trans block_0448_decision)

#print axioms block_0448_decision
#print axioms block_0448

theorem block_0449_decision : searchedAccepted ⟨2506, 6, 3446, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2506, 6, 3446, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0449 : accepted blocks[449]! = true :=
(congrArg accepted (show blocks[449]! = ⟨2506, 6, 3446, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2506, 6, 3446, .unchanged⟩).trans block_0449_decision)

#print axioms block_0449_decision
#print axioms block_0449

theorem block_0450_decision : searchedAccepted ⟨2512, 11, 3452, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2512, 11, 3452, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0450 : accepted blocks[450]! = true :=
(congrArg accepted (show blocks[450]! = ⟨2512, 11, 3452, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2512, 11, 3452, .deleteJump⟩).trans block_0450_decision)

#print axioms block_0450_decision
#print axioms block_0450

theorem block_0451_decision : searchedAccepted ⟨2523, 3, 3462, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2523, 3, 3462, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0451 : accepted blocks[451]! = true :=
(congrArg accepted (show blocks[451]! = ⟨2523, 3, 3462, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2523, 3, 3462, .unchanged⟩).trans block_0451_decision)

#print axioms block_0451_decision
#print axioms block_0451

theorem block_0452_decision : searchedAccepted ⟨2526, 1, 3465, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2526, 1, 3465, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0452 : accepted blocks[452]! = true :=
(congrArg accepted (show blocks[452]! = ⟨2526, 1, 3465, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2526, 1, 3465, .unchanged⟩).trans block_0452_decision)

#print axioms block_0452_decision
#print axioms block_0452

theorem block_0453_decision : searchedAccepted ⟨2527, 4, 3466, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2527, 4, 3466, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0453 : accepted blocks[453]! = true :=
(congrArg accepted (show blocks[453]! = ⟨2527, 4, 3466, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2527, 4, 3466, .deleteJump⟩).trans block_0453_decision)

#print axioms block_0453_decision
#print axioms block_0453

theorem block_0454_decision : searchedAccepted ⟨2531, 1, 3469, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2531, 1, 3469, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0454 : accepted blocks[454]! = true :=
(congrArg accepted (show blocks[454]! = ⟨2531, 1, 3469, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2531, 1, 3469, .deleteJump⟩).trans block_0454_decision)

#print axioms block_0454_decision
#print axioms block_0454

theorem block_0455_decision : searchedAccepted ⟨2532, 10, 3469, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2532, 10, 3469, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0455 : accepted blocks[455]! = true :=
(congrArg accepted (show blocks[455]! = ⟨2532, 10, 3469, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2532, 10, 3469, .unchanged⟩).trans block_0455_decision)

#print axioms block_0455_decision
#print axioms block_0455

theorem block_0456_decision : searchedAccepted ⟨2542, 6, 3479, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2542, 6, 3479, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0456 : accepted blocks[456]! = true :=
(congrArg accepted (show blocks[456]! = ⟨2542, 6, 3479, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2542, 6, 3479, .unchanged⟩).trans block_0456_decision)

#print axioms block_0456_decision
#print axioms block_0456

theorem block_0457_decision : searchedAccepted ⟨2548, 1, 3485, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2548, 1, 3485, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0457 : accepted blocks[457]! = true :=
(congrArg accepted (show blocks[457]! = ⟨2548, 1, 3485, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2548, 1, 3485, .deleteJump⟩).trans block_0457_decision)

#print axioms block_0457_decision
#print axioms block_0457

theorem block_0458_decision : searchedAccepted ⟨2549, 4, 3485, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2549, 4, 3485, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0458 : accepted blocks[458]! = true :=
(congrArg accepted (show blocks[458]! = ⟨2549, 4, 3485, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2549, 4, 3485, .unchanged⟩).trans block_0458_decision)

#print axioms block_0458_decision
#print axioms block_0458

theorem block_0459_decision : searchedAccepted ⟨2553, 4, 3489, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2553, 4, 3489, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0459 : accepted blocks[459]! = true :=
(congrArg accepted (show blocks[459]! = ⟨2553, 4, 3489, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2553, 4, 3489, .deleteJump⟩).trans block_0459_decision)

#print axioms block_0459_decision
#print axioms block_0459

theorem block_0460_decision : searchedAccepted ⟨2557, 1, 3492, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2557, 1, 3492, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0460 : accepted blocks[460]! = true :=
(congrArg accepted (show blocks[460]! = ⟨2557, 1, 3492, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2557, 1, 3492, .unchanged⟩).trans block_0460_decision)

#print axioms block_0460_decision
#print axioms block_0460

theorem block_0461_decision : searchedAccepted ⟨2558, 3, 3493, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2558, 3, 3493, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0461 : accepted blocks[461]! = true :=
(congrArg accepted (show blocks[461]! = ⟨2558, 3, 3493, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2558, 3, 3493, .unchanged⟩).trans block_0461_decision)

#print axioms block_0461_decision
#print axioms block_0461

theorem block_0462_decision : searchedAccepted ⟨2561, 19, 3496, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2561, 19, 3496, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0462 : accepted blocks[462]! = true :=
(congrArg accepted (show blocks[462]! = ⟨2561, 19, 3496, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2561, 19, 3496, .unchanged⟩).trans block_0462_decision)

#print axioms block_0462_decision
#print axioms block_0462

theorem block_0463_decision : searchedAccepted ⟨2580, 21, 3515, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2580, 21, 3515, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0463 : accepted blocks[463]! = true :=
(congrArg accepted (show blocks[463]! = ⟨2580, 21, 3515, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2580, 21, 3515, .unchanged⟩).trans block_0463_decision)

#print axioms block_0463_decision
#print axioms block_0463

theorem block_0464_decision : searchedAccepted ⟨2601, 3, 3536, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2601, 3, 3536, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0464 : accepted blocks[464]! = true :=
(congrArg accepted (show blocks[464]! = ⟨2601, 3, 3536, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2601, 3, 3536, .unchanged⟩).trans block_0464_decision)

#print axioms block_0464_decision
#print axioms block_0464

theorem block_0465_decision : searchedAccepted ⟨2604, 1, 3539, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2604, 1, 3539, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0465 : accepted blocks[465]! = true :=
(congrArg accepted (show blocks[465]! = ⟨2604, 1, 3539, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2604, 1, 3539, .deleteJump⟩).trans block_0465_decision)

#print axioms block_0465_decision
#print axioms block_0465

theorem block_0466_decision : searchedAccepted ⟨2605, 3, 3539, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2605, 3, 3539, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0466 : accepted blocks[466]! = true :=
(congrArg accepted (show blocks[466]! = ⟨2605, 3, 3539, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2605, 3, 3539, .unchanged⟩).trans block_0466_decision)

#print axioms block_0466_decision
#print axioms block_0466

theorem block_0467_decision : searchedAccepted ⟨2608, 1, 3542, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2608, 1, 3542, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0467 : accepted blocks[467]! = true :=
(congrArg accepted (show blocks[467]! = ⟨2608, 1, 3542, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2608, 1, 3542, .deleteJump⟩).trans block_0467_decision)

#print axioms block_0467_decision
#print axioms block_0467

theorem block_0468_decision : searchedAccepted ⟨2609, 6, 3542, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2609, 6, 3542, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0468 : accepted blocks[468]! = true :=
(congrArg accepted (show blocks[468]! = ⟨2609, 6, 3542, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2609, 6, 3542, .deleteJump⟩).trans block_0468_decision)

#print axioms block_0468_decision
#print axioms block_0468

theorem block_0469_decision : searchedAccepted ⟨2615, 2, 3547, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2615, 2, 3547, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0469 : accepted blocks[469]! = true :=
(congrArg accepted (show blocks[469]! = ⟨2615, 2, 3547, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2615, 2, 3547, .unchanged⟩).trans block_0469_decision)

#print axioms block_0469_decision
#print axioms block_0469

theorem block_0470_decision : searchedAccepted ⟨2617, 27, 1297, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2617, 27, 1297, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0470 : accepted blocks[470]! = true :=
(congrArg accepted (show blocks[470]! = ⟨2617, 27, 1297, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2617, 27, 1297, .deleteJump⟩).trans block_0470_decision)

#print axioms block_0470_decision
#print axioms block_0470

theorem block_0471_decision : searchedAccepted ⟨2644, 2, 1323, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2644, 2, 1323, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0471 : accepted blocks[471]! = true :=
(congrArg accepted (show blocks[471]! = ⟨2644, 2, 1323, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2644, 2, 1323, .unchanged⟩).trans block_0471_decision)

#print axioms block_0471_decision
#print axioms block_0471

theorem block_0472_decision : searchedAccepted ⟨2646, 30, 1547, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2646, 30, 1547, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0472 : accepted blocks[472]! = true :=
(congrArg accepted (show blocks[472]! = ⟨2646, 30, 1547, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2646, 30, 1547, .unchanged⟩).trans block_0472_decision)

#print axioms block_0472_decision
#print axioms block_0472

theorem block_0473_decision : searchedAccepted ⟨2676, 13, 1577, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2676, 13, 1577, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0473 : accepted blocks[473]! = true :=
(congrArg accepted (show blocks[473]! = ⟨2676, 13, 1577, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨2676, 13, 1577, .insertJump⟩).trans block_0473_decision)

#print axioms block_0473_decision
#print axioms block_0473

theorem block_0474_decision : searchedAccepted ⟨2689, 5, 667, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2689, 5, 667, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0474 : accepted blocks[474]! = true :=
(congrArg accepted (show blocks[474]! = ⟨2689, 5, 667, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2689, 5, 667, .unchanged⟩).trans block_0474_decision)

#print axioms block_0474_decision
#print axioms block_0474

theorem block_0475_decision : searchedAccepted ⟨2694, 7, 672, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2694, 7, 672, .complement⟩).symm.trans (by decide +kernel)

theorem block_0475 : accepted blocks[475]! = true :=
(congrArg accepted (show blocks[475]! = ⟨2694, 7, 672, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2694, 7, 672, .complement⟩).trans block_0475_decision)

#print axioms block_0475_decision
#print axioms block_0475

theorem block_0476_decision : searchedAccepted ⟨2701, 3, 2330, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2701, 3, 2330, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0476 : accepted blocks[476]! = true :=
(congrArg accepted (show blocks[476]! = ⟨2701, 3, 2330, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2701, 3, 2330, .unchanged⟩).trans block_0476_decision)

#print axioms block_0476_decision
#print axioms block_0476

theorem block_0477_decision : searchedAccepted ⟨2704, 1, 3549, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2704, 1, 3549, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0477 : accepted blocks[477]! = true :=
(congrArg accepted (show blocks[477]! = ⟨2704, 1, 3549, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2704, 1, 3549, .unchanged⟩).trans block_0477_decision)

#print axioms block_0477_decision
#print axioms block_0477

theorem block_0478_decision : searchedAccepted ⟨2705, 13, 679, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2705, 13, 679, .complement⟩).symm.trans (by decide +kernel)

theorem block_0478 : accepted blocks[478]! = true :=
(congrArg accepted (show blocks[478]! = ⟨2705, 13, 679, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2705, 13, 679, .complement⟩).trans block_0478_decision)

#print axioms block_0478_decision
#print axioms block_0478

theorem block_0479_decision : searchedAccepted ⟨2718, 3, 658, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2718, 3, 658, .complement⟩).symm.trans (by decide +kernel)

theorem block_0479 : accepted blocks[479]! = true :=
(congrArg accepted (show blocks[479]! = ⟨2718, 3, 658, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2718, 3, 658, .complement⟩).trans block_0479_decision)

#print axioms block_0479_decision
#print axioms block_0479

theorem group_14 : checkedRange 448 32 :=
  (range_cons (start := 448) (count := 31) block_0448 (range_cons (start := 449) (count := 30) block_0449 (range_cons (start := 450) (count := 29) block_0450 (range_cons (start := 451) (count := 28) block_0451 (range_cons (start := 452) (count := 27) block_0452 (range_cons (start := 453) (count := 26) block_0453 (range_cons (start := 454) (count := 25) block_0454 (range_cons (start := 455) (count := 24) block_0455 (range_cons (start := 456) (count := 23) block_0456 (range_cons (start := 457) (count := 22) block_0457 (range_cons (start := 458) (count := 21) block_0458 (range_cons (start := 459) (count := 20) block_0459 (range_cons (start := 460) (count := 19) block_0460 (range_cons (start := 461) (count := 18) block_0461 (range_cons (start := 462) (count := 17) block_0462 (range_cons (start := 463) (count := 16) block_0463 (range_cons (start := 464) (count := 15) block_0464 (range_cons (start := 465) (count := 14) block_0465 (range_cons (start := 466) (count := 13) block_0466 (range_cons (start := 467) (count := 12) block_0467 (range_cons (start := 468) (count := 11) block_0468 (range_cons (start := 469) (count := 10) block_0469 (range_cons (start := 470) (count := 9) block_0470 (range_cons (start := 471) (count := 8) block_0471 (range_cons (start := 472) (count := 7) block_0472 (range_cons (start := 473) (count := 6) block_0473 (range_cons (start := 474) (count := 5) block_0474 (range_cons (start := 475) (count := 4) block_0475 (range_cons (start := 476) (count := 3) block_0476 (range_cons (start := 477) (count := 2) block_0477 (range_cons (start := 478) (count := 1) block_0478 (range_cons (start := 479) (count := 0) block_0479 (range_nil 480)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
