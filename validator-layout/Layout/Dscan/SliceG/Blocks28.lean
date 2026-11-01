import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 896–927.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0896 : accepted blocks[896]! = true :=
  (congrArg accepted (show blocks[896]! = ⟨4232, 3, 4256, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4232, 3, 4256, .unchanged⟩).trans (by decide +kernel))
theorem block_0897 : accepted blocks[897]! = true :=
  (congrArg accepted (show blocks[897]! = ⟨4235, 1, 4259, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨4235, 1, 4259, .insertJump⟩).trans (by decide +kernel))
theorem block_0898 : accepted blocks[898]! = true :=
  (congrArg accepted (show blocks[898]! = ⟨4236, 4, 285, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4236, 4, 285, .complement⟩).trans (by decide +kernel))
theorem block_0899 : accepted blocks[899]! = true :=
  (congrArg accepted (show blocks[899]! = ⟨4240, 3, 4261, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4240, 3, 4261, .unchanged⟩).trans (by decide +kernel))
theorem block_0900 : accepted blocks[900]! = true :=
  (congrArg accepted (show blocks[900]! = ⟨4243, 1, 4264, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4243, 1, 4264, .unchanged⟩).trans (by decide +kernel))
theorem block_0901 : accepted blocks[901]! = true :=
  (congrArg accepted (show blocks[901]! = ⟨4244, 2, 289, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4244, 2, 289, .complement⟩).trans (by decide +kernel))
theorem block_0902 : accepted blocks[902]! = true :=
  (congrArg accepted (show blocks[902]! = ⟨4246, 2, 1545, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4246, 2, 1545, .unchanged⟩).trans (by decide +kernel))
theorem block_0903 : accepted blocks[903]! = true :=
  (congrArg accepted (show blocks[903]! = ⟨4248, 1, 291, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4248, 1, 291, .unchanged⟩).trans (by decide +kernel))
theorem block_0904 : accepted blocks[904]! = true :=
  (congrArg accepted (show blocks[904]! = ⟨4249, 4, 292, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4249, 4, 292, .unchanged⟩).trans (by decide +kernel))
theorem block_0905 : accepted blocks[905]! = true :=
  (congrArg accepted (show blocks[905]! = ⟨4253, 1, 296, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4253, 1, 296, .unchanged⟩).trans (by decide +kernel))
theorem block_0906 : accepted blocks[906]! = true :=
  (congrArg accepted (show blocks[906]! = ⟨4254, 1, 297, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4254, 1, 297, .unchanged⟩).trans (by decide +kernel))
theorem block_0907 : accepted blocks[907]! = true :=
  (congrArg accepted (show blocks[907]! = ⟨4255, 1, 298, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4255, 1, 298, .unchanged⟩).trans (by decide +kernel))
theorem block_0908 : accepted blocks[908]! = true :=
  (congrArg accepted (show blocks[908]! = ⟨4256, 1, 299, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4256, 1, 299, .complement⟩).trans (by decide +kernel))
theorem block_0909 : accepted blocks[909]! = true :=
  (congrArg accepted (show blocks[909]! = ⟨4257, 5, 1252, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4257, 5, 1252, .unchanged⟩).trans (by decide +kernel))
theorem block_0910 : accepted blocks[910]! = true :=
  (congrArg accepted (show blocks[910]! = ⟨4262, 3, 300, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4262, 3, 300, .unchanged⟩).trans (by decide +kernel))
theorem block_0911 : accepted blocks[911]! = true :=
  (congrArg accepted (show blocks[911]! = ⟨4265, 2, 303, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4265, 2, 303, .unchanged⟩).trans (by decide +kernel))
theorem block_0912 : accepted blocks[912]! = true :=
  (congrArg accepted (show blocks[912]! = ⟨4267, 1, 305, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4267, 1, 305, .unchanged⟩).trans (by decide +kernel))
theorem block_0913 : accepted blocks[913]! = true :=
  (congrArg accepted (show blocks[913]! = ⟨4268, 2, 306, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4268, 2, 306, .unchanged⟩).trans (by decide +kernel))
theorem block_0914 : accepted blocks[914]! = true :=
  (congrArg accepted (show blocks[914]! = ⟨4270, 1, 308, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4270, 1, 308, .complement⟩).trans (by decide +kernel))
theorem block_0915 : accepted blocks[915]! = true :=
  (congrArg accepted (show blocks[915]! = ⟨4271, 4, 1257, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨4271, 4, 1257, .insertJump⟩).trans (by decide +kernel))
