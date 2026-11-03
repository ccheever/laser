import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0640_decision : searchedAccepted ⟨3436, 1, 3817, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3436, 1, 3817, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0640 : accepted blocks[640]! = true :=
(congrArg accepted (show blocks[640]! = ⟨3436, 1, 3817, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3436, 1, 3817, .unchanged⟩).trans block_0640_decision)

#print axioms block_0640_decision
#print axioms block_0640

theorem block_0641_decision : searchedAccepted ⟨3437, 1, 3818, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3437, 1, 3818, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0641 : accepted blocks[641]! = true :=
(congrArg accepted (show blocks[641]! = ⟨3437, 1, 3818, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3437, 1, 3818, .unchanged⟩).trans block_0641_decision)

#print axioms block_0641_decision
#print axioms block_0641

theorem block_0642_decision : searchedAccepted ⟨3438, 1, 3819, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3438, 1, 3819, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0642 : accepted blocks[642]! = true :=
(congrArg accepted (show blocks[642]! = ⟨3438, 1, 3819, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3438, 1, 3819, .unchanged⟩).trans block_0642_decision)

#print axioms block_0642_decision
#print axioms block_0642

theorem block_0643_decision : searchedAccepted ⟨3439, 1, 3820, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3439, 1, 3820, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0643 : accepted blocks[643]! = true :=
(congrArg accepted (show blocks[643]! = ⟨3439, 1, 3820, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3439, 1, 3820, .deleteJump⟩).trans block_0643_decision)

#print axioms block_0643_decision
#print axioms block_0643

theorem block_0644_decision : searchedAccepted ⟨3440, 1, 3820, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3440, 1, 3820, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0644 : accepted blocks[644]! = true :=
(congrArg accepted (show blocks[644]! = ⟨3440, 1, 3820, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3440, 1, 3820, .unchanged⟩).trans block_0644_decision)

#print axioms block_0644_decision
#print axioms block_0644

theorem block_0645_decision : searchedAccepted ⟨3441, 1, 3821, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3441, 1, 3821, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0645 : accepted blocks[645]! = true :=
(congrArg accepted (show blocks[645]! = ⟨3441, 1, 3821, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3441, 1, 3821, .unchanged⟩).trans block_0645_decision)

#print axioms block_0645_decision
#print axioms block_0645

theorem block_0646_decision : searchedAccepted ⟨3442, 1, 3822, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3442, 1, 3822, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0646 : accepted blocks[646]! = true :=
(congrArg accepted (show blocks[646]! = ⟨3442, 1, 3822, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3442, 1, 3822, .deleteJump⟩).trans block_0646_decision)

#print axioms block_0646_decision
#print axioms block_0646

theorem block_0647_decision : searchedAccepted ⟨3443, 3, 3822, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3443, 3, 3822, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0647 : accepted blocks[647]! = true :=
(congrArg accepted (show blocks[647]! = ⟨3443, 3, 3822, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3443, 3, 3822, .unchanged⟩).trans block_0647_decision)

#print axioms block_0647_decision
#print axioms block_0647

theorem block_0648_decision : searchedAccepted ⟨3446, 1, 111, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3446, 1, 111, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0648 : accepted blocks[648]! = true :=
(congrArg accepted (show blocks[648]! = ⟨3446, 1, 111, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3446, 1, 111, .unchanged⟩).trans block_0648_decision)

#print axioms block_0648_decision
#print axioms block_0648

theorem block_0649_decision : searchedAccepted ⟨3447, 3, 112, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3447, 3, 112, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0649 : accepted blocks[649]! = true :=
(congrArg accepted (show blocks[649]! = ⟨3447, 3, 112, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3447, 3, 112, .deleteJump⟩).trans block_0649_decision)

#print axioms block_0649_decision
#print axioms block_0649

theorem block_0650_decision : searchedAccepted ⟨3450, 3, 230, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3450, 3, 230, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0650 : accepted blocks[650]! = true :=
(congrArg accepted (show blocks[650]! = ⟨3450, 3, 230, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3450, 3, 230, .unchanged⟩).trans block_0650_decision)

#print axioms block_0650_decision
#print axioms block_0650

theorem block_0651_decision : searchedAccepted ⟨3453, 2, 233, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3453, 2, 233, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0651 : accepted blocks[651]! = true :=
(congrArg accepted (show blocks[651]! = ⟨3453, 2, 233, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3453, 2, 233, .unchanged⟩).trans block_0651_decision)

#print axioms block_0651_decision
#print axioms block_0651

theorem block_0652_decision : searchedAccepted ⟨3455, 1, 235, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3455, 1, 235, .complement⟩).symm.trans (by decide +kernel)

