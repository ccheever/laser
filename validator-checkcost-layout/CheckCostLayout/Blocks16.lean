import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0512_decision : searchedAccepted ⟨2954, 1, 3557, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2954, 1, 3557, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0512 : accepted blocks[512]! = true :=
(congrArg accepted (show blocks[512]! = ⟨2954, 1, 3557, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2954, 1, 3557, .unchanged⟩).trans block_0512_decision)

#print axioms block_0512_decision
#print axioms block_0512

theorem block_0513_decision : searchedAccepted ⟨2955, 1, 1982, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2955, 1, 1982, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0513 : accepted blocks[513]! = true :=
(congrArg accepted (show blocks[513]! = ⟨2955, 1, 1982, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2955, 1, 1982, .unchanged⟩).trans block_0513_decision)

#print axioms block_0513_decision
#print axioms block_0513

theorem block_0514_decision : searchedAccepted ⟨2956, 3, 665, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2956, 3, 665, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0514 : accepted blocks[514]! = true :=
(congrArg accepted (show blocks[514]! = ⟨2956, 3, 665, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2956, 3, 665, .deleteJump⟩).trans block_0514_decision)

#print axioms block_0514_decision
#print axioms block_0514

theorem block_0515_decision : searchedAccepted ⟨2959, 4, 3558, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2959, 4, 3558, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0515 : accepted blocks[515]! = true :=
(congrArg accepted (show blocks[515]! = ⟨2959, 4, 3558, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2959, 4, 3558, .unchanged⟩).trans block_0515_decision)

#print axioms block_0515_decision
#print axioms block_0515

theorem block_0516_decision : searchedAccepted ⟨2963, 2, 1393, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2963, 2, 1393, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0516 : accepted blocks[516]! = true :=
(congrArg accepted (show blocks[516]! = ⟨2963, 2, 1393, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2963, 2, 1393, .unchanged⟩).trans block_0516_decision)

#print axioms block_0516_decision
#print axioms block_0516

theorem block_0517_decision : searchedAccepted ⟨2965, 7, 3562, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2965, 7, 3562, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0517 : accepted blocks[517]! = true :=
(congrArg accepted (show blocks[517]! = ⟨2965, 7, 3562, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2965, 7, 3562, .unchanged⟩).trans block_0517_decision)

#print axioms block_0517_decision
#print axioms block_0517

theorem block_0518_decision : searchedAccepted ⟨2972, 5, 3569, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2972, 5, 3569, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0518 : accepted blocks[518]! = true :=
(congrArg accepted (show blocks[518]! = ⟨2972, 5, 3569, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2972, 5, 3569, .deleteJump⟩).trans block_0518_decision)

#print axioms block_0518_decision
#print axioms block_0518

theorem block_0519_decision : searchedAccepted ⟨2977, 3, 3573, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2977, 3, 3573, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0519 : accepted blocks[519]! = true :=
(congrArg accepted (show blocks[519]! = ⟨2977, 3, 3573, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2977, 3, 3573, .unchanged⟩).trans block_0519_decision)

#print axioms block_0519_decision
#print axioms block_0519

theorem block_0520_decision : searchedAccepted ⟨2980, 1, 3576, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2980, 1, 3576, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0520 : accepted blocks[520]! = true :=
(congrArg accepted (show blocks[520]! = ⟨2980, 1, 3576, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2980, 1, 3576, .unchanged⟩).trans block_0520_decision)

#print axioms block_0520_decision
#print axioms block_0520

theorem block_0521_decision : searchedAccepted ⟨2981, 7, 3577, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2981, 7, 3577, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0521 : accepted blocks[521]! = true :=
(congrArg accepted (show blocks[521]! = ⟨2981, 7, 3577, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2981, 7, 3577, .unchanged⟩).trans block_0521_decision)

#print axioms block_0521_decision
#print axioms block_0521

theorem block_0522_decision : searchedAccepted ⟨2988, 6, 3584, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2988, 6, 3584, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0522 : accepted blocks[522]! = true :=
(congrArg accepted (show blocks[522]! = ⟨2988, 6, 3584, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2988, 6, 3584, .deleteJump⟩).trans block_0522_decision)

#print axioms block_0522_decision
#print axioms block_0522

theorem block_0523_decision : searchedAccepted ⟨2994, 1, 3589, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2994, 1, 3589, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0523 : accepted blocks[523]! = true :=
(congrArg accepted (show blocks[523]! = ⟨2994, 1, 3589, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2994, 1, 3589, .unchanged⟩).trans block_0523_decision)

#print axioms block_0523_decision
#print axioms block_0523

