import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0768_decision : searchedAccepted ⟨3846, 2, 4016, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3846, 2, 4016, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0768 : accepted blocks[768]! = true :=
(congrArg accepted (show blocks[768]! = ⟨3846, 2, 4016, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3846, 2, 4016, .unchanged⟩).trans block_0768_decision)

#print axioms block_0768_decision
#print axioms block_0768

theorem block_0769_decision : searchedAccepted ⟨3848, 1, 4018, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3848, 1, 4018, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0769 : accepted blocks[769]! = true :=
(congrArg accepted (show blocks[769]! = ⟨3848, 1, 4018, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3848, 1, 4018, .unchanged⟩).trans block_0769_decision)

#print axioms block_0769_decision
#print axioms block_0769

theorem block_0770_decision : searchedAccepted ⟨3849, 2, 4019, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3849, 2, 4019, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0770 : accepted blocks[770]! = true :=
(congrArg accepted (show blocks[770]! = ⟨3849, 2, 4019, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3849, 2, 4019, .unchanged⟩).trans block_0770_decision)

#print axioms block_0770_decision
#print axioms block_0770

theorem block_0771_decision : searchedAccepted ⟨3851, 2, 4021, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3851, 2, 4021, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0771 : accepted blocks[771]! = true :=
(congrArg accepted (show blocks[771]! = ⟨3851, 2, 4021, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3851, 2, 4021, .unchanged⟩).trans block_0771_decision)

#print axioms block_0771_decision
#print axioms block_0771

theorem block_0772_decision : searchedAccepted ⟨3853, 24, 4023, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3853, 24, 4023, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0772 : accepted blocks[772]! = true :=
(congrArg accepted (show blocks[772]! = ⟨3853, 24, 4023, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3853, 24, 4023, .unchanged⟩).trans block_0772_decision)

#print axioms block_0772_decision
#print axioms block_0772

theorem block_0773_decision : searchedAccepted ⟨3877, 33, 4047, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3877, 33, 4047, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0773 : accepted blocks[773]! = true :=
(congrArg accepted (show blocks[773]! = ⟨3877, 33, 4047, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3877, 33, 4047, .deleteJump⟩).trans block_0773_decision)

#print axioms block_0773_decision
#print axioms block_0773

theorem block_0774_decision : searchedAccepted ⟨3910, 2, 4079, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3910, 2, 4079, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0774 : accepted blocks[774]! = true :=
(congrArg accepted (show blocks[774]! = ⟨3910, 2, 4079, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3910, 2, 4079, .unchanged⟩).trans block_0774_decision)

#print axioms block_0774_decision
#print axioms block_0774

theorem block_0775_decision : searchedAccepted ⟨3912, 24, 4081, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3912, 24, 4081, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0775 : accepted blocks[775]! = true :=
(congrArg accepted (show blocks[775]! = ⟨3912, 24, 4081, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3912, 24, 4081, .unchanged⟩).trans block_0775_decision)

#print axioms block_0775_decision
#print axioms block_0775

theorem block_0776_decision : searchedAccepted ⟨3936, 22, 4105, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3936, 22, 4105, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0776 : accepted blocks[776]! = true :=
(congrArg accepted (show blocks[776]! = ⟨3936, 22, 4105, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3936, 22, 4105, .deleteJump⟩).trans block_0776_decision)

#print axioms block_0776_decision
#print axioms block_0776

theorem block_0777_decision : searchedAccepted ⟨3958, 3, 4126, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3958, 3, 4126, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0777 : accepted blocks[777]! = true :=
(congrArg accepted (show blocks[777]! = ⟨3958, 3, 4126, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3958, 3, 4126, .unchanged⟩).trans block_0777_decision)

#print axioms block_0777_decision
#print axioms block_0777

theorem block_0778_decision : searchedAccepted ⟨3961, 3, 4129, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3961, 3, 4129, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0778 : accepted blocks[778]! = true :=
(congrArg accepted (show blocks[778]! = ⟨3961, 3, 4129, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3961, 3, 4129, .unchanged⟩).trans block_0778_decision)

#print axioms block_0778_decision
#print axioms block_0778

theorem block_0779_decision : searchedAccepted ⟨3964, 1, 4132, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3964, 1, 4132, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0779 : accepted blocks[779]! = true :=
(congrArg accepted (show blocks[779]! = ⟨3964, 1, 4132, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3964, 1, 4132, .deleteJump⟩).trans block_0779_decision)

#print axioms block_0779_decision
#print axioms block_0779

