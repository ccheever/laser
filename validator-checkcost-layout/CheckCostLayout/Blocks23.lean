import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0736_decision : searchedAccepted ⟨3722, 3, 3956, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3722, 3, 3956, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0736 : accepted blocks[736]! = true :=
(congrArg accepted (show blocks[736]! = ⟨3722, 3, 3956, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3722, 3, 3956, .unchanged⟩).trans block_0736_decision)

#print axioms block_0736_decision
#print axioms block_0736

theorem block_0737_decision : searchedAccepted ⟨3725, 1, 3959, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3725, 1, 3959, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0737 : accepted blocks[737]! = true :=
(congrArg accepted (show blocks[737]! = ⟨3725, 1, 3959, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3725, 1, 3959, .unchanged⟩).trans block_0737_decision)

#print axioms block_0737_decision
#print axioms block_0737

theorem block_0738_decision : searchedAccepted ⟨3726, 2, 774, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3726, 2, 774, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0738 : accepted blocks[738]! = true :=
(congrArg accepted (show blocks[738]! = ⟨3726, 2, 774, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3726, 2, 774, .unchanged⟩).trans block_0738_decision)

#print axioms block_0738_decision
#print axioms block_0738

theorem block_0739_decision : searchedAccepted ⟨3728, 2, 238, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3728, 2, 238, .complement⟩).symm.trans (by decide +kernel)

theorem block_0739 : accepted blocks[739]! = true :=
(congrArg accepted (show blocks[739]! = ⟨3728, 2, 238, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3728, 2, 238, .complement⟩).trans block_0739_decision)

#print axioms block_0739_decision
#print axioms block_0739

theorem block_0740_decision : searchedAccepted ⟨3730, 32, 1395, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3730, 32, 1395, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0740 : accepted blocks[740]! = true :=
(congrArg accepted (show blocks[740]! = ⟨3730, 32, 1395, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3730, 32, 1395, .unchanged⟩).trans block_0740_decision)

#print axioms block_0740_decision
#print axioms block_0740

theorem block_0741_decision : searchedAccepted ⟨3762, 19, 1427, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3762, 19, 1427, .complement⟩).symm.trans (by decide +kernel)

theorem block_0741 : accepted blocks[741]! = true :=
(congrArg accepted (show blocks[741]! = ⟨3762, 19, 1427, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3762, 19, 1427, .complement⟩).trans block_0741_decision)

#print axioms block_0741_decision
#print axioms block_0741

theorem block_0742_decision : searchedAccepted ⟨3781, 3, 3960, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3781, 3, 3960, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0742 : accepted blocks[742]! = true :=
(congrArg accepted (show blocks[742]! = ⟨3781, 3, 3960, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3781, 3, 3960, .unchanged⟩).trans block_0742_decision)

#print axioms block_0742_decision
#print axioms block_0742

theorem block_0743_decision : searchedAccepted ⟨3784, 1, 3963, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3784, 1, 3963, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0743 : accepted blocks[743]! = true :=
(congrArg accepted (show blocks[743]! = ⟨3784, 1, 3963, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3784, 1, 3963, .unchanged⟩).trans block_0743_decision)

#print axioms block_0743_decision
#print axioms block_0743

theorem block_0744_decision : searchedAccepted ⟨3785, 3, 1446, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3785, 3, 1446, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0744 : accepted blocks[744]! = true :=
(congrArg accepted (show blocks[744]! = ⟨3785, 3, 1446, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3785, 3, 1446, .unchanged⟩).trans block_0744_decision)

#print axioms block_0744_decision
#print axioms block_0744

theorem block_0745_decision : searchedAccepted ⟨3788, 2, 240, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3788, 2, 240, .complement⟩).symm.trans (by decide +kernel)

theorem block_0745 : accepted blocks[745]! = true :=
(congrArg accepted (show blocks[745]! = ⟨3788, 2, 240, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3788, 2, 240, .complement⟩).trans block_0745_decision)

#print axioms block_0745_decision
#print axioms block_0745

theorem block_0746_decision : searchedAccepted ⟨3790, 2, 3964, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3790, 2, 3964, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0746 : accepted blocks[746]! = true :=
(congrArg accepted (show blocks[746]! = ⟨3790, 2, 3964, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3790, 2, 3964, .unchanged⟩).trans block_0746_decision)

#print axioms block_0746_decision
#print axioms block_0746

theorem block_0747_decision : searchedAccepted ⟨3792, 4, 3966, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3792, 4, 3966, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0747 : accepted blocks[747]! = true :=
(congrArg accepted (show blocks[747]! = ⟨3792, 4, 3966, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3792, 4, 3966, .unchanged⟩).trans block_0747_decision)

