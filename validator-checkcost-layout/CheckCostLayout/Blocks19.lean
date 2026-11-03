import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0608_decision : searchedAccepted ⟨3218, 5, 189, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3218, 5, 189, .complement⟩).symm.trans (by decide +kernel)

theorem block_0608 : accepted blocks[608]! = true :=
(congrArg accepted (show blocks[608]! = ⟨3218, 5, 189, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3218, 5, 189, .complement⟩).trans block_0608_decision)

#print axioms block_0608_decision
#print axioms block_0608

theorem block_0609_decision : searchedAccepted ⟨3223, 25, 1930, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3223, 25, 1930, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0609 : accepted blocks[609]! = true :=
(congrArg accepted (show blocks[609]! = ⟨3223, 25, 1930, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3223, 25, 1930, .unchanged⟩).trans block_0609_decision)

#print axioms block_0609_decision
#print axioms block_0609

theorem block_0610_decision : searchedAccepted ⟨3248, 22, 1955, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3248, 22, 1955, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0610 : accepted blocks[610]! = true :=
(congrArg accepted (show blocks[610]! = ⟨3248, 22, 1955, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3248, 22, 1955, .unchanged⟩).trans block_0610_decision)

#print axioms block_0610_decision
#print axioms block_0610

theorem block_0611_decision : searchedAccepted ⟨3270, 1, 194, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3270, 1, 194, .complement⟩).symm.trans (by decide +kernel)

theorem block_0611 : accepted blocks[611]! = true :=
(congrArg accepted (show blocks[611]! = ⟨3270, 1, 194, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3270, 1, 194, .complement⟩).trans block_0611_decision)

#print axioms block_0611_decision
#print axioms block_0611

theorem block_0612_decision : searchedAccepted ⟨3271, 1, 988, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3271, 1, 988, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0612 : accepted blocks[612]! = true :=
(congrArg accepted (show blocks[612]! = ⟨3271, 1, 988, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3271, 1, 988, .deleteJump⟩).trans block_0612_decision)

#print axioms block_0612_decision
#print axioms block_0612

theorem block_0613_decision : searchedAccepted ⟨3272, 1, 3781, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3272, 1, 3781, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0613 : accepted blocks[613]! = true :=
(congrArg accepted (show blocks[613]! = ⟨3272, 1, 3781, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3272, 1, 3781, .unchanged⟩).trans block_0613_decision)

#print axioms block_0613_decision
#print axioms block_0613

theorem block_0614_decision : searchedAccepted ⟨3273, 10, 195, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3273, 10, 195, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0614 : accepted blocks[614]! = true :=
(congrArg accepted (show blocks[614]! = ⟨3273, 10, 195, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3273, 10, 195, .unchanged⟩).trans block_0614_decision)

#print axioms block_0614_decision
#print axioms block_0614

theorem block_0615_decision : searchedAccepted ⟨3283, 2, 205, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3283, 2, 205, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0615 : accepted blocks[615]! = true :=
(congrArg accepted (show blocks[615]! = ⟨3283, 2, 205, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3283, 2, 205, .deleteJump⟩).trans block_0615_decision)

#print axioms block_0615_decision
#print axioms block_0615

theorem block_0616_decision : searchedAccepted ⟨3285, 1, 3782, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3285, 1, 3782, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0616 : accepted blocks[616]! = true :=
(congrArg accepted (show blocks[616]! = ⟨3285, 1, 3782, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨3285, 1, 3782, .insertJump⟩).trans block_0616_decision)

#print axioms block_0616_decision
#print axioms block_0616

theorem block_0617_decision : searchedAccepted ⟨3286, 1, 206, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3286, 1, 206, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0617 : accepted blocks[617]! = true :=
(congrArg accepted (show blocks[617]! = ⟨3286, 1, 206, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3286, 1, 206, .unchanged⟩).trans block_0617_decision)

#print axioms block_0617_decision
#print axioms block_0617

theorem block_0618_decision : searchedAccepted ⟨3287, 6, 207, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3287, 6, 207, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0618 : accepted blocks[618]! = true :=
(congrArg accepted (show blocks[618]! = ⟨3287, 6, 207, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3287, 6, 207, .deleteJump⟩).trans block_0618_decision)

#print axioms block_0618_decision
#print axioms block_0618

theorem block_0619_decision : searchedAccepted ⟨3293, 4, 212, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3293, 4, 212, .complement⟩).symm.trans (by decide +kernel)

theorem block_0619 : accepted blocks[619]! = true :=
(congrArg accepted (show blocks[619]! = ⟨3293, 4, 212, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3293, 4, 212, .complement⟩).trans block_0619_decision)

#print axioms block_0619_decision
#print axioms block_0619

