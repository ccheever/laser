import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0896_decision : searchedAccepted ⟨4232, 3, 4256, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4232, 3, 4256, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0896 : accepted blocks[896]! = true :=
(congrArg accepted (show blocks[896]! = ⟨4232, 3, 4256, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4232, 3, 4256, .unchanged⟩).trans block_0896_decision)

#print axioms block_0896_decision
#print axioms block_0896

theorem block_0897_decision : searchedAccepted ⟨4235, 1, 4259, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4235, 1, 4259, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0897 : accepted blocks[897]! = true :=
(congrArg accepted (show blocks[897]! = ⟨4235, 1, 4259, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨4235, 1, 4259, .insertJump⟩).trans block_0897_decision)

#print axioms block_0897_decision
#print axioms block_0897

theorem block_0898_decision : searchedAccepted ⟨4236, 4, 285, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4236, 4, 285, .complement⟩).symm.trans (by decide +kernel)

theorem block_0898 : accepted blocks[898]! = true :=
(congrArg accepted (show blocks[898]! = ⟨4236, 4, 285, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4236, 4, 285, .complement⟩).trans block_0898_decision)

#print axioms block_0898_decision
#print axioms block_0898

theorem block_0899_decision : searchedAccepted ⟨4240, 3, 4261, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4240, 3, 4261, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0899 : accepted blocks[899]! = true :=
(congrArg accepted (show blocks[899]! = ⟨4240, 3, 4261, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4240, 3, 4261, .unchanged⟩).trans block_0899_decision)

#print axioms block_0899_decision
#print axioms block_0899

theorem block_0900_decision : searchedAccepted ⟨4243, 1, 4264, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4243, 1, 4264, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0900 : accepted blocks[900]! = true :=
(congrArg accepted (show blocks[900]! = ⟨4243, 1, 4264, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4243, 1, 4264, .unchanged⟩).trans block_0900_decision)

#print axioms block_0900_decision
#print axioms block_0900

theorem block_0901_decision : searchedAccepted ⟨4244, 2, 289, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4244, 2, 289, .complement⟩).symm.trans (by decide +kernel)

theorem block_0901 : accepted blocks[901]! = true :=
(congrArg accepted (show blocks[901]! = ⟨4244, 2, 289, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4244, 2, 289, .complement⟩).trans block_0901_decision)

#print axioms block_0901_decision
#print axioms block_0901

theorem block_0902_decision : searchedAccepted ⟨4246, 2, 1545, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4246, 2, 1545, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0902 : accepted blocks[902]! = true :=
(congrArg accepted (show blocks[902]! = ⟨4246, 2, 1545, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4246, 2, 1545, .unchanged⟩).trans block_0902_decision)

#print axioms block_0902_decision
#print axioms block_0902

theorem block_0903_decision : searchedAccepted ⟨4248, 1, 291, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4248, 1, 291, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0903 : accepted blocks[903]! = true :=
(congrArg accepted (show blocks[903]! = ⟨4248, 1, 291, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4248, 1, 291, .unchanged⟩).trans block_0903_decision)

#print axioms block_0903_decision
#print axioms block_0903

theorem block_0904_decision : searchedAccepted ⟨4249, 4, 292, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4249, 4, 292, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0904 : accepted blocks[904]! = true :=
(congrArg accepted (show blocks[904]! = ⟨4249, 4, 292, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4249, 4, 292, .unchanged⟩).trans block_0904_decision)

#print axioms block_0904_decision
#print axioms block_0904

theorem block_0905_decision : searchedAccepted ⟨4253, 1, 296, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4253, 1, 296, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0905 : accepted blocks[905]! = true :=
(congrArg accepted (show blocks[905]! = ⟨4253, 1, 296, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4253, 1, 296, .unchanged⟩).trans block_0905_decision)

#print axioms block_0905_decision
#print axioms block_0905

theorem block_0906_decision : searchedAccepted ⟨4254, 1, 297, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4254, 1, 297, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0906 : accepted blocks[906]! = true :=
(congrArg accepted (show blocks[906]! = ⟨4254, 1, 297, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4254, 1, 297, .unchanged⟩).trans block_0906_decision)

#print axioms block_0906_decision
#print axioms block_0906

theorem block_0907_decision : searchedAccepted ⟨4255, 1, 298, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4255, 1, 298, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0907 : accepted blocks[907]! = true :=
(congrArg accepted (show blocks[907]! = ⟨4255, 1, 298, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4255, 1, 298, .unchanged⟩).trans block_0907_decision)

#print axioms block_0907_decision
#print axioms block_0907

theorem block_0908_decision : searchedAccepted ⟨4256, 1, 299, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4256, 1, 299, .complement⟩).symm.trans (by decide +kernel)