#print axioms block_0747_decision
#print axioms block_0747

theorem block_0748_decision : searchedAccepted ⟨3796, 6, 3970, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3796, 6, 3970, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0748 : accepted blocks[748]! = true :=
(congrArg accepted (show blocks[748]! = ⟨3796, 6, 3970, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3796, 6, 3970, .unchanged⟩).trans block_0748_decision)

#print axioms block_0748_decision
#print axioms block_0748

theorem block_0749_decision : searchedAccepted ⟨3802, 3, 3976, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3802, 3, 3976, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0749 : accepted blocks[749]! = true :=
(congrArg accepted (show blocks[749]! = ⟨3802, 3, 3976, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3802, 3, 3976, .deleteJump⟩).trans block_0749_decision)

#print axioms block_0749_decision
#print axioms block_0749

theorem block_0750_decision : searchedAccepted ⟨3805, 2, 3978, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3805, 2, 3978, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0750 : accepted blocks[750]! = true :=
(congrArg accepted (show blocks[750]! = ⟨3805, 2, 3978, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3805, 2, 3978, .unchanged⟩).trans block_0750_decision)

#print axioms block_0750_decision
#print axioms block_0750

theorem block_0751_decision : searchedAccepted ⟨3807, 1, 3980, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3807, 1, 3980, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0751 : accepted blocks[751]! = true :=
(congrArg accepted (show blocks[751]! = ⟨3807, 1, 3980, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3807, 1, 3980, .unchanged⟩).trans block_0751_decision)

#print axioms block_0751_decision
#print axioms block_0751

theorem block_0752_decision : searchedAccepted ⟨3808, 4, 3981, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3808, 4, 3981, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0752 : accepted blocks[752]! = true :=
(congrArg accepted (show blocks[752]! = ⟨3808, 4, 3981, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3808, 4, 3981, .unchanged⟩).trans block_0752_decision)

#print axioms block_0752_decision
#print axioms block_0752

theorem block_0753_decision : searchedAccepted ⟨3812, 3, 3985, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3812, 3, 3985, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0753 : accepted blocks[753]! = true :=
(congrArg accepted (show blocks[753]! = ⟨3812, 3, 3985, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3812, 3, 3985, .deleteJump⟩).trans block_0753_decision)

#print axioms block_0753_decision
#print axioms block_0753

theorem block_0754_decision : searchedAccepted ⟨3815, 1, 3987, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3815, 1, 3987, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0754 : accepted blocks[754]! = true :=
(congrArg accepted (show blocks[754]! = ⟨3815, 1, 3987, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3815, 1, 3987, .unchanged⟩).trans block_0754_decision)

#print axioms block_0754_decision
#print axioms block_0754

theorem block_0755_decision : searchedAccepted ⟨3816, 2, 3988, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3816, 2, 3988, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0755 : accepted blocks[755]! = true :=
(congrArg accepted (show blocks[755]! = ⟨3816, 2, 3988, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3816, 2, 3988, .unchanged⟩).trans block_0755_decision)

#print axioms block_0755_decision
#print axioms block_0755

theorem block_0756_decision : searchedAccepted ⟨3818, 1, 3990, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3818, 1, 3990, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0756 : accepted blocks[756]! = true :=
(congrArg accepted (show blocks[756]! = ⟨3818, 1, 3990, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3818, 1, 3990, .unchanged⟩).trans block_0756_decision)

#print axioms block_0756_decision
#print axioms block_0756

theorem block_0757_decision : searchedAccepted ⟨3819, 4, 3991, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3819, 4, 3991, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0757 : accepted blocks[757]! = true :=
(congrArg accepted (show blocks[757]! = ⟨3819, 4, 3991, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3819, 4, 3991, .unchanged⟩).trans block_0757_decision)

#print axioms block_0757_decision
#print axioms block_0757

theorem block_0758_decision : searchedAccepted ⟨3823, 3, 3995, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3823, 3, 3995, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0758 : accepted blocks[758]! = true :=
(congrArg accepted (show blocks[758]! = ⟨3823, 3, 3995, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3823, 3, 3995, .deleteJump⟩).trans block_0758_decision)

#print axioms block_0758_decision
#print axioms block_0758

theorem block_0759_decision : searchedAccepted ⟨3826, 2, 3997, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3826, 2, 3997, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0759 : accepted blocks[759]! = true :=
(congrArg accepted (show blocks[759]! = ⟨3826, 2, 3997, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3826, 2, 3997, .deleteJump⟩).trans block_0759_decision)

#print axioms block_0759_decision
#print axioms block_0759

