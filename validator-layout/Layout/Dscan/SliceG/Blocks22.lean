import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 704–735.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0704 : accepted blocks[704]! = true :=
  (congrArg accepted (show blocks[704]! = ⟨3657, 1, 905, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3657, 1, 905, .complement⟩).trans (by decide +kernel))
theorem block_0705 : accepted blocks[705]! = true :=
  (congrArg accepted (show blocks[705]! = ⟨3658, 3, 3929, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3658, 3, 3929, .unchanged⟩).trans (by decide +kernel))
theorem block_0706 : accepted blocks[706]! = true :=
  (congrArg accepted (show blocks[706]! = ⟨3661, 1, 3932, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3661, 1, 3932, .unchanged⟩).trans (by decide +kernel))
theorem block_0707 : accepted blocks[707]! = true :=
  (congrArg accepted (show blocks[707]! = ⟨3662, 2, 906, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3662, 2, 906, .unchanged⟩).trans (by decide +kernel))
theorem block_0708 : accepted blocks[708]! = true :=
  (congrArg accepted (show blocks[708]! = ⟨3664, 2, 236, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3664, 2, 236, .complement⟩).trans (by decide +kernel))
theorem block_0709 : accepted blocks[709]! = true :=
  (congrArg accepted (show blocks[709]! = ⟨3666, 3, 984, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3666, 3, 984, .unchanged⟩).trans (by decide +kernel))
theorem block_0710 : accepted blocks[710]! = true :=
  (congrArg accepted (show blocks[710]! = ⟨3669, 1, 987, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3669, 1, 987, .unchanged⟩).trans (by decide +kernel))
theorem block_0711 : accepted blocks[711]! = true :=
  (congrArg accepted (show blocks[711]! = ⟨3670, 1, 3933, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3670, 1, 3933, .unchanged⟩).trans (by decide +kernel))
theorem block_0712 : accepted blocks[712]! = true :=
  (congrArg accepted (show blocks[712]! = ⟨3671, 6, 3934, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨3671, 6, 3934, .insertJump⟩).trans (by decide +kernel))
theorem block_0713 : accepted blocks[713]! = true :=
  (congrArg accepted (show blocks[713]! = ⟨3677, 1, 769, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3677, 1, 769, .unchanged⟩).trans (by decide +kernel))
theorem block_0714 : accepted blocks[714]! = true :=
  (congrArg accepted (show blocks[714]! = ⟨3678, 2, 770, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3678, 2, 770, .deleteJump⟩).trans (by decide +kernel))
theorem block_0715 : accepted blocks[715]! = true :=
  (congrArg accepted (show blocks[715]! = ⟨3680, 1, 3941, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3680, 1, 3941, .unchanged⟩).trans (by decide +kernel))
theorem block_0716 : accepted blocks[716]! = true :=
  (congrArg accepted (show blocks[716]! = ⟨3681, 2, 1782, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3681, 2, 1782, .unchanged⟩).trans (by decide +kernel))
theorem block_0717 : accepted blocks[717]! = true :=
  (congrArg accepted (show blocks[717]! = ⟨3683, 3, 1784, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3683, 3, 1784, .complement⟩).trans (by decide +kernel))
theorem block_0718 : accepted blocks[718]! = true :=
  (congrArg accepted (show blocks[718]! = ⟨3686, 3, 3942, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3686, 3, 3942, .unchanged⟩).trans (by decide +kernel))
theorem block_0719 : accepted blocks[719]! = true :=
  (congrArg accepted (show blocks[719]! = ⟨3689, 1, 3945, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3689, 1, 3945, .unchanged⟩).trans (by decide +kernel))
theorem block_0720 : accepted blocks[720]! = true :=
  (congrArg accepted (show blocks[720]! = ⟨3690, 8, 1787, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3690, 8, 1787, .unchanged⟩).trans (by decide +kernel))
theorem block_0721 : accepted blocks[721]! = true :=
  (congrArg accepted (show blocks[721]! = ⟨3698, 2, 1795, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3698, 2, 1795, .unchanged⟩).trans (by decide +kernel))
theorem block_0722 : accepted blocks[722]! = true :=
  (congrArg accepted (show blocks[722]! = ⟨3700, 1, 1797, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3700, 1, 1797, .unchanged⟩).trans (by decide +kernel))
theorem block_0723 : accepted blocks[723]! = true :=
  (congrArg accepted (show blocks[723]! = ⟨3701, 2, 1798, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3701, 2, 1798, .unchanged⟩).trans (by decide +kernel))