theorem block_0780_decision : searchedAccepted ⟨3965, 2, 4132, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3965, 2, 4132, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0780 : accepted blocks[780]! = true :=
(congrArg accepted (show blocks[780]! = ⟨3965, 2, 4132, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3965, 2, 4132, .unchanged⟩).trans block_0780_decision)

#print axioms block_0780_decision
#print axioms block_0780

theorem block_0781_decision : searchedAccepted ⟨3967, 3, 242, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3967, 3, 242, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0781 : accepted blocks[781]! = true :=
(congrArg accepted (show blocks[781]! = ⟨3967, 3, 242, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3967, 3, 242, .unchanged⟩).trans block_0781_decision)

#print axioms block_0781_decision
#print axioms block_0781

theorem block_0782_decision : searchedAccepted ⟨3970, 5, 245, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3970, 5, 245, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0782 : accepted blocks[782]! = true :=
(congrArg accepted (show blocks[782]! = ⟨3970, 5, 245, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3970, 5, 245, .deleteJump⟩).trans block_0782_decision)

#print axioms block_0782_decision
#print axioms block_0782

theorem block_0783_decision : searchedAccepted ⟨3975, 1, 1543, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3975, 1, 1543, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0783 : accepted blocks[783]! = true :=
(congrArg accepted (show blocks[783]! = ⟨3975, 1, 1543, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨3975, 1, 1543, .insertJump⟩).trans block_0783_decision)

#print axioms block_0783_decision
#print axioms block_0783

theorem block_0784_decision : searchedAccepted ⟨3976, 3, 249, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3976, 3, 249, .complement⟩).symm.trans (by decide +kernel)

theorem block_0784 : accepted blocks[784]! = true :=
(congrArg accepted (show blocks[784]! = ⟨3976, 3, 249, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3976, 3, 249, .complement⟩).trans block_0784_decision)

#print axioms block_0784_decision
#print axioms block_0784

theorem block_0785_decision : searchedAccepted ⟨3979, 2, 1268, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3979, 2, 1268, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0785 : accepted blocks[785]! = true :=
(congrArg accepted (show blocks[785]! = ⟨3979, 2, 1268, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3979, 2, 1268, .unchanged⟩).trans block_0785_decision)

#print axioms block_0785_decision
#print axioms block_0785

theorem block_0786_decision : searchedAccepted ⟨3981, 2, 1270, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3981, 2, 1270, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0786 : accepted blocks[786]! = true :=
(congrArg accepted (show blocks[786]! = ⟨3981, 2, 1270, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3981, 2, 1270, .deleteJump⟩).trans block_0786_decision)

#print axioms block_0786_decision
#print axioms block_0786

theorem block_0787_decision : searchedAccepted ⟨3983, 2, 1859, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3983, 2, 1859, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0787 : accepted blocks[787]! = true :=
(congrArg accepted (show blocks[787]! = ⟨3983, 2, 1859, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3983, 2, 1859, .unchanged⟩).trans block_0787_decision)

#print axioms block_0787_decision
#print axioms block_0787

theorem block_0788_decision : searchedAccepted ⟨3985, 2, 1861, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3985, 2, 1861, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0788 : accepted blocks[788]! = true :=
(congrArg accepted (show blocks[788]! = ⟨3985, 2, 1861, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3985, 2, 1861, .unchanged⟩).trans block_0788_decision)

#print axioms block_0788_decision
#print axioms block_0788

theorem block_0789_decision : searchedAccepted ⟨3987, 2, 1989, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3987, 2, 1989, .complement⟩).symm.trans (by decide +kernel)

theorem block_0789 : accepted blocks[789]! = true :=
(congrArg accepted (show blocks[789]! = ⟨3987, 2, 1989, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3987, 2, 1989, .complement⟩).trans block_0789_decision)

#print axioms block_0789_decision
#print axioms block_0789

theorem block_0790_decision : searchedAccepted ⟨3989, 2, 2070, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3989, 2, 2070, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0790 : accepted blocks[790]! = true :=
(congrArg accepted (show blocks[790]! = ⟨3989, 2, 2070, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3989, 2, 2070, .unchanged⟩).trans block_0790_decision)

#print axioms block_0790_decision
#print axioms block_0790

theorem block_0791_decision : searchedAccepted ⟨3991, 2, 1991, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3991, 2, 1991, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0791 : accepted blocks[791]! = true :=
(congrArg accepted (show blocks[791]! = ⟨3991, 2, 1991, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3991, 2, 1991, .unchanged⟩).trans block_0791_decision)

#print axioms block_0791_decision
#print axioms block_0791

theorem block_0792_decision : searchedAccepted ⟨3993, 2, 1993, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3993, 2, 1993, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0792 : accepted blocks[792]! = true :=
(congrArg accepted (show blocks[792]! = ⟨3993, 2, 1993, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3993, 2, 1993, .unchanged⟩).trans block_0792_decision)

