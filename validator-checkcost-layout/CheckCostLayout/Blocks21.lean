import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0672_decision : searchedAccepted ⟨3519, 3, 1288, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3519, 3, 1288, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0672 : accepted blocks[672]! = true :=
(congrArg accepted (show blocks[672]! = ⟨3519, 3, 1288, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3519, 3, 1288, .unchanged⟩).trans block_0672_decision)

#print axioms block_0672_decision
#print axioms block_0672

theorem block_0673_decision : searchedAccepted ⟨3522, 1, 1927, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3522, 1, 1927, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0673 : accepted blocks[673]! = true :=
(congrArg accepted (show blocks[673]! = ⟨3522, 1, 1927, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3522, 1, 1927, .unchanged⟩).trans block_0673_decision)

#print axioms block_0673_decision
#print axioms block_0673

theorem block_0674_decision : searchedAccepted ⟨3523, 6, 883, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3523, 6, 883, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0674 : accepted blocks[674]! = true :=
(congrArg accepted (show blocks[674]! = ⟨3523, 6, 883, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3523, 6, 883, .unchanged⟩).trans block_0674_decision)

#print axioms block_0674_decision
#print axioms block_0674

theorem block_0675_decision : searchedAccepted ⟨3529, 7, 889, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3529, 7, 889, .complement⟩).symm.trans (by decide +kernel)

theorem block_0675 : accepted blocks[675]! = true :=
(congrArg accepted (show blocks[675]! = ⟨3529, 7, 889, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3529, 7, 889, .complement⟩).trans block_0675_decision)

#print axioms block_0675_decision
#print axioms block_0675

theorem block_0676_decision : searchedAccepted ⟨3536, 1, 3825, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3536, 1, 3825, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0676 : accepted blocks[676]! = true :=
(congrArg accepted (show blocks[676]! = ⟨3536, 1, 3825, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3536, 1, 3825, .unchanged⟩).trans block_0676_decision)

#print axioms block_0676_decision
#print axioms block_0676

theorem block_0677_decision : searchedAccepted ⟨3537, 5, 896, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3537, 5, 896, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0677 : accepted blocks[677]! = true :=
(congrArg accepted (show blocks[677]! = ⟨3537, 5, 896, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3537, 5, 896, .unchanged⟩).trans block_0677_decision)

#print axioms block_0677_decision
#print axioms block_0677

theorem block_0678_decision : searchedAccepted ⟨3542, 2, 901, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3542, 2, 901, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0678 : accepted blocks[678]! = true :=
(congrArg accepted (show blocks[678]! = ⟨3542, 2, 901, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3542, 2, 901, .deleteJump⟩).trans block_0678_decision)

#print axioms block_0678_decision
#print axioms block_0678

theorem block_0679_decision : searchedAccepted ⟨3544, 1, 902, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3544, 1, 902, .complement⟩).symm.trans (by decide +kernel)

theorem block_0679 : accepted blocks[679]! = true :=
(congrArg accepted (show blocks[679]! = ⟨3544, 1, 902, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3544, 1, 902, .complement⟩).trans block_0679_decision)

#print axioms block_0679_decision
#print axioms block_0679

theorem block_0680_decision : searchedAccepted ⟨3545, 5, 3826, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3545, 5, 3826, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0680 : accepted blocks[680]! = true :=
(congrArg accepted (show blocks[680]! = ⟨3545, 5, 3826, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3545, 5, 3826, .unchanged⟩).trans block_0680_decision)

#print axioms block_0680_decision
#print axioms block_0680

theorem block_0681_decision : searchedAccepted ⟨3550, 6, 3831, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3550, 6, 3831, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0681 : accepted blocks[681]! = true :=
(congrArg accepted (show blocks[681]! = ⟨3550, 6, 3831, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3550, 6, 3831, .unchanged⟩).trans block_0681_decision)

#print axioms block_0681_decision
#print axioms block_0681

theorem block_0682_decision : searchedAccepted ⟨3556, 1, 3837, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3556, 1, 3837, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0682 : accepted blocks[682]! = true :=
(congrArg accepted (show blocks[682]! = ⟨3556, 1, 3837, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3556, 1, 3837, .unchanged⟩).trans block_0682_decision)

#print axioms block_0682_decision
#print axioms block_0682

theorem block_0683_decision : searchedAccepted ⟨3557, 4, 3838, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3557, 4, 3838, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0683 : accepted blocks[683]! = true :=
(congrArg accepted (show blocks[683]! = ⟨3557, 4, 3838, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3557, 4, 3838, .unchanged⟩).trans block_0683_decision)

#print axioms block_0683_decision
#print axioms block_0683