theorem block_0724 : accepted blocks[724]! = true :=
  (congrArg accepted (show blocks[724]! = ⟨3703, 1, 1800, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3703, 1, 1800, .complement⟩).trans (by decide +kernel))
theorem block_0725 : accepted blocks[725]! = true :=
  (congrArg accepted (show blocks[725]! = ⟨3704, 2, 2359, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨3704, 2, 2359, .insertJump⟩).trans (by decide +kernel))
theorem block_0726 : accepted blocks[726]! = true :=
  (congrArg accepted (show blocks[726]! = ⟨3706, 1, 1801, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3706, 1, 1801, .complement⟩).trans (by decide +kernel))
theorem block_0727 : accepted blocks[727]! = true :=
  (congrArg accepted (show blocks[727]! = ⟨3707, 2, 3946, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨3707, 2, 3946, .insertJump⟩).trans (by decide +kernel))
theorem block_0728 : accepted blocks[728]! = true :=
  (congrArg accepted (show blocks[728]! = ⟨3709, 1, 1802, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3709, 1, 1802, .complement⟩).trans (by decide +kernel))
theorem block_0729 : accepted blocks[729]! = true :=
  (congrArg accepted (show blocks[729]! = ⟨3710, 2, 3949, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨3710, 2, 3949, .insertJump⟩).trans (by decide +kernel))
theorem block_0730 : accepted blocks[730]! = true :=
  (congrArg accepted (show blocks[730]! = ⟨3712, 1, 1803, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3712, 1, 1803, .complement⟩).trans (by decide +kernel))
theorem block_0731 : accepted blocks[731]! = true :=
  (congrArg accepted (show blocks[731]! = ⟨3713, 3, 3952, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3713, 3, 3952, .unchanged⟩).trans (by decide +kernel))
theorem block_0732 : accepted blocks[732]! = true :=
  (congrArg accepted (show blocks[732]! = ⟨3716, 1, 3955, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3716, 1, 3955, .unchanged⟩).trans (by decide +kernel))
theorem block_0733 : accepted blocks[733]! = true :=
  (congrArg accepted (show blocks[733]! = ⟨3717, 1, 1804, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3717, 1, 1804, .deleteJump⟩).trans (by decide +kernel))
theorem block_0734 : accepted blocks[734]! = true :=
  (congrArg accepted (show blocks[734]! = ⟨3718, 1, 1804, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3718, 1, 1804, .unchanged⟩).trans (by decide +kernel))
theorem block_0735 : accepted blocks[735]! = true :=
  (congrArg accepted (show blocks[735]! = ⟨3719, 3, 771, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3719, 3, 771, .complement⟩).trans (by decide +kernel))

theorem group_22 : checkedRange 704 32 :=
  (range_cons (start := 704) (count := 31) block_0704 (range_cons (start := 705) (count := 30) block_0705 (range_cons (start := 706) (count := 29) block_0706 (range_cons (start := 707) (count := 28) block_0707 (range_cons (start := 708) (count := 27) block_0708 (range_cons (start := 709) (count := 26) block_0709 (range_cons (start := 710) (count := 25) block_0710 (range_cons (start := 711) (count := 24) block_0711 (range_cons (start := 712) (count := 23) block_0712 (range_cons (start := 713) (count := 22) block_0713 (range_cons (start := 714) (count := 21) block_0714 (range_cons (start := 715) (count := 20) block_0715 (range_cons (start := 716) (count := 19) block_0716 (range_cons (start := 717) (count := 18) block_0717 (range_cons (start := 718) (count := 17) block_0718 (range_cons (start := 719) (count := 16) block_0719 (range_cons (start := 720) (count := 15) block_0720 (range_cons (start := 721) (count := 14) block_0721 (range_cons (start := 722) (count := 13) block_0722 (range_cons (start := 723) (count := 12) block_0723 (range_cons (start := 724) (count := 11) block_0724 (range_cons (start := 725) (count := 10) block_0725 (range_cons (start := 726) (count := 9) block_0726 (range_cons (start := 727) (count := 8) block_0727 (range_cons (start := 728) (count := 7) block_0728 (range_cons (start := 729) (count := 6) block_0729 (range_cons (start := 730) (count := 5) block_0730 (range_cons (start := 731) (count := 4) block_0731 (range_cons (start := 732) (count := 3) block_0732 (range_cons (start := 733) (count := 2) block_0733 (range_cons (start := 734) (count := 1) block_0734 (range_cons (start := 735) (count := 0) block_0735 (range_nil 736)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