#print axioms block_0792_decision
#print axioms block_0792

theorem block_0793_decision : searchedAccepted ⟨3995, 2, 4134, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3995, 2, 4134, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0793 : accepted blocks[793]! = true :=
(congrArg accepted (show blocks[793]! = ⟨3995, 2, 4134, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3995, 2, 4134, .unchanged⟩).trans block_0793_decision)

#print axioms block_0793_decision
#print axioms block_0793

theorem block_0794_decision : searchedAccepted ⟨3997, 2, 4136, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3997, 2, 4136, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0794 : accepted blocks[794]! = true :=
(congrArg accepted (show blocks[794]! = ⟨3997, 2, 4136, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3997, 2, 4136, .deleteJump⟩).trans block_0794_decision)

#print axioms block_0794_decision
#print axioms block_0794

theorem block_0795_decision : searchedAccepted ⟨3999, 1, 4137, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3999, 1, 4137, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0795 : accepted blocks[795]! = true :=
(congrArg accepted (show blocks[795]! = ⟨3999, 1, 4137, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3999, 1, 4137, .unchanged⟩).trans block_0795_decision)

#print axioms block_0795_decision
#print axioms block_0795

theorem block_0796_decision : searchedAccepted ⟨4000, 2, 4138, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4000, 2, 4138, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0796 : accepted blocks[796]! = true :=
(congrArg accepted (show blocks[796]! = ⟨4000, 2, 4138, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4000, 2, 4138, .unchanged⟩).trans block_0796_decision)

#print axioms block_0796_decision
#print axioms block_0796

theorem block_0797_decision : searchedAccepted ⟨4002, 2, 4140, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4002, 2, 4140, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0797 : accepted blocks[797]! = true :=
(congrArg accepted (show blocks[797]! = ⟨4002, 2, 4140, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4002, 2, 4140, .unchanged⟩).trans block_0797_decision)

#print axioms block_0797_decision
#print axioms block_0797

theorem block_0798_decision : searchedAccepted ⟨4004, 2, 4142, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4004, 2, 4142, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0798 : accepted blocks[798]! = true :=
(congrArg accepted (show blocks[798]! = ⟨4004, 2, 4142, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4004, 2, 4142, .deleteJump⟩).trans block_0798_decision)

#print axioms block_0798_decision
#print axioms block_0798

theorem block_0799_decision : searchedAccepted ⟨4006, 1, 4143, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4006, 1, 4143, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0799 : accepted blocks[799]! = true :=
(congrArg accepted (show blocks[799]! = ⟨4006, 1, 4143, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4006, 1, 4143, .unchanged⟩).trans block_0799_decision)

#print axioms block_0799_decision
#print axioms block_0799

theorem group_24 : checkedRange 768 32 :=
  (range_cons (start := 768) (count := 31) block_0768 (range_cons (start := 769) (count := 30) block_0769 (range_cons (start := 770) (count := 29) block_0770 (range_cons (start := 771) (count := 28) block_0771 (range_cons (start := 772) (count := 27) block_0772 (range_cons (start := 773) (count := 26) block_0773 (range_cons (start := 774) (count := 25) block_0774 (range_cons (start := 775) (count := 24) block_0775 (range_cons (start := 776) (count := 23) block_0776 (range_cons (start := 777) (count := 22) block_0777 (range_cons (start := 778) (count := 21) block_0778 (range_cons (start := 779) (count := 20) block_0779 (range_cons (start := 780) (count := 19) block_0780 (range_cons (start := 781) (count := 18) block_0781 (range_cons (start := 782) (count := 17) block_0782 (range_cons (start := 783) (count := 16) block_0783 (range_cons (start := 784) (count := 15) block_0784 (range_cons (start := 785) (count := 14) block_0785 (range_cons (start := 786) (count := 13) block_0786 (range_cons (start := 787) (count := 12) block_0787 (range_cons (start := 788) (count := 11) block_0788 (range_cons (start := 789) (count := 10) block_0789 (range_cons (start := 790) (count := 9) block_0790 (range_cons (start := 791) (count := 8) block_0791 (range_cons (start := 792) (count := 7) block_0792 (range_cons (start := 793) (count := 6) block_0793 (range_cons (start := 794) (count := 5) block_0794 (range_cons (start := 795) (count := 4) block_0795 (range_cons (start := 796) (count := 3) block_0796 (range_cons (start := 797) (count := 2) block_0797 (range_cons (start := 798) (count := 1) block_0798 (range_cons (start := 799) (count := 0) block_0799 (range_nil 800)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
