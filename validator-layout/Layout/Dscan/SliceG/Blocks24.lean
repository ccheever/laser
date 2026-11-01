import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 768–799.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0768 : accepted blocks[768]! = true :=
  (congrArg accepted (show blocks[768]! = ⟨3846, 2, 4016, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3846, 2, 4016, .unchanged⟩).trans (by decide +kernel))
theorem block_0769 : accepted blocks[769]! = true :=
  (congrArg accepted (show blocks[769]! = ⟨3848, 1, 4018, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3848, 1, 4018, .unchanged⟩).trans (by decide +kernel))
theorem block_0770 : accepted blocks[770]! = true :=
  (congrArg accepted (show blocks[770]! = ⟨3849, 2, 4019, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3849, 2, 4019, .unchanged⟩).trans (by decide +kernel))
theorem block_0771 : accepted blocks[771]! = true :=
  (congrArg accepted (show blocks[771]! = ⟨3851, 2, 4021, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3851, 2, 4021, .unchanged⟩).trans (by decide +kernel))
theorem block_0772 : accepted blocks[772]! = true :=
  (congrArg accepted (show blocks[772]! = ⟨3853, 24, 4023, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3853, 24, 4023, .unchanged⟩).trans (by decide +kernel))
theorem block_0773 : accepted blocks[773]! = true :=
  (congrArg accepted (show blocks[773]! = ⟨3877, 33, 4047, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3877, 33, 4047, .deleteJump⟩).trans (by decide +kernel))
theorem block_0774 : accepted blocks[774]! = true :=
  (congrArg accepted (show blocks[774]! = ⟨3910, 2, 4079, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3910, 2, 4079, .unchanged⟩).trans (by decide +kernel))
theorem block_0775 : accepted blocks[775]! = true :=
  (congrArg accepted (show blocks[775]! = ⟨3912, 24, 4081, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3912, 24, 4081, .unchanged⟩).trans (by decide +kernel))
theorem block_0776 : accepted blocks[776]! = true :=
  (congrArg accepted (show blocks[776]! = ⟨3936, 22, 4105, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3936, 22, 4105, .deleteJump⟩).trans (by decide +kernel))
theorem block_0777 : accepted blocks[777]! = true :=
  (congrArg accepted (show blocks[777]! = ⟨3958, 3, 4126, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3958, 3, 4126, .unchanged⟩).trans (by decide +kernel))
theorem block_0778 : accepted blocks[778]! = true :=
  (congrArg accepted (show blocks[778]! = ⟨3961, 3, 4129, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3961, 3, 4129, .unchanged⟩).trans (by decide +kernel))
theorem block_0779 : accepted blocks[779]! = true :=
  (congrArg accepted (show blocks[779]! = ⟨3964, 1, 4132, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3964, 1, 4132, .deleteJump⟩).trans (by decide +kernel))
theorem block_0780 : accepted blocks[780]! = true :=
  (congrArg accepted (show blocks[780]! = ⟨3965, 2, 4132, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3965, 2, 4132, .unchanged⟩).trans (by decide +kernel))
theorem block_0781 : accepted blocks[781]! = true :=
  (congrArg accepted (show blocks[781]! = ⟨3967, 3, 242, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3967, 3, 242, .unchanged⟩).trans (by decide +kernel))
theorem block_0782 : accepted blocks[782]! = true :=
  (congrArg accepted (show blocks[782]! = ⟨3970, 5, 245, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3970, 5, 245, .deleteJump⟩).trans (by decide +kernel))
theorem block_0783 : accepted blocks[783]! = true :=
  (congrArg accepted (show blocks[783]! = ⟨3975, 1, 1543, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨3975, 1, 1543, .insertJump⟩).trans (by decide +kernel))
theorem block_0784 : accepted blocks[784]! = true :=
  (congrArg accepted (show blocks[784]! = ⟨3976, 3, 249, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3976, 3, 249, .complement⟩).trans (by decide +kernel))
theorem block_0785 : accepted blocks[785]! = true :=
  (congrArg accepted (show blocks[785]! = ⟨3979, 2, 1268, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3979, 2, 1268, .unchanged⟩).trans (by decide +kernel))
theorem block_0786 : accepted blocks[786]! = true :=
  (congrArg accepted (show blocks[786]! = ⟨3981, 2, 1270, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3981, 2, 1270, .deleteJump⟩).trans (by decide +kernel))
theorem block_0787 : accepted blocks[787]! = true :=
  (congrArg accepted (show blocks[787]! = ⟨3983, 2, 1859, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3983, 2, 1859, .unchanged⟩).trans (by decide +kernel))