theorem block_0684_decision : searchedAccepted ⟨3561, 2, 3842, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3561, 2, 3842, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0684 : accepted blocks[684]! = true :=
(congrArg accepted (show blocks[684]! = ⟨3561, 2, 3842, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3561, 2, 3842, .deleteJump⟩).trans block_0684_decision)

#print axioms block_0684_decision
#print axioms block_0684

theorem block_0685_decision : searchedAccepted ⟨3563, 1, 3843, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3563, 1, 3843, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0685 : accepted blocks[685]! = true :=
(congrArg accepted (show blocks[685]! = ⟨3563, 1, 3843, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3563, 1, 3843, .unchanged⟩).trans block_0685_decision)

#print axioms block_0685_decision
#print axioms block_0685

theorem block_0686_decision : searchedAccepted ⟨3564, 3, 3844, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3564, 3, 3844, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0686 : accepted blocks[686]! = true :=
(congrArg accepted (show blocks[686]! = ⟨3564, 3, 3844, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3564, 3, 3844, .deleteJump⟩).trans block_0686_decision)

#print axioms block_0686_decision
#print axioms block_0686

theorem block_0687_decision : searchedAccepted ⟨3567, 5, 3846, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3567, 5, 3846, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0687 : accepted blocks[687]! = true :=
(congrArg accepted (show blocks[687]! = ⟨3567, 5, 3846, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3567, 5, 3846, .unchanged⟩).trans block_0687_decision)

#print axioms block_0687_decision
#print axioms block_0687

theorem block_0688_decision : searchedAccepted ⟨3572, 7, 3851, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3572, 7, 3851, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0688 : accepted blocks[688]! = true :=
(congrArg accepted (show blocks[688]! = ⟨3572, 7, 3851, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3572, 7, 3851, .unchanged⟩).trans block_0688_decision)

#print axioms block_0688_decision
#print axioms block_0688

theorem block_0689_decision : searchedAccepted ⟨3579, 4, 3858, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3579, 4, 3858, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0689 : accepted blocks[689]! = true :=
(congrArg accepted (show blocks[689]! = ⟨3579, 4, 3858, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3579, 4, 3858, .deleteJump⟩).trans block_0689_decision)

#print axioms block_0689_decision
#print axioms block_0689

theorem block_0690_decision : searchedAccepted ⟨3583, 2, 3861, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3583, 2, 3861, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0690 : accepted blocks[690]! = true :=
(congrArg accepted (show blocks[690]! = ⟨3583, 2, 3861, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3583, 2, 3861, .deleteJump⟩).trans block_0690_decision)

#print axioms block_0690_decision
#print axioms block_0690

theorem block_0691_decision : searchedAccepted ⟨3585, 1, 3862, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3585, 1, 3862, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0691 : accepted blocks[691]! = true :=
(congrArg accepted (show blocks[691]! = ⟨3585, 1, 3862, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3585, 1, 3862, .unchanged⟩).trans block_0691_decision)

#print axioms block_0691_decision
#print axioms block_0691

theorem block_0692_decision : searchedAccepted ⟨3586, 2, 3863, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3586, 2, 3863, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0692 : accepted blocks[692]! = true :=
(congrArg accepted (show blocks[692]! = ⟨3586, 2, 3863, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3586, 2, 3863, .unchanged⟩).trans block_0692_decision)

#print axioms block_0692_decision
#print axioms block_0692

theorem block_0693_decision : searchedAccepted ⟨3588, 5, 3865, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3588, 5, 3865, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0693 : accepted blocks[693]! = true :=
(congrArg accepted (show blocks[693]! = ⟨3588, 5, 3865, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3588, 5, 3865, .unchanged⟩).trans block_0693_decision)

#print axioms block_0693_decision
#print axioms block_0693

theorem block_0694_decision : searchedAccepted ⟨3593, 7, 3870, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3593, 7, 3870, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0694 : accepted blocks[694]! = true :=
(congrArg accepted (show blocks[694]! = ⟨3593, 7, 3870, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3593, 7, 3870, .unchanged⟩).trans block_0694_decision)

#print axioms block_0694_decision
#print axioms block_0694

theorem block_0695_decision : searchedAccepted ⟨3600, 4, 3877, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3600, 4, 3877, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0695 : accepted blocks[695]! = true :=
(congrArg accepted (show blocks[695]! = ⟨3600, 4, 3877, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3600, 4, 3877, .deleteJump⟩).trans block_0695_decision)

#print axioms block_0695_decision
#print axioms block_0695

theorem block_0696_decision : searchedAccepted ⟨3604, 2, 3880, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3604, 2, 3880, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0696 : accepted blocks[696]! = true :=
(congrArg accepted (show blocks[696]! = ⟨3604, 2, 3880, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3604, 2, 3880, .deleteJump⟩).trans block_0696_decision)