theorem block_0908 : accepted blocks[908]! = true :=
(congrArg accepted (show blocks[908]! = ⟨4256, 1, 299, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4256, 1, 299, .complement⟩).trans block_0908_decision)

#print axioms block_0908_decision
#print axioms block_0908

theorem block_0909_decision : searchedAccepted ⟨4257, 5, 1252, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4257, 5, 1252, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0909 : accepted blocks[909]! = true :=
(congrArg accepted (show blocks[909]! = ⟨4257, 5, 1252, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4257, 5, 1252, .unchanged⟩).trans block_0909_decision)

#print axioms block_0909_decision
#print axioms block_0909

theorem block_0910_decision : searchedAccepted ⟨4262, 3, 300, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4262, 3, 300, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0910 : accepted blocks[910]! = true :=
(congrArg accepted (show blocks[910]! = ⟨4262, 3, 300, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4262, 3, 300, .unchanged⟩).trans block_0910_decision)

#print axioms block_0910_decision
#print axioms block_0910

theorem block_0911_decision : searchedAccepted ⟨4265, 2, 303, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4265, 2, 303, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0911 : accepted blocks[911]! = true :=
(congrArg accepted (show blocks[911]! = ⟨4265, 2, 303, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4265, 2, 303, .unchanged⟩).trans block_0911_decision)

#print axioms block_0911_decision
#print axioms block_0911

theorem block_0912_decision : searchedAccepted ⟨4267, 1, 305, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4267, 1, 305, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0912 : accepted blocks[912]! = true :=
(congrArg accepted (show blocks[912]! = ⟨4267, 1, 305, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4267, 1, 305, .unchanged⟩).trans block_0912_decision)

#print axioms block_0912_decision
#print axioms block_0912

theorem block_0913_decision : searchedAccepted ⟨4268, 2, 306, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4268, 2, 306, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0913 : accepted blocks[913]! = true :=
(congrArg accepted (show blocks[913]! = ⟨4268, 2, 306, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4268, 2, 306, .unchanged⟩).trans block_0913_decision)

#print axioms block_0913_decision
#print axioms block_0913

theorem block_0914_decision : searchedAccepted ⟨4270, 1, 308, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4270, 1, 308, .complement⟩).symm.trans (by decide +kernel)

theorem block_0914 : accepted blocks[914]! = true :=
(congrArg accepted (show blocks[914]! = ⟨4270, 1, 308, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4270, 1, 308, .complement⟩).trans block_0914_decision)

#print axioms block_0914_decision
#print axioms block_0914

theorem block_0915_decision : searchedAccepted ⟨4271, 4, 1257, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4271, 4, 1257, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0915 : accepted blocks[915]! = true :=
(congrArg accepted (show blocks[915]! = ⟨4271, 4, 1257, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨4271, 4, 1257, .insertJump⟩).trans block_0915_decision)

#print axioms block_0915_decision
#print axioms block_0915

theorem block_0916_decision : searchedAccepted ⟨4275, 1, 309, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4275, 1, 309, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0916 : accepted blocks[916]! = true :=
(congrArg accepted (show blocks[916]! = ⟨4275, 1, 309, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4275, 1, 309, .unchanged⟩).trans block_0916_decision)

#print axioms block_0916_decision
#print axioms block_0916

theorem block_0917_decision : searchedAccepted ⟨4276, 5, 310, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4276, 5, 310, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0917 : accepted blocks[917]! = true :=
(congrArg accepted (show blocks[917]! = ⟨4276, 5, 310, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4276, 5, 310, .unchanged⟩).trans block_0917_decision)

#print axioms block_0917_decision
#print axioms block_0917

theorem block_0918_decision : searchedAccepted ⟨4281, 4, 114, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4281, 4, 114, .complement⟩).symm.trans (by decide +kernel)

theorem block_0918 : accepted blocks[918]! = true :=
(congrArg accepted (show blocks[918]! = ⟨4281, 4, 114, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4281, 4, 114, .complement⟩).trans block_0918_decision)

#print axioms block_0918_decision
#print axioms block_0918

theorem block_0919_decision : searchedAccepted ⟨4285, 3, 1108, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4285, 3, 1108, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0919 : accepted blocks[919]! = true :=
(congrArg accepted (show blocks[919]! = ⟨4285, 3, 1108, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4285, 3, 1108, .unchanged⟩).trans block_0919_decision)

#print axioms block_0919_decision
#print axioms block_0919

theorem block_0920_decision : searchedAccepted ⟨4288, 4, 118, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4288, 4, 118, .complement⟩).symm.trans (by decide +kernel)

