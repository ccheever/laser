import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0480_decision : searchedAccepted ⟨2721, 5, 1383, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2721, 5, 1383, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0480 : accepted blocks[480]! = true :=
(congrArg accepted (show blocks[480]! = ⟨2721, 5, 1383, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2721, 5, 1383, .unchanged⟩).trans block_0480_decision)

#print axioms block_0480_decision
#print axioms block_0480

theorem block_0481_decision : searchedAccepted ⟨2726, 6, 1388, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2726, 6, 1388, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0481 : accepted blocks[481]! = true :=
(congrArg accepted (show blocks[481]! = ⟨2726, 6, 1388, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2726, 6, 1388, .deleteJump⟩).trans block_0481_decision)

#print axioms block_0481_decision
#print axioms block_0481

theorem block_0482_decision : searchedAccepted ⟨2732, 1, 3550, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2732, 1, 3550, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0482 : accepted blocks[482]! = true :=
(congrArg accepted (show blocks[482]! = ⟨2732, 1, 3550, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2732, 1, 3550, .unchanged⟩).trans block_0482_decision)

#print axioms block_0482_decision
#print axioms block_0482

theorem block_0483_decision : searchedAccepted ⟨2733, 1, 2210, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2733, 1, 2210, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0483 : accepted blocks[483]! = true :=
(congrArg accepted (show blocks[483]! = ⟨2733, 1, 2210, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2733, 1, 2210, .unchanged⟩).trans block_0483_decision)

#print axioms block_0483_decision
#print axioms block_0483

theorem block_0484_decision : searchedAccepted ⟨2734, 3, 661, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2734, 3, 661, .complement⟩).symm.trans (by decide +kernel)

theorem block_0484 : accepted blocks[484]! = true :=
(congrArg accepted (show blocks[484]! = ⟨2734, 3, 661, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2734, 3, 661, .complement⟩).trans block_0484_decision)

#print axioms block_0484_decision
#print axioms block_0484

theorem block_0485_decision : searchedAccepted ⟨2737, 26, 1449, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2737, 26, 1449, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0485 : accepted blocks[485]! = true :=
(congrArg accepted (show blocks[485]! = ⟨2737, 26, 1449, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2737, 26, 1449, .unchanged⟩).trans block_0485_decision)

#print axioms block_0485_decision
#print axioms block_0485

theorem block_0486_decision : searchedAccepted ⟨2763, 20, 1475, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2763, 20, 1475, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0486 : accepted blocks[486]! = true :=
(congrArg accepted (show blocks[486]! = ⟨2763, 20, 1475, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2763, 20, 1475, .unchanged⟩).trans block_0486_decision)

#print axioms block_0486_decision
#print axioms block_0486

theorem block_0487_decision : searchedAccepted ⟨2783, 1, 664, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2783, 1, 664, .complement⟩).symm.trans (by decide +kernel)

theorem block_0487 : accepted blocks[487]! = true :=
(congrArg accepted (show blocks[487]! = ⟨2783, 1, 664, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2783, 1, 664, .complement⟩).trans block_0487_decision)

#print axioms block_0487_decision
#print axioms block_0487

theorem block_0488_decision : searchedAccepted ⟨2784, 29, 1495, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2784, 29, 1495, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0488 : accepted blocks[488]! = true :=
(congrArg accepted (show blocks[488]! = ⟨2784, 29, 1495, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2784, 29, 1495, .unchanged⟩).trans block_0488_decision)

#print axioms block_0488_decision
#print axioms block_0488

theorem block_0489_decision : searchedAccepted ⟨2813, 17, 1524, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2813, 17, 1524, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0489 : accepted blocks[489]! = true :=
(congrArg accepted (show blocks[489]! = ⟨2813, 17, 1524, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2813, 17, 1524, .unchanged⟩).trans block_0489_decision)

#print axioms block_0489_decision
#print axioms block_0489

theorem block_0490_decision : searchedAccepted ⟨2830, 1, 665, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2830, 1, 665, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0490 : accepted blocks[490]! = true :=
(congrArg accepted (show blocks[490]! = ⟨2830, 1, 665, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2830, 1, 665, .deleteJump⟩).trans block_0490_decision)

#print axioms block_0490_decision
#print axioms block_0490

theorem block_0491_decision : searchedAccepted ⟨2831, 3, 692, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2831, 3, 692, .complement⟩).symm.trans (by decide +kernel)

theorem block_0491 : accepted blocks[491]! = true :=
(congrArg accepted (show blocks[491]! = ⟨2831, 3, 692, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2831, 3, 692, .complement⟩).trans block_0491_decision)

#print axioms block_0491_decision
#print axioms block_0491