#print axioms block_0696_decision
#print axioms block_0696

theorem block_0697_decision : searchedAccepted ⟨3606, 1, 3881, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3606, 1, 3881, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0697 : accepted blocks[697]! = true :=
(congrArg accepted (show blocks[697]! = ⟨3606, 1, 3881, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3606, 1, 3881, .unchanged⟩).trans block_0697_decision)

#print axioms block_0697_decision
#print axioms block_0697

theorem block_0698_decision : searchedAccepted ⟨3607, 3, 3882, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3607, 3, 3882, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0698 : accepted blocks[698]! = true :=
(congrArg accepted (show blocks[698]! = ⟨3607, 3, 3882, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3607, 3, 3882, .unchanged⟩).trans block_0698_decision)

#print axioms block_0698_decision
#print axioms block_0698

theorem block_0699_decision : searchedAccepted ⟨3610, 1, 3885, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3610, 1, 3885, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0699 : accepted blocks[699]! = true :=
(congrArg accepted (show blocks[699]! = ⟨3610, 1, 3885, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3610, 1, 3885, .deleteJump⟩).trans block_0699_decision)

#print axioms block_0699_decision
#print axioms block_0699

theorem block_0700_decision : searchedAccepted ⟨3611, 1, 3885, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3611, 1, 3885, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0700 : accepted blocks[700]! = true :=
(congrArg accepted (show blocks[700]! = ⟨3611, 1, 3885, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3611, 1, 3885, .unchanged⟩).trans block_0700_decision)

#print axioms block_0700_decision
#print axioms block_0700

theorem block_0701_decision : searchedAccepted ⟨3612, 2, 903, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3612, 2, 903, .complement⟩).symm.trans (by decide +kernel)

theorem block_0701 : accepted blocks[701]! = true :=
(congrArg accepted (show blocks[701]! = ⟨3612, 2, 903, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3612, 2, 903, .complement⟩).trans block_0701_decision)

#print axioms block_0701_decision
#print axioms block_0701

theorem block_0702_decision : searchedAccepted ⟨3614, 25, 3886, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3614, 25, 3886, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0702 : accepted blocks[702]! = true :=
(congrArg accepted (show blocks[702]! = ⟨3614, 25, 3886, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3614, 25, 3886, .unchanged⟩).trans block_0702_decision)

#print axioms block_0702_decision
#print axioms block_0702

theorem block_0703_decision : searchedAccepted ⟨3639, 18, 3911, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3639, 18, 3911, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0703 : accepted blocks[703]! = true :=
(congrArg accepted (show blocks[703]! = ⟨3639, 18, 3911, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3639, 18, 3911, .unchanged⟩).trans block_0703_decision)

#print axioms block_0703_decision
#print axioms block_0703

theorem group_21 : checkedRange 672 32 :=
  (range_cons (start := 672) (count := 31) block_0672 (range_cons (start := 673) (count := 30) block_0673 (range_cons (start := 674) (count := 29) block_0674 (range_cons (start := 675) (count := 28) block_0675 (range_cons (start := 676) (count := 27) block_0676 (range_cons (start := 677) (count := 26) block_0677 (range_cons (start := 678) (count := 25) block_0678 (range_cons (start := 679) (count := 24) block_0679 (range_cons (start := 680) (count := 23) block_0680 (range_cons (start := 681) (count := 22) block_0681 (range_cons (start := 682) (count := 21) block_0682 (range_cons (start := 683) (count := 20) block_0683 (range_cons (start := 684) (count := 19) block_0684 (range_cons (start := 685) (count := 18) block_0685 (range_cons (start := 686) (count := 17) block_0686 (range_cons (start := 687) (count := 16) block_0687 (range_cons (start := 688) (count := 15) block_0688 (range_cons (start := 689) (count := 14) block_0689 (range_cons (start := 690) (count := 13) block_0690 (range_cons (start := 691) (count := 12) block_0691 (range_cons (start := 692) (count := 11) block_0692 (range_cons (start := 693) (count := 10) block_0693 (range_cons (start := 694) (count := 9) block_0694 (range_cons (start := 695) (count := 8) block_0695 (range_cons (start := 696) (count := 7) block_0696 (range_cons (start := 697) (count := 6) block_0697 (range_cons (start := 698) (count := 5) block_0698 (range_cons (start := 699) (count := 4) block_0699 (range_cons (start := 700) (count := 3) block_0700 (range_cons (start := 701) (count := 2) block_0701 (range_cons (start := 702) (count := 1) block_0702 (range_cons (start := 703) (count := 0) block_0703 (range_nil 704)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