theorem block_0920 : accepted blocks[920]! = true :=
(congrArg accepted (show blocks[920]! = ⟨4288, 4, 118, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4288, 4, 118, .complement⟩).trans block_0920_decision)

#print axioms block_0920_decision
#print axioms block_0920

theorem block_0921_decision : searchedAccepted ⟨4292, 3, 1111, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4292, 3, 1111, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0921 : accepted blocks[921]! = true :=
(congrArg accepted (show blocks[921]! = ⟨4292, 3, 1111, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4292, 3, 1111, .unchanged⟩).trans block_0921_decision)

#print axioms block_0921_decision
#print axioms block_0921

theorem block_0922_decision : searchedAccepted ⟨4295, 15, 122, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4295, 15, 122, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0922 : accepted blocks[922]! = true :=
(congrArg accepted (show blocks[922]! = ⟨4295, 15, 122, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4295, 15, 122, .unchanged⟩).trans block_0922_decision)

#print axioms block_0922_decision
#print axioms block_0922

theorem block_0923_decision : searchedAccepted ⟨4310, 43, 137, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4310, 43, 137, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0923 : accepted blocks[923]! = true :=
(congrArg accepted (show blocks[923]! = ⟨4310, 43, 137, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4310, 43, 137, .deleteJump⟩).trans block_0923_decision)

#print axioms block_0923_decision
#print axioms block_0923

theorem block_0924_decision : searchedAccepted ⟨4353, 1, 179, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4353, 1, 179, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0924 : accepted blocks[924]! = true :=
(congrArg accepted (show blocks[924]! = ⟨4353, 1, 179, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4353, 1, 179, .deleteJump⟩).trans block_0924_decision)

#print axioms block_0924_decision
#print axioms block_0924

theorem block_0925_decision : searchedAccepted ⟨4354, 3, 988, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4354, 3, 988, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0925 : accepted blocks[925]! = true :=
(congrArg accepted (show blocks[925]! = ⟨4354, 3, 988, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4354, 3, 988, .deleteJump⟩).trans block_0925_decision)

#print axioms block_0925_decision
#print axioms block_0925

theorem block_0926_decision : searchedAccepted ⟨4357, 2, 990, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4357, 2, 990, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0926 : accepted blocks[926]! = true :=
(congrArg accepted (show blocks[926]! = ⟨4357, 2, 990, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4357, 2, 990, .unchanged⟩).trans block_0926_decision)

#print axioms block_0926_decision
#print axioms block_0926

theorem block_0927_decision : searchedAccepted ⟨4359, 1, 842, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4359, 1, 842, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0927 : accepted blocks[927]! = true :=
(congrArg accepted (show blocks[927]! = ⟨4359, 1, 842, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4359, 1, 842, .unchanged⟩).trans block_0927_decision)

#print axioms block_0927_decision
#print axioms block_0927

theorem group_28 : checkedRange 896 32 :=
  (range_cons (start := 896) (count := 31) block_0896 (range_cons (start := 897) (count := 30) block_0897 (range_cons (start := 898) (count := 29) block_0898 (range_cons (start := 899) (count := 28) block_0899 (range_cons (start := 900) (count := 27) block_0900 (range_cons (start := 901) (count := 26) block_0901 (range_cons (start := 902) (count := 25) block_0902 (range_cons (start := 903) (count := 24) block_0903 (range_cons (start := 904) (count := 23) block_0904 (range_cons (start := 905) (count := 22) block_0905 (range_cons (start := 906) (count := 21) block_0906 (range_cons (start := 907) (count := 20) block_0907 (range_cons (start := 908) (count := 19) block_0908 (range_cons (start := 909) (count := 18) block_0909 (range_cons (start := 910) (count := 17) block_0910 (range_cons (start := 911) (count := 16) block_0911 (range_cons (start := 912) (count := 15) block_0912 (range_cons (start := 913) (count := 14) block_0913 (range_cons (start := 914) (count := 13) block_0914 (range_cons (start := 915) (count := 12) block_0915 (range_cons (start := 916) (count := 11) block_0916 (range_cons (start := 917) (count := 10) block_0917 (range_cons (start := 918) (count := 9) block_0918 (range_cons (start := 919) (count := 8) block_0919 (range_cons (start := 920) (count := 7) block_0920 (range_cons (start := 921) (count := 6) block_0921 (range_cons (start := 922) (count := 5) block_0922 (range_cons (start := 923) (count := 4) block_0923 (range_cons (start := 924) (count := 3) block_0924 (range_cons (start := 925) (count := 2) block_0925 (range_cons (start := 926) (count := 1) block_0926 (range_cons (start := 927) (count := 0) block_0927 (range_nil 928)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