theorem block_0788 : accepted blocks[788]! = true :=
  (congrArg accepted (show blocks[788]! = ⟨3985, 2, 1861, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3985, 2, 1861, .unchanged⟩).trans (by decide +kernel))
theorem block_0789 : accepted blocks[789]! = true :=
  (congrArg accepted (show blocks[789]! = ⟨3987, 2, 1989, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3987, 2, 1989, .complement⟩).trans (by decide +kernel))
theorem block_0790 : accepted blocks[790]! = true :=
  (congrArg accepted (show blocks[790]! = ⟨3989, 2, 2070, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3989, 2, 2070, .unchanged⟩).trans (by decide +kernel))
theorem block_0791 : accepted blocks[791]! = true :=
  (congrArg accepted (show blocks[791]! = ⟨3991, 2, 1991, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3991, 2, 1991, .unchanged⟩).trans (by decide +kernel))
theorem block_0792 : accepted blocks[792]! = true :=
  (congrArg accepted (show blocks[792]! = ⟨3993, 2, 1993, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3993, 2, 1993, .unchanged⟩).trans (by decide +kernel))
theorem block_0793 : accepted blocks[793]! = true :=
  (congrArg accepted (show blocks[793]! = ⟨3995, 2, 4134, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3995, 2, 4134, .unchanged⟩).trans (by decide +kernel))
theorem block_0794 : accepted blocks[794]! = true :=
  (congrArg accepted (show blocks[794]! = ⟨3997, 2, 4136, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3997, 2, 4136, .deleteJump⟩).trans (by decide +kernel))
theorem block_0795 : accepted blocks[795]! = true :=
  (congrArg accepted (show blocks[795]! = ⟨3999, 1, 4137, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3999, 1, 4137, .unchanged⟩).trans (by decide +kernel))
theorem block_0796 : accepted blocks[796]! = true :=
  (congrArg accepted (show blocks[796]! = ⟨4000, 2, 4138, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4000, 2, 4138, .unchanged⟩).trans (by decide +kernel))
theorem block_0797 : accepted blocks[797]! = true :=
  (congrArg accepted (show blocks[797]! = ⟨4002, 2, 4140, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4002, 2, 4140, .unchanged⟩).trans (by decide +kernel))
theorem block_0798 : accepted blocks[798]! = true :=
  (congrArg accepted (show blocks[798]! = ⟨4004, 2, 4142, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4004, 2, 4142, .deleteJump⟩).trans (by decide +kernel))
theorem block_0799 : accepted blocks[799]! = true :=
  (congrArg accepted (show blocks[799]! = ⟨4006, 1, 4143, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4006, 1, 4143, .unchanged⟩).trans (by decide +kernel))

theorem group_24 : checkedRange 768 32 :=
  (range_cons (start := 768) (count := 31) block_0768 (range_cons (start := 769) (count := 30) block_0769 (range_cons (start := 770) (count := 29) block_0770 (range_cons (start := 771) (count := 28) block_0771 (range_cons (start := 772) (count := 27) block_0772 (range_cons (start := 773) (count := 26) block_0773 (range_cons (start := 774) (count := 25) block_0774 (range_cons (start := 775) (count := 24) block_0775 (range_cons (start := 776) (count := 23) block_0776 (range_cons (start := 777) (count := 22) block_0777 (range_cons (start := 778) (count := 21) block_0778 (range_cons (start := 779) (count := 20) block_0779 (range_cons (start := 780) (count := 19) block_0780 (range_cons (start := 781) (count := 18) block_0781 (range_cons (start := 782) (count := 17) block_0782 (range_cons (start := 783) (count := 16) block_0783 (range_cons (start := 784) (count := 15) block_0784 (range_cons (start := 785) (count := 14) block_0785 (range_cons (start := 786) (count := 13) block_0786 (range_cons (start := 787) (count := 12) block_0787 (range_cons (start := 788) (count := 11) block_0788 (range_cons (start := 789) (count := 10) block_0789 (range_cons (start := 790) (count := 9) block_0790 (range_cons (start := 791) (count := 8) block_0791 (range_cons (start := 792) (count := 7) block_0792 (range_cons (start := 793) (count := 6) block_0793 (range_cons (start := 794) (count := 5) block_0794 (range_cons (start := 795) (count := 4) block_0795 (range_cons (start := 796) (count := 3) block_0796 (range_cons (start := 797) (count := 2) block_0797 (range_cons (start := 798) (count := 1) block_0798 (range_cons (start := 799) (count := 0) block_0799 (range_nil 800)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