theorem block_0492_decision : searchedAccepted ⟨2834, 13, 2333, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2834, 13, 2333, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0492 : accepted blocks[492]! = true :=
(congrArg accepted (show blocks[492]! = ⟨2834, 13, 2333, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2834, 13, 2333, .unchanged⟩).trans block_0492_decision)

#print axioms block_0492_decision
#print axioms block_0492

theorem block_0493_decision : searchedAccepted ⟨2847, 3, 695, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2847, 3, 695, .complement⟩).symm.trans (by decide +kernel)

theorem block_0493 : accepted blocks[493]! = true :=
(congrArg accepted (show blocks[493]! = ⟨2847, 3, 695, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2847, 3, 695, .complement⟩).trans block_0493_decision)

#print axioms block_0493_decision
#print axioms block_0493

theorem block_0494_decision : searchedAccepted ⟨2850, 3, 1325, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2850, 3, 1325, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0494 : accepted blocks[494]! = true :=
(congrArg accepted (show blocks[494]! = ⟨2850, 3, 1325, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2850, 3, 1325, .unchanged⟩).trans block_0494_decision)

#print axioms block_0494_decision
#print axioms block_0494

theorem block_0495_decision : searchedAccepted ⟨2853, 3, 1328, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2853, 3, 1328, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0495 : accepted blocks[495]! = true :=
(congrArg accepted (show blocks[495]! = ⟨2853, 3, 1328, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2853, 3, 1328, .deleteJump⟩).trans block_0495_decision)

#print axioms block_0495_decision
#print axioms block_0495

theorem block_0496_decision : searchedAccepted ⟨2856, 12, 2346, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2856, 12, 2346, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0496 : accepted blocks[496]! = true :=
(congrArg accepted (show blocks[496]! = ⟨2856, 12, 2346, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨2856, 12, 2346, .insertJump⟩).trans block_0496_decision)

#print axioms block_0496_decision
#print axioms block_0496

theorem block_0497_decision : searchedAccepted ⟨2868, 1, 1330, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2868, 1, 1330, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0497 : accepted blocks[497]! = true :=
(congrArg accepted (show blocks[497]! = ⟨2868, 1, 1330, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2868, 1, 1330, .unchanged⟩).trans block_0497_decision)

#print axioms block_0497_decision
#print axioms block_0497

theorem block_0498_decision : searchedAccepted ⟨2869, 3, 698, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2869, 3, 698, .complement⟩).symm.trans (by decide +kernel)

theorem block_0498 : accepted blocks[498]! = true :=
(congrArg accepted (show blocks[498]! = ⟨2869, 3, 698, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2869, 3, 698, .complement⟩).trans block_0498_decision)

#print axioms block_0498_decision
#print axioms block_0498

theorem block_0499_decision : searchedAccepted ⟨2872, 29, 2075, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2872, 29, 2075, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0499 : accepted blocks[499]! = true :=
(congrArg accepted (show blocks[499]! = ⟨2872, 29, 2075, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2872, 29, 2075, .unchanged⟩).trans block_0499_decision)

#print axioms block_0499_decision
#print axioms block_0499

theorem block_0500_decision : searchedAccepted ⟨2901, 15, 2104, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2901, 15, 2104, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0500 : accepted blocks[500]! = true :=
(congrArg accepted (show blocks[500]! = ⟨2901, 15, 2104, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2901, 15, 2104, .unchanged⟩).trans block_0500_decision)

#print axioms block_0500_decision
#print axioms block_0500

theorem block_0501_decision : searchedAccepted ⟨2916, 3, 701, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2916, 3, 701, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0501 : accepted blocks[501]! = true :=
(congrArg accepted (show blocks[501]! = ⟨2916, 3, 701, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2916, 3, 701, .unchanged⟩).trans block_0501_decision)

#print axioms block_0501_decision
#print axioms block_0501

theorem block_0502_decision : searchedAccepted ⟨2919, 2, 704, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2919, 2, 704, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0502 : accepted blocks[502]! = true :=
(congrArg accepted (show blocks[502]! = ⟨2919, 2, 704, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2919, 2, 704, .unchanged⟩).trans block_0502_decision)

#print axioms block_0502_decision
#print axioms block_0502

theorem block_0503_decision : searchedAccepted ⟨2921, 5, 706, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2921, 5, 706, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0503 : accepted blocks[503]! = true :=
(congrArg accepted (show blocks[503]! = ⟨2921, 5, 706, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2921, 5, 706, .unchanged⟩).trans block_0503_decision)

#print axioms block_0503_decision
#print axioms block_0503

theorem block_0504_decision : searchedAccepted ⟨2926, 8, 711, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2926, 8, 711, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0504 : accepted blocks[504]! = true :=
(congrArg accepted (show blocks[504]! = ⟨2926, 8, 711, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨2926, 8, 711, .deleteJump⟩).trans block_0504_decision)