theorem block_0916 : accepted blocks[916]! = true :=
  (congrArg accepted (show blocks[916]! = ⟨4275, 1, 309, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4275, 1, 309, .unchanged⟩).trans (by decide +kernel))
theorem block_0917 : accepted blocks[917]! = true :=
  (congrArg accepted (show blocks[917]! = ⟨4276, 5, 310, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4276, 5, 310, .unchanged⟩).trans (by decide +kernel))
theorem block_0918 : accepted blocks[918]! = true :=
  (congrArg accepted (show blocks[918]! = ⟨4281, 4, 114, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4281, 4, 114, .complement⟩).trans (by decide +kernel))
theorem block_0919 : accepted blocks[919]! = true :=
  (congrArg accepted (show blocks[919]! = ⟨4285, 3, 1108, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4285, 3, 1108, .unchanged⟩).trans (by decide +kernel))
theorem block_0920 : accepted blocks[920]! = true :=
  (congrArg accepted (show blocks[920]! = ⟨4288, 4, 118, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4288, 4, 118, .complement⟩).trans (by decide +kernel))
theorem block_0921 : accepted blocks[921]! = true :=
  (congrArg accepted (show blocks[921]! = ⟨4292, 3, 1111, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4292, 3, 1111, .unchanged⟩).trans (by decide +kernel))
theorem block_0922 : accepted blocks[922]! = true :=
  (congrArg accepted (show blocks[922]! = ⟨4295, 15, 122, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4295, 15, 122, .unchanged⟩).trans (by decide +kernel))
theorem block_0923 : accepted blocks[923]! = true :=
  (congrArg accepted (show blocks[923]! = ⟨4310, 43, 137, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4310, 43, 137, .deleteJump⟩).trans (by decide +kernel))
theorem block_0924 : accepted blocks[924]! = true :=
  (congrArg accepted (show blocks[924]! = ⟨4353, 1, 179, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4353, 1, 179, .deleteJump⟩).trans (by decide +kernel))
theorem block_0925 : accepted blocks[925]! = true :=
  (congrArg accepted (show blocks[925]! = ⟨4354, 3, 988, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4354, 3, 988, .deleteJump⟩).trans (by decide +kernel))
theorem block_0926 : accepted blocks[926]! = true :=
  (congrArg accepted (show blocks[926]! = ⟨4357, 2, 990, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4357, 2, 990, .unchanged⟩).trans (by decide +kernel))
theorem block_0927 : accepted blocks[927]! = true :=
  (congrArg accepted (show blocks[927]! = ⟨4359, 1, 842, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4359, 1, 842, .unchanged⟩).trans (by decide +kernel))

theorem group_28 : checkedRange 896 32 :=
  (range_cons (start := 896) (count := 31) block_0896 (range_cons (start := 897) (count := 30) block_0897 (range_cons (start := 898) (count := 29) block_0898 (range_cons (start := 899) (count := 28) block_0899 (range_cons (start := 900) (count := 27) block_0900 (range_cons (start := 901) (count := 26) block_0901 (range_cons (start := 902) (count := 25) block_0902 (range_cons (start := 903) (count := 24) block_0903 (range_cons (start := 904) (count := 23) block_0904 (range_cons (start := 905) (count := 22) block_0905 (range_cons (start := 906) (count := 21) block_0906 (range_cons (start := 907) (count := 20) block_0907 (range_cons (start := 908) (count := 19) block_0908 (range_cons (start := 909) (count := 18) block_0909 (range_cons (start := 910) (count := 17) block_0910 (range_cons (start := 911) (count := 16) block_0911 (range_cons (start := 912) (count := 15) block_0912 (range_cons (start := 913) (count := 14) block_0913 (range_cons (start := 914) (count := 13) block_0914 (range_cons (start := 915) (count := 12) block_0915 (range_cons (start := 916) (count := 11) block_0916 (range_cons (start := 917) (count := 10) block_0917 (range_cons (start := 918) (count := 9) block_0918 (range_cons (start := 919) (count := 8) block_0919 (range_cons (start := 920) (count := 7) block_0920 (range_cons (start := 921) (count := 6) block_0921 (range_cons (start := 922) (count := 5) block_0922 (range_cons (start := 923) (count := 4) block_0923 (range_cons (start := 924) (count := 3) block_0924 (range_cons (start := 925) (count := 2) block_0925 (range_cons (start := 926) (count := 1) block_0926 (range_cons (start := 927) (count := 0) block_0927 (range_nil 928)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