theorem block_0524_decision : searchedAccepted ⟨2995, 3, 3590, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2995, 3, 3590, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0524 : accepted blocks[524]! = true :=
(congrArg accepted (show blocks[524]! = ⟨2995, 3, 3590, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2995, 3, 3590, .unchanged⟩).trans block_0524_decision)

#print axioms block_0524_decision
#print axioms block_0524

theorem block_0525_decision : searchedAccepted ⟨2998, 1, 3593, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2998, 1, 3593, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0525 : accepted blocks[525]! = true :=
(congrArg accepted (show blocks[525]! = ⟨2998, 1, 3593, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2998, 1, 3593, .unchanged⟩).trans block_0525_decision)

#print axioms block_0525_decision
#print axioms block_0525

theorem block_0526_decision : searchedAccepted ⟨2999, 5, 3594, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2999, 5, 3594, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0526 : accepted blocks[526]! = true :=
(congrArg accepted (show blocks[526]! = ⟨2999, 5, 3594, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2999, 5, 3594, .unchanged⟩).trans block_0526_decision)

#print axioms block_0526_decision
#print axioms block_0526

theorem block_0527_decision : searchedAccepted ⟨3004, 5, 3599, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3004, 5, 3599, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0527 : accepted blocks[527]! = true :=
(congrArg accepted (show blocks[527]! = ⟨3004, 5, 3599, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3004, 5, 3599, .deleteJump⟩).trans block_0527_decision)

#print axioms block_0527_decision
#print axioms block_0527

theorem block_0528_decision : searchedAccepted ⟨3009, 1, 3603, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3009, 1, 3603, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0528 : accepted blocks[528]! = true :=
(congrArg accepted (show blocks[528]! = ⟨3009, 1, 3603, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3009, 1, 3603, .unchanged⟩).trans block_0528_decision)

#print axioms block_0528_decision
#print axioms block_0528

theorem block_0529_decision : searchedAccepted ⟨3010, 3, 3604, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3010, 3, 3604, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0529 : accepted blocks[529]! = true :=
(congrArg accepted (show blocks[529]! = ⟨3010, 3, 3604, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3010, 3, 3604, .deleteJump⟩).trans block_0529_decision)

#print axioms block_0529_decision
#print axioms block_0529

theorem block_0530_decision : searchedAccepted ⟨3013, 2, 3606, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3013, 2, 3606, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0530 : accepted blocks[530]! = true :=
(congrArg accepted (show blocks[530]! = ⟨3013, 2, 3606, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3013, 2, 3606, .unchanged⟩).trans block_0530_decision)

#print axioms block_0530_decision
#print axioms block_0530

theorem block_0531_decision : searchedAccepted ⟨3015, 5, 3608, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3015, 5, 3608, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0531 : accepted blocks[531]! = true :=
(congrArg accepted (show blocks[531]! = ⟨3015, 5, 3608, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3015, 5, 3608, .unchanged⟩).trans block_0531_decision)

#print axioms block_0531_decision
#print axioms block_0531

theorem block_0532_decision : searchedAccepted ⟨3020, 3, 3613, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3020, 3, 3613, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0532 : accepted blocks[532]! = true :=
(congrArg accepted (show blocks[532]! = ⟨3020, 3, 3613, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3020, 3, 3613, .unchanged⟩).trans block_0532_decision)

#print axioms block_0532_decision
#print axioms block_0532

theorem block_0533_decision : searchedAccepted ⟨3023, 3, 3616, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3023, 3, 3616, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0533 : accepted blocks[533]! = true :=
(congrArg accepted (show blocks[533]! = ⟨3023, 3, 3616, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3023, 3, 3616, .unchanged⟩).trans block_0533_decision)

#print axioms block_0533_decision
#print axioms block_0533

theorem block_0534_decision : searchedAccepted ⟨3026, 1, 3619, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3026, 1, 3619, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0534 : accepted blocks[534]! = true :=
(congrArg accepted (show blocks[534]! = ⟨3026, 1, 3619, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3026, 1, 3619, .deleteJump⟩).trans block_0534_decision)

#print axioms block_0534_decision
#print axioms block_0534

theorem block_0535_decision : searchedAccepted ⟨3027, 4, 3619, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3027, 4, 3619, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0535 : accepted blocks[535]! = true :=
(congrArg accepted (show blocks[535]! = ⟨3027, 4, 3619, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3027, 4, 3619, .unchanged⟩).trans block_0535_decision)

#print axioms block_0535_decision
#print axioms block_0535

theorem block_0536_decision : searchedAccepted ⟨3031, 3, 3623, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3031, 3, 3623, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0536 : accepted blocks[536]! = true :=
(congrArg accepted (show blocks[536]! = ⟨3031, 3, 3623, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3031, 3, 3623, .unchanged⟩).trans block_0536_decision)

