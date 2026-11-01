import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 736–767.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0736 : accepted blocks[736]! = true :=
  (congrArg accepted (show blocks[736]! = ⟨3722, 3, 3956, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3722, 3, 3956, .unchanged⟩).trans (by decide +kernel))
theorem block_0737 : accepted blocks[737]! = true :=
  (congrArg accepted (show blocks[737]! = ⟨3725, 1, 3959, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3725, 1, 3959, .unchanged⟩).trans (by decide +kernel))
theorem block_0738 : accepted blocks[738]! = true :=
  (congrArg accepted (show blocks[738]! = ⟨3726, 2, 774, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3726, 2, 774, .unchanged⟩).trans (by decide +kernel))
theorem block_0739 : accepted blocks[739]! = true :=
  (congrArg accepted (show blocks[739]! = ⟨3728, 2, 238, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3728, 2, 238, .complement⟩).trans (by decide +kernel))
theorem block_0740 : accepted blocks[740]! = true :=
  (congrArg accepted (show blocks[740]! = ⟨3730, 32, 1395, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3730, 32, 1395, .unchanged⟩).trans (by decide +kernel))
theorem block_0741 : accepted blocks[741]! = true :=
  (congrArg accepted (show blocks[741]! = ⟨3762, 19, 1427, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3762, 19, 1427, .complement⟩).trans (by decide +kernel))
theorem block_0742 : accepted blocks[742]! = true :=
  (congrArg accepted (show blocks[742]! = ⟨3781, 3, 3960, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3781, 3, 3960, .unchanged⟩).trans (by decide +kernel))
theorem block_0743 : accepted blocks[743]! = true :=
  (congrArg accepted (show blocks[743]! = ⟨3784, 1, 3963, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3784, 1, 3963, .unchanged⟩).trans (by decide +kernel))
theorem block_0744 : accepted blocks[744]! = true :=
  (congrArg accepted (show blocks[744]! = ⟨3785, 3, 1446, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3785, 3, 1446, .unchanged⟩).trans (by decide +kernel))
theorem block_0745 : accepted blocks[745]! = true :=
  (congrArg accepted (show blocks[745]! = ⟨3788, 2, 240, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3788, 2, 240, .complement⟩).trans (by decide +kernel))
theorem block_0746 : accepted blocks[746]! = true :=
  (congrArg accepted (show blocks[746]! = ⟨3790, 2, 3964, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3790, 2, 3964, .unchanged⟩).trans (by decide +kernel))
theorem block_0747 : accepted blocks[747]! = true :=
  (congrArg accepted (show blocks[747]! = ⟨3792, 4, 3966, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3792, 4, 3966, .unchanged⟩).trans (by decide +kernel))
theorem block_0748 : accepted blocks[748]! = true :=
  (congrArg accepted (show blocks[748]! = ⟨3796, 6, 3970, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3796, 6, 3970, .unchanged⟩).trans (by decide +kernel))
theorem block_0749 : accepted blocks[749]! = true :=
  (congrArg accepted (show blocks[749]! = ⟨3802, 3, 3976, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3802, 3, 3976, .deleteJump⟩).trans (by decide +kernel))
theorem block_0750 : accepted blocks[750]! = true :=
  (congrArg accepted (show blocks[750]! = ⟨3805, 2, 3978, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3805, 2, 3978, .unchanged⟩).trans (by decide +kernel))
theorem block_0751 : accepted blocks[751]! = true :=
  (congrArg accepted (show blocks[751]! = ⟨3807, 1, 3980, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3807, 1, 3980, .unchanged⟩).trans (by decide +kernel))
theorem block_0752 : accepted blocks[752]! = true :=
  (congrArg accepted (show blocks[752]! = ⟨3808, 4, 3981, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3808, 4, 3981, .unchanged⟩).trans (by decide +kernel))
theorem block_0753 : accepted blocks[753]! = true :=
  (congrArg accepted (show blocks[753]! = ⟨3812, 3, 3985, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3812, 3, 3985, .deleteJump⟩).trans (by decide +kernel))
theorem block_0754 : accepted blocks[754]! = true :=
  (congrArg accepted (show blocks[754]! = ⟨3815, 1, 3987, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3815, 1, 3987, .unchanged⟩).trans (by decide +kernel))
theorem block_0755 : accepted blocks[755]! = true :=
  (congrArg accepted (show blocks[755]! = ⟨3816, 2, 3988, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3816, 2, 3988, .unchanged⟩).trans (by decide +kernel))