theorem block_0620_decision : searchedAccepted ⟨3297, 25, 1739, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3297, 25, 1739, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0620 : accepted blocks[620]! = true :=
(congrArg accepted (show blocks[620]! = ⟨3297, 25, 1739, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3297, 25, 1739, .unchanged⟩).trans block_0620_decision)

#print axioms block_0620_decision
#print axioms block_0620

theorem block_0621_decision : searchedAccepted ⟨3322, 18, 1764, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3322, 18, 1764, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0621 : accepted blocks[621]! = true :=
(congrArg accepted (show blocks[621]! = ⟨3322, 18, 1764, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3322, 18, 1764, .unchanged⟩).trans block_0621_decision)

#print axioms block_0621_decision
#print axioms block_0621

theorem block_0622_decision : searchedAccepted ⟨3340, 1, 216, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3340, 1, 216, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0622 : accepted blocks[622]! = true :=
(congrArg accepted (show blocks[622]! = ⟨3340, 1, 216, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3340, 1, 216, .unchanged⟩).trans block_0622_decision)

#print axioms block_0622_decision
#print axioms block_0622

theorem block_0623_decision : searchedAccepted ⟨3341, 10, 217, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3341, 10, 217, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0623 : accepted blocks[623]! = true :=
(congrArg accepted (show blocks[623]! = ⟨3341, 10, 217, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3341, 10, 217, .unchanged⟩).trans block_0623_decision)

#print axioms block_0623_decision
#print axioms block_0623

theorem block_0624_decision : searchedAccepted ⟨3351, 2, 227, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3351, 2, 227, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0624 : accepted blocks[624]! = true :=
(congrArg accepted (show blocks[624]! = ⟨3351, 2, 227, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3351, 2, 227, .unchanged⟩).trans block_0624_decision)

#print axioms block_0624_decision
#print axioms block_0624

theorem block_0625_decision : searchedAccepted ⟨3353, 1, 229, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3353, 1, 229, .complement⟩).symm.trans (by decide +kernel)

theorem block_0625 : accepted blocks[625]! = true :=
(congrArg accepted (show blocks[625]! = ⟨3353, 1, 229, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3353, 1, 229, .complement⟩).trans block_0625_decision)

#print axioms block_0625_decision
#print axioms block_0625

theorem block_0626_decision : searchedAccepted ⟨3354, 2, 67, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3354, 2, 67, .complement⟩).symm.trans (by decide +kernel)

theorem block_0626 : accepted blocks[626]! = true :=
(congrArg accepted (show blocks[626]! = ⟨3354, 2, 67, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3354, 2, 67, .complement⟩).trans block_0626_decision)

#print axioms block_0626_decision
#print axioms block_0626

theorem block_0627_decision : searchedAccepted ⟨3356, 2, 2001, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3356, 2, 2001, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0627 : accepted blocks[627]! = true :=
(congrArg accepted (show blocks[627]! = ⟨3356, 2, 2001, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3356, 2, 2001, .unchanged⟩).trans block_0627_decision)

#print axioms block_0627_decision
#print axioms block_0627

theorem block_0628_decision : searchedAccepted ⟨3358, 2, 69, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3358, 2, 69, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0628 : accepted blocks[628]! = true :=
(congrArg accepted (show blocks[628]! = ⟨3358, 2, 69, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3358, 2, 69, .unchanged⟩).trans block_0628_decision)

#print axioms block_0628_decision
#print axioms block_0628

theorem block_0629_decision : searchedAccepted ⟨3360, 2, 71, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3360, 2, 71, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0629 : accepted blocks[629]! = true :=
(congrArg accepted (show blocks[629]! = ⟨3360, 2, 71, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3360, 2, 71, .unchanged⟩).trans block_0629_decision)

#print axioms block_0629_decision
#print axioms block_0629

theorem block_0630_decision : searchedAccepted ⟨3362, 8, 73, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3362, 8, 73, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0630 : accepted blocks[630]! = true :=
(congrArg accepted (show blocks[630]! = ⟨3362, 8, 73, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3362, 8, 73, .unchanged⟩).trans block_0630_decision)

#print axioms block_0630_decision
#print axioms block_0630

theorem block_0631_decision : searchedAccepted ⟨3370, 25, 81, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3370, 25, 81, .complement⟩).symm.trans (by decide +kernel)

theorem block_0631 : accepted blocks[631]! = true :=
(congrArg accepted (show blocks[631]! = ⟨3370, 25, 81, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3370, 25, 81, .complement⟩).trans block_0631_decision)

#print axioms block_0631_decision
#print axioms block_0631