theorem block_0652 : accepted blocks[652]! = true :=
(congrArg accepted (show blocks[652]! = ⟨3455, 1, 235, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3455, 1, 235, .complement⟩).trans block_0652_decision)

#print axioms block_0652_decision
#print axioms block_0652

theorem block_0653_decision : searchedAccepted ⟨3456, 4, 853, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3456, 4, 853, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0653 : accepted blocks[653]! = true :=
(congrArg accepted (show blocks[653]! = ⟨3456, 4, 853, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3456, 4, 853, .unchanged⟩).trans block_0653_decision)

#print axioms block_0653_decision
#print axioms block_0653

theorem block_0654_decision : searchedAccepted ⟨3460, 6, 857, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3460, 6, 857, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0654 : accepted blocks[654]! = true :=
(congrArg accepted (show blocks[654]! = ⟨3460, 6, 857, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3460, 6, 857, .unchanged⟩).trans block_0654_decision)

#print axioms block_0654_decision
#print axioms block_0654

theorem block_0655_decision : searchedAccepted ⟨3466, 3, 863, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3466, 3, 863, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0655 : accepted blocks[655]! = true :=
(congrArg accepted (show blocks[655]! = ⟨3466, 3, 863, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3466, 3, 863, .deleteJump⟩).trans block_0655_decision)

#print axioms block_0655_decision
#print axioms block_0655

theorem block_0656_decision : searchedAccepted ⟨3469, 2, 865, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3469, 2, 865, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0656 : accepted blocks[656]! = true :=
(congrArg accepted (show blocks[656]! = ⟨3469, 2, 865, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3469, 2, 865, .deleteJump⟩).trans block_0656_decision)

#print axioms block_0656_decision
#print axioms block_0656

theorem block_0657_decision : searchedAccepted ⟨3471, 1, 866, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3471, 1, 866, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0657 : accepted blocks[657]! = true :=
(congrArg accepted (show blocks[657]! = ⟨3471, 1, 866, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3471, 1, 866, .unchanged⟩).trans block_0657_decision)

#print axioms block_0657_decision
#print axioms block_0657

theorem block_0658_decision : searchedAccepted ⟨3472, 3, 867, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3472, 3, 867, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0658 : accepted blocks[658]! = true :=
(congrArg accepted (show blocks[658]! = ⟨3472, 3, 867, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3472, 3, 867, .unchanged⟩).trans block_0658_decision)

#print axioms block_0658_decision
#print axioms block_0658

theorem block_0659_decision : searchedAccepted ⟨3475, 6, 870, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3475, 6, 870, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0659 : accepted blocks[659]! = true :=
(congrArg accepted (show blocks[659]! = ⟨3475, 6, 870, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3475, 6, 870, .unchanged⟩).trans block_0659_decision)

#print axioms block_0659_decision
#print axioms block_0659

theorem block_0660_decision : searchedAccepted ⟨3481, 5, 876, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3481, 5, 876, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0660 : accepted blocks[660]! = true :=
(congrArg accepted (show blocks[660]! = ⟨3481, 5, 876, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3481, 5, 876, .deleteJump⟩).trans block_0660_decision)

#print axioms block_0660_decision
#print axioms block_0660

theorem block_0661_decision : searchedAccepted ⟨3486, 2, 880, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3486, 2, 880, .complement⟩).symm.trans (by decide +kernel)

theorem block_0661 : accepted blocks[661]! = true :=
(congrArg accepted (show blocks[661]! = ⟨3486, 2, 880, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3486, 2, 880, .complement⟩).trans block_0661_decision)

#print axioms block_0661_decision
#print axioms block_0661

theorem block_0662_decision : searchedAccepted ⟨3488, 8, 1721, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3488, 8, 1721, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0662 : accepted blocks[662]! = true :=
(congrArg accepted (show blocks[662]! = ⟨3488, 8, 1721, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3488, 8, 1721, .unchanged⟩).trans block_0662_decision)

#print axioms block_0662_decision
#print axioms block_0662

theorem block_0663_decision : searchedAccepted ⟨3496, 3, 1729, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3496, 3, 1729, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0663 : accepted blocks[663]! = true :=
(congrArg accepted (show blocks[663]! = ⟨3496, 3, 1729, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3496, 3, 1729, .deleteJump⟩).trans block_0663_decision)

#print axioms block_0663_decision
#print axioms block_0663

theorem block_0664_decision : searchedAccepted ⟨3499, 1, 1731, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3499, 1, 1731, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0664 : accepted blocks[664]! = true :=
(congrArg accepted (show blocks[664]! = ⟨3499, 1, 1731, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3499, 1, 1731, .unchanged⟩).trans block_0664_decision)