#print axioms block_0536_decision
#print axioms block_0536

theorem block_0537_decision : searchedAccepted ⟨3034, 1, 3626, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3034, 1, 3626, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0537 : accepted blocks[537]! = true :=
(congrArg accepted (show blocks[537]! = ⟨3034, 1, 3626, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3034, 1, 3626, .deleteJump⟩).trans block_0537_decision)

#print axioms block_0537_decision
#print axioms block_0537

theorem block_0538_decision : searchedAccepted ⟨3035, 5, 3626, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3035, 5, 3626, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0538 : accepted blocks[538]! = true :=
(congrArg accepted (show blocks[538]! = ⟨3035, 5, 3626, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3035, 5, 3626, .unchanged⟩).trans block_0538_decision)

#print axioms block_0538_decision
#print axioms block_0538

theorem block_0539_decision : searchedAccepted ⟨3040, 3, 3631, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3040, 3, 3631, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0539 : accepted blocks[539]! = true :=
(congrArg accepted (show blocks[539]! = ⟨3040, 3, 3631, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3040, 3, 3631, .unchanged⟩).trans block_0539_decision)

#print axioms block_0539_decision
#print axioms block_0539

theorem block_0540_decision : searchedAccepted ⟨3043, 1, 3634, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3043, 1, 3634, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0540 : accepted blocks[540]! = true :=
(congrArg accepted (show blocks[540]! = ⟨3043, 1, 3634, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3043, 1, 3634, .deleteJump⟩).trans block_0540_decision)

#print axioms block_0540_decision
#print axioms block_0540

theorem block_0541_decision : searchedAccepted ⟨3044, 5, 3634, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3044, 5, 3634, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0541 : accepted blocks[541]! = true :=
(congrArg accepted (show blocks[541]! = ⟨3044, 5, 3634, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3044, 5, 3634, .unchanged⟩).trans block_0541_decision)

#print axioms block_0541_decision
#print axioms block_0541

theorem block_0542_decision : searchedAccepted ⟨3049, 3, 3639, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3049, 3, 3639, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0542 : accepted blocks[542]! = true :=
(congrArg accepted (show blocks[542]! = ⟨3049, 3, 3639, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3049, 3, 3639, .unchanged⟩).trans block_0542_decision)

#print axioms block_0542_decision
#print axioms block_0542

theorem block_0543_decision : searchedAccepted ⟨3052, 1, 3642, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3052, 1, 3642, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0543 : accepted blocks[543]! = true :=
(congrArg accepted (show blocks[543]! = ⟨3052, 1, 3642, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3052, 1, 3642, .deleteJump⟩).trans block_0543_decision)

#print axioms block_0543_decision
#print axioms block_0543

theorem group_16 : checkedRange 512 32 :=
  (range_cons (start := 512) (count := 31) block_0512 (range_cons (start := 513) (count := 30) block_0513 (range_cons (start := 514) (count := 29) block_0514 (range_cons (start := 515) (count := 28) block_0515 (range_cons (start := 516) (count := 27) block_0516 (range_cons (start := 517) (count := 26) block_0517 (range_cons (start := 518) (count := 25) block_0518 (range_cons (start := 519) (count := 24) block_0519 (range_cons (start := 520) (count := 23) block_0520 (range_cons (start := 521) (count := 22) block_0521 (range_cons (start := 522) (count := 21) block_0522 (range_cons (start := 523) (count := 20) block_0523 (range_cons (start := 524) (count := 19) block_0524 (range_cons (start := 525) (count := 18) block_0525 (range_cons (start := 526) (count := 17) block_0526 (range_cons (start := 527) (count := 16) block_0527 (range_cons (start := 528) (count := 15) block_0528 (range_cons (start := 529) (count := 14) block_0529 (range_cons (start := 530) (count := 13) block_0530 (range_cons (start := 531) (count := 12) block_0531 (range_cons (start := 532) (count := 11) block_0532 (range_cons (start := 533) (count := 10) block_0533 (range_cons (start := 534) (count := 9) block_0534 (range_cons (start := 535) (count := 8) block_0535 (range_cons (start := 536) (count := 7) block_0536 (range_cons (start := 537) (count := 6) block_0537 (range_cons (start := 538) (count := 5) block_0538 (range_cons (start := 539) (count := 4) block_0539 (range_cons (start := 540) (count := 3) block_0540 (range_cons (start := 541) (count := 2) block_0541 (range_cons (start := 542) (count := 1) block_0542 (range_cons (start := 543) (count := 0) block_0543 (range_nil 544)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