#print axioms block_0504_decision
#print axioms block_0504

theorem block_0505_decision : searchedAccepted ⟨2934, 1, 718, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2934, 1, 718, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0505 : accepted blocks[505]! = true :=
(congrArg accepted (show blocks[505]! = ⟨2934, 1, 718, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2934, 1, 718, .unchanged⟩).trans block_0505_decision)

#print axioms block_0505_decision
#print axioms block_0505

theorem block_0506_decision : searchedAccepted ⟨2935, 5, 719, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2935, 5, 719, .complement⟩).symm.trans (by decide +kernel)

theorem block_0506 : accepted blocks[506]! = true :=
(congrArg accepted (show blocks[506]! = ⟨2935, 5, 719, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2935, 5, 719, .complement⟩).trans block_0506_decision)

#print axioms block_0506_decision
#print axioms block_0506

theorem block_0507_decision : searchedAccepted ⟨2940, 2, 3551, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2940, 2, 3551, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0507 : accepted blocks[507]! = true :=
(congrArg accepted (show blocks[507]! = ⟨2940, 2, 3551, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2940, 2, 3551, .unchanged⟩).trans block_0507_decision)

#print axioms block_0507_decision
#print axioms block_0507

theorem block_0508_decision : searchedAccepted ⟨2942, 1, 724, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2942, 1, 724, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0508 : accepted blocks[508]! = true :=
(congrArg accepted (show blocks[508]! = ⟨2942, 1, 724, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2942, 1, 724, .unchanged⟩).trans block_0508_decision)

#print axioms block_0508_decision
#print axioms block_0508

theorem block_0509_decision : searchedAccepted ⟨2943, 2, 725, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2943, 2, 725, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0509 : accepted blocks[509]! = true :=
(congrArg accepted (show blocks[509]! = ⟨2943, 2, 725, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2943, 2, 725, .unchanged⟩).trans block_0509_decision)

#print axioms block_0509_decision
#print axioms block_0509

theorem block_0510_decision : searchedAccepted ⟨2945, 5, 1977, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2945, 5, 1977, .complement⟩).symm.trans (by decide +kernel)

theorem block_0510 : accepted blocks[510]! = true :=
(congrArg accepted (show blocks[510]! = ⟨2945, 5, 1977, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2945, 5, 1977, .complement⟩).trans block_0510_decision)

#print axioms block_0510_decision
#print axioms block_0510

theorem block_0511_decision : searchedAccepted ⟨2950, 4, 3553, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨2950, 4, 3553, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0511 : accepted blocks[511]! = true :=
(congrArg accepted (show blocks[511]! = ⟨2950, 4, 3553, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨2950, 4, 3553, .unchanged⟩).trans block_0511_decision)

#print axioms block_0511_decision
#print axioms block_0511

theorem group_15 : checkedRange 480 32 :=
  (range_cons (start := 480) (count := 31) block_0480 (range_cons (start := 481) (count := 30) block_0481 (range_cons (start := 482) (count := 29) block_0482 (range_cons (start := 483) (count := 28) block_0483 (range_cons (start := 484) (count := 27) block_0484 (range_cons (start := 485) (count := 26) block_0485 (range_cons (start := 486) (count := 25) block_0486 (range_cons (start := 487) (count := 24) block_0487 (range_cons (start := 488) (count := 23) block_0488 (range_cons (start := 489) (count := 22) block_0489 (range_cons (start := 490) (count := 21) block_0490 (range_cons (start := 491) (count := 20) block_0491 (range_cons (start := 492) (count := 19) block_0492 (range_cons (start := 493) (count := 18) block_0493 (range_cons (start := 494) (count := 17) block_0494 (range_cons (start := 495) (count := 16) block_0495 (range_cons (start := 496) (count := 15) block_0496 (range_cons (start := 497) (count := 14) block_0497 (range_cons (start := 498) (count := 13) block_0498 (range_cons (start := 499) (count := 12) block_0499 (range_cons (start := 500) (count := 11) block_0500 (range_cons (start := 501) (count := 10) block_0501 (range_cons (start := 502) (count := 9) block_0502 (range_cons (start := 503) (count := 8) block_0503 (range_cons (start := 504) (count := 7) block_0504 (range_cons (start := 505) (count := 6) block_0505 (range_cons (start := 506) (count := 5) block_0506 (range_cons (start := 507) (count := 4) block_0507 (range_cons (start := 508) (count := 3) block_0508 (range_cons (start := 509) (count := 2) block_0509 (range_cons (start := 510) (count := 1) block_0510 (range_cons (start := 511) (count := 0) block_0511 (range_nil 512)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