theorem block_0760_decision : searchedAccepted ⟨3828, 1, 3998, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3828, 1, 3998, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0760 : accepted blocks[760]! = true :=
(congrArg accepted (show blocks[760]! = ⟨3828, 1, 3998, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3828, 1, 3998, .unchanged⟩).trans block_0760_decision)

#print axioms block_0760_decision
#print axioms block_0760

theorem block_0761_decision : searchedAccepted ⟨3829, 3, 3999, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3829, 3, 3999, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0761 : accepted blocks[761]! = true :=
(congrArg accepted (show blocks[761]! = ⟨3829, 3, 3999, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3829, 3, 3999, .unchanged⟩).trans block_0761_decision)

#print axioms block_0761_decision
#print axioms block_0761

theorem block_0762_decision : searchedAccepted ⟨3832, 6, 4002, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3832, 6, 4002, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0762 : accepted blocks[762]! = true :=
(congrArg accepted (show blocks[762]! = ⟨3832, 6, 4002, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3832, 6, 4002, .unchanged⟩).trans block_0762_decision)

#print axioms block_0762_decision
#print axioms block_0762

theorem block_0763_decision : searchedAccepted ⟨3838, 1, 4008, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3838, 1, 4008, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0763 : accepted blocks[763]! = true :=
(congrArg accepted (show blocks[763]! = ⟨3838, 1, 4008, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3838, 1, 4008, .unchanged⟩).trans block_0763_decision)

#print axioms block_0763_decision
#print axioms block_0763

theorem block_0764_decision : searchedAccepted ⟨3839, 2, 4009, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3839, 2, 4009, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0764 : accepted blocks[764]! = true :=
(congrArg accepted (show blocks[764]! = ⟨3839, 2, 4009, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3839, 2, 4009, .unchanged⟩).trans block_0764_decision)

#print axioms block_0764_decision
#print axioms block_0764

theorem block_0765_decision : searchedAccepted ⟨3841, 2, 4011, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3841, 2, 4011, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0765 : accepted blocks[765]! = true :=
(congrArg accepted (show blocks[765]! = ⟨3841, 2, 4011, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3841, 2, 4011, .unchanged⟩).trans block_0765_decision)

#print axioms block_0765_decision
#print axioms block_0765

theorem block_0766_decision : searchedAccepted ⟨3843, 1, 4013, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3843, 1, 4013, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0766 : accepted blocks[766]! = true :=
(congrArg accepted (show blocks[766]! = ⟨3843, 1, 4013, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3843, 1, 4013, .unchanged⟩).trans block_0766_decision)

#print axioms block_0766_decision
#print axioms block_0766

theorem block_0767_decision : searchedAccepted ⟨3844, 2, 4014, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3844, 2, 4014, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0767 : accepted blocks[767]! = true :=
(congrArg accepted (show blocks[767]! = ⟨3844, 2, 4014, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3844, 2, 4014, .unchanged⟩).trans block_0767_decision)

#print axioms block_0767_decision
#print axioms block_0767

theorem group_23 : checkedRange 736 32 :=
  (range_cons (start := 736) (count := 31) block_0736 (range_cons (start := 737) (count := 30) block_0737 (range_cons (start := 738) (count := 29) block_0738 (range_cons (start := 739) (count := 28) block_0739 (range_cons (start := 740) (count := 27) block_0740 (range_cons (start := 741) (count := 26) block_0741 (range_cons (start := 742) (count := 25) block_0742 (range_cons (start := 743) (count := 24) block_0743 (range_cons (start := 744) (count := 23) block_0744 (range_cons (start := 745) (count := 22) block_0745 (range_cons (start := 746) (count := 21) block_0746 (range_cons (start := 747) (count := 20) block_0747 (range_cons (start := 748) (count := 19) block_0748 (range_cons (start := 749) (count := 18) block_0749 (range_cons (start := 750) (count := 17) block_0750 (range_cons (start := 751) (count := 16) block_0751 (range_cons (start := 752) (count := 15) block_0752 (range_cons (start := 753) (count := 14) block_0753 (range_cons (start := 754) (count := 13) block_0754 (range_cons (start := 755) (count := 12) block_0755 (range_cons (start := 756) (count := 11) block_0756 (range_cons (start := 757) (count := 10) block_0757 (range_cons (start := 758) (count := 9) block_0758 (range_cons (start := 759) (count := 8) block_0759 (range_cons (start := 760) (count := 7) block_0760 (range_cons (start := 761) (count := 6) block_0761 (range_cons (start := 762) (count := 5) block_0762 (range_cons (start := 763) (count := 4) block_0763 (range_cons (start := 764) (count := 3) block_0764 (range_cons (start := 765) (count := 2) block_0765 (range_cons (start := 766) (count := 1) block_0766 (range_cons (start := 767) (count := 0) block_0767 (range_nil 768)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