theorem block_0632_decision : searchedAccepted ⟨3395, 2, 1594, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3395, 2, 1594, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0632 : accepted blocks[632]! = true :=
(congrArg accepted (show blocks[632]! = ⟨3395, 2, 1594, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3395, 2, 1594, .unchanged⟩).trans block_0632_decision)

#print axioms block_0632_decision
#print axioms block_0632

theorem block_0633_decision : searchedAccepted ⟨3397, 5, 106, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3397, 5, 106, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0633 : accepted blocks[633]! = true :=
(congrArg accepted (show blocks[633]! = ⟨3397, 5, 106, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3397, 5, 106, .unchanged⟩).trans block_0633_decision)

#print axioms block_0633_decision
#print axioms block_0633

theorem block_0634_decision : searchedAccepted ⟨3402, 1, 111, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3402, 1, 111, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0634 : accepted blocks[634]! = true :=
(congrArg accepted (show blocks[634]! = ⟨3402, 1, 111, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3402, 1, 111, .deleteJump⟩).trans block_0634_decision)

#print axioms block_0634_decision
#print axioms block_0634

theorem block_0635_decision : searchedAccepted ⟨3403, 4, 3784, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3403, 4, 3784, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0635 : accepted blocks[635]! = true :=
(congrArg accepted (show blocks[635]! = ⟨3403, 4, 3784, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3403, 4, 3784, .unchanged⟩).trans block_0635_decision)

#print axioms block_0635_decision
#print axioms block_0635

theorem block_0636_decision : searchedAccepted ⟨3407, 24, 3788, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3407, 24, 3788, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0636 : accepted blocks[636]! = true :=
(congrArg accepted (show blocks[636]! = ⟨3407, 24, 3788, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3407, 24, 3788, .unchanged⟩).trans block_0636_decision)

#print axioms block_0636_decision
#print axioms block_0636

theorem block_0637_decision : searchedAccepted ⟨3431, 1, 3812, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3431, 1, 3812, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0637 : accepted blocks[637]! = true :=
(congrArg accepted (show blocks[637]! = ⟨3431, 1, 3812, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3431, 1, 3812, .unchanged⟩).trans block_0637_decision)

#print axioms block_0637_decision
#print axioms block_0637

theorem block_0638_decision : searchedAccepted ⟨3432, 1, 3813, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3432, 1, 3813, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0638 : accepted blocks[638]! = true :=
(congrArg accepted (show blocks[638]! = ⟨3432, 1, 3813, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3432, 1, 3813, .unchanged⟩).trans block_0638_decision)

#print axioms block_0638_decision
#print axioms block_0638

theorem block_0639_decision : searchedAccepted ⟨3433, 3, 3814, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3433, 3, 3814, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0639 : accepted blocks[639]! = true :=
(congrArg accepted (show blocks[639]! = ⟨3433, 3, 3814, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3433, 3, 3814, .unchanged⟩).trans block_0639_decision)

#print axioms block_0639_decision
#print axioms block_0639

theorem group_19 : checkedRange 608 32 :=
  (range_cons (start := 608) (count := 31) block_0608 (range_cons (start := 609) (count := 30) block_0609 (range_cons (start := 610) (count := 29) block_0610 (range_cons (start := 611) (count := 28) block_0611 (range_cons (start := 612) (count := 27) block_0612 (range_cons (start := 613) (count := 26) block_0613 (range_cons (start := 614) (count := 25) block_0614 (range_cons (start := 615) (count := 24) block_0615 (range_cons (start := 616) (count := 23) block_0616 (range_cons (start := 617) (count := 22) block_0617 (range_cons (start := 618) (count := 21) block_0618 (range_cons (start := 619) (count := 20) block_0619 (range_cons (start := 620) (count := 19) block_0620 (range_cons (start := 621) (count := 18) block_0621 (range_cons (start := 622) (count := 17) block_0622 (range_cons (start := 623) (count := 16) block_0623 (range_cons (start := 624) (count := 15) block_0624 (range_cons (start := 625) (count := 14) block_0625 (range_cons (start := 626) (count := 13) block_0626 (range_cons (start := 627) (count := 12) block_0627 (range_cons (start := 628) (count := 11) block_0628 (range_cons (start := 629) (count := 10) block_0629 (range_cons (start := 630) (count := 9) block_0630 (range_cons (start := 631) (count := 8) block_0631 (range_cons (start := 632) (count := 7) block_0632 (range_cons (start := 633) (count := 6) block_0633 (range_cons (start := 634) (count := 5) block_0634 (range_cons (start := 635) (count := 4) block_0635 (range_cons (start := 636) (count := 3) block_0636 (range_cons (start := 637) (count := 2) block_0637 (range_cons (start := 638) (count := 1) block_0638 (range_cons (start := 639) (count := 0) block_0639 (range_nil 640)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