#print axioms block_0664_decision
#print axioms block_0664

theorem block_0665_decision : searchedAccepted ⟨3500, 1, 882, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3500, 1, 882, .complement⟩).symm.trans (by decide +kernel)

theorem block_0665 : accepted blocks[665]! = true :=
(congrArg accepted (show blocks[665]! = ⟨3500, 1, 882, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3500, 1, 882, .complement⟩).trans block_0665_decision)

#print axioms block_0665_decision
#print axioms block_0665

theorem block_0666_decision : searchedAccepted ⟨3501, 2, 1272, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3501, 2, 1272, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0666 : accepted blocks[666]! = true :=
(congrArg accepted (show blocks[666]! = ⟨3501, 2, 1272, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3501, 2, 1272, .unchanged⟩).trans block_0666_decision)

#print axioms block_0666_decision
#print axioms block_0666

theorem block_0667_decision : searchedAccepted ⟨3503, 4, 1274, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3503, 4, 1274, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0667 : accepted blocks[667]! = true :=
(congrArg accepted (show blocks[667]! = ⟨3503, 4, 1274, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3503, 4, 1274, .unchanged⟩).trans block_0667_decision)

#print axioms block_0667_decision
#print axioms block_0667

theorem block_0668_decision : searchedAccepted ⟨3507, 6, 1278, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3507, 6, 1278, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0668 : accepted blocks[668]! = true :=
(congrArg accepted (show blocks[668]! = ⟨3507, 6, 1278, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3507, 6, 1278, .unchanged⟩).trans block_0668_decision)

#print axioms block_0668_decision
#print axioms block_0668

theorem block_0669_decision : searchedAccepted ⟨3513, 3, 1284, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3513, 3, 1284, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0669 : accepted blocks[669]! = true :=
(congrArg accepted (show blocks[669]! = ⟨3513, 3, 1284, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3513, 3, 1284, .deleteJump⟩).trans block_0669_decision)

#print axioms block_0669_decision
#print axioms block_0669

theorem block_0670_decision : searchedAccepted ⟨3516, 2, 1286, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3516, 2, 1286, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0670 : accepted blocks[670]! = true :=
(congrArg accepted (show blocks[670]! = ⟨3516, 2, 1286, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3516, 2, 1286, .deleteJump⟩).trans block_0670_decision)

#print axioms block_0670_decision
#print axioms block_0670

theorem block_0671_decision : searchedAccepted ⟨3518, 1, 1287, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3518, 1, 1287, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0671 : accepted blocks[671]! = true :=
(congrArg accepted (show blocks[671]! = ⟨3518, 1, 1287, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3518, 1, 1287, .unchanged⟩).trans block_0671_decision)

#print axioms block_0671_decision
#print axioms block_0671

theorem group_20 : checkedRange 640 32 :=
  (range_cons (start := 640) (count := 31) block_0640 (range_cons (start := 641) (count := 30) block_0641 (range_cons (start := 642) (count := 29) block_0642 (range_cons (start := 643) (count := 28) block_0643 (range_cons (start := 644) (count := 27) block_0644 (range_cons (start := 645) (count := 26) block_0645 (range_cons (start := 646) (count := 25) block_0646 (range_cons (start := 647) (count := 24) block_0647 (range_cons (start := 648) (count := 23) block_0648 (range_cons (start := 649) (count := 22) block_0649 (range_cons (start := 650) (count := 21) block_0650 (range_cons (start := 651) (count := 20) block_0651 (range_cons (start := 652) (count := 19) block_0652 (range_cons (start := 653) (count := 18) block_0653 (range_cons (start := 654) (count := 17) block_0654 (range_cons (start := 655) (count := 16) block_0655 (range_cons (start := 656) (count := 15) block_0656 (range_cons (start := 657) (count := 14) block_0657 (range_cons (start := 658) (count := 13) block_0658 (range_cons (start := 659) (count := 12) block_0659 (range_cons (start := 660) (count := 11) block_0660 (range_cons (start := 661) (count := 10) block_0661 (range_cons (start := 662) (count := 9) block_0662 (range_cons (start := 663) (count := 8) block_0663 (range_cons (start := 664) (count := 7) block_0664 (range_cons (start := 665) (count := 6) block_0665 (range_cons (start := 666) (count := 5) block_0666 (range_cons (start := 667) (count := 4) block_0667 (range_cons (start := 668) (count := 3) block_0668 (range_cons (start := 669) (count := 2) block_0669 (range_cons (start := 670) (count := 1) block_0670 (range_cons (start := 671) (count := 0) block_0671 (range_nil 672)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