theorem block_0756 : accepted blocks[756]! = true :=
  (congrArg accepted (show blocks[756]! = ⟨3818, 1, 3990, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3818, 1, 3990, .unchanged⟩).trans (by decide +kernel))
theorem block_0757 : accepted blocks[757]! = true :=
  (congrArg accepted (show blocks[757]! = ⟨3819, 4, 3991, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3819, 4, 3991, .unchanged⟩).trans (by decide +kernel))
theorem block_0758 : accepted blocks[758]! = true :=
  (congrArg accepted (show blocks[758]! = ⟨3823, 3, 3995, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3823, 3, 3995, .deleteJump⟩).trans (by decide +kernel))
theorem block_0759 : accepted blocks[759]! = true :=
  (congrArg accepted (show blocks[759]! = ⟨3826, 2, 3997, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3826, 2, 3997, .deleteJump⟩).trans (by decide +kernel))
theorem block_0760 : accepted blocks[760]! = true :=
  (congrArg accepted (show blocks[760]! = ⟨3828, 1, 3998, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3828, 1, 3998, .unchanged⟩).trans (by decide +kernel))
theorem block_0761 : accepted blocks[761]! = true :=
  (congrArg accepted (show blocks[761]! = ⟨3829, 3, 3999, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3829, 3, 3999, .unchanged⟩).trans (by decide +kernel))
theorem block_0762 : accepted blocks[762]! = true :=
  (congrArg accepted (show blocks[762]! = ⟨3832, 6, 4002, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3832, 6, 4002, .unchanged⟩).trans (by decide +kernel))
theorem block_0763 : accepted blocks[763]! = true :=
  (congrArg accepted (show blocks[763]! = ⟨3838, 1, 4008, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3838, 1, 4008, .unchanged⟩).trans (by decide +kernel))
theorem block_0764 : accepted blocks[764]! = true :=
  (congrArg accepted (show blocks[764]! = ⟨3839, 2, 4009, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3839, 2, 4009, .unchanged⟩).trans (by decide +kernel))
theorem block_0765 : accepted blocks[765]! = true :=
  (congrArg accepted (show blocks[765]! = ⟨3841, 2, 4011, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3841, 2, 4011, .unchanged⟩).trans (by decide +kernel))
theorem block_0766 : accepted blocks[766]! = true :=
  (congrArg accepted (show blocks[766]! = ⟨3843, 1, 4013, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3843, 1, 4013, .unchanged⟩).trans (by decide +kernel))
theorem block_0767 : accepted blocks[767]! = true :=
  (congrArg accepted (show blocks[767]! = ⟨3844, 2, 4014, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3844, 2, 4014, .unchanged⟩).trans (by decide +kernel))

theorem group_23 : checkedRange 736 32 :=
  (range_cons (start := 736) (count := 31) block_0736 (range_cons (start := 737) (count := 30) block_0737 (range_cons (start := 738) (count := 29) block_0738 (range_cons (start := 739) (count := 28) block_0739 (range_cons (start := 740) (count := 27) block_0740 (range_cons (start := 741) (count := 26) block_0741 (range_cons (start := 742) (count := 25) block_0742 (range_cons (start := 743) (count := 24) block_0743 (range_cons (start := 744) (count := 23) block_0744 (range_cons (start := 745) (count := 22) block_0745 (range_cons (start := 746) (count := 21) block_0746 (range_cons (start := 747) (count := 20) block_0747 (range_cons (start := 748) (count := 19) block_0748 (range_cons (start := 749) (count := 18) block_0749 (range_cons (start := 750) (count := 17) block_0750 (range_cons (start := 751) (count := 16) block_0751 (range_cons (start := 752) (count := 15) block_0752 (range_cons (start := 753) (count := 14) block_0753 (range_cons (start := 754) (count := 13) block_0754 (range_cons (start := 755) (count := 12) block_0755 (range_cons (start := 756) (count := 11) block_0756 (range_cons (start := 757) (count := 10) block_0757 (range_cons (start := 758) (count := 9) block_0758 (range_cons (start := 759) (count := 8) block_0759 (range_cons (start := 760) (count := 7) block_0760 (range_cons (start := 761) (count := 6) block_0761 (range_cons (start := 762) (count := 5) block_0762 (range_cons (start := 763) (count := 4) block_0763 (range_cons (start := 764) (count := 3) block_0764 (range_cons (start := 765) (count := 2) block_0765 (range_cons (start := 766) (count := 1) block_0766 (range_cons (start := 767) (count := 0) block_0767 (range_nil 768)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
