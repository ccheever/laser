import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0928_decision : searchedAccepted ⟨4360, 2, 843, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4360, 2, 843, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0928 : accepted blocks[928]! = true :=
(congrArg accepted (show blocks[928]! = ⟨4360, 2, 843, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4360, 2, 843, .unchanged⟩).trans block_0928_decision)

#print axioms block_0928_decision
#print axioms block_0928

theorem block_0929_decision : searchedAccepted ⟨4362, 6, 845, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4362, 6, 845, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0929 : accepted blocks[929]! = true :=
(congrArg accepted (show blocks[929]! = ⟨4362, 6, 845, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4362, 6, 845, .unchanged⟩).trans block_0929_decision)

#print axioms block_0929_decision
#print axioms block_0929

theorem block_0930_decision : searchedAccepted ⟨4368, 2, 851, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4368, 2, 851, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0930 : accepted blocks[930]! = true :=
(congrArg accepted (show blocks[930]! = ⟨4368, 2, 851, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4368, 2, 851, .unchanged⟩).trans block_0930_decision)

#print axioms block_0930_decision
#print axioms block_0930

theorem block_0931_decision : searchedAccepted ⟨4370, 6, 315, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4370, 6, 315, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0931 : accepted blocks[931]! = true :=
(congrArg accepted (show blocks[931]! = ⟨4370, 6, 315, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4370, 6, 315, .deleteJump⟩).trans block_0931_decision)

#print axioms block_0931_decision
#print axioms block_0931

theorem block_0932_decision : searchedAccepted ⟨4376, 16, 727, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4376, 16, 727, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0932 : accepted blocks[932]! = true :=
(congrArg accepted (show blocks[932]! = ⟨4376, 16, 727, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4376, 16, 727, .unchanged⟩).trans block_0932_decision)

#print axioms block_0932_decision
#print axioms block_0932

theorem block_0933_decision : searchedAccepted ⟨4392, 2, 743, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4392, 2, 743, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0933 : accepted blocks[933]! = true :=
(congrArg accepted (show blocks[933]! = ⟨4392, 2, 743, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4392, 2, 743, .unchanged⟩).trans block_0933_decision)

#print axioms block_0933_decision
#print axioms block_0933

theorem block_0934_decision : searchedAccepted ⟨4394, 4, 745, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4394, 4, 745, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0934 : accepted blocks[934]! = true :=
(congrArg accepted (show blocks[934]! = ⟨4394, 4, 745, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4394, 4, 745, .unchanged⟩).trans block_0934_decision)

#print axioms block_0934_decision
#print axioms block_0934

theorem block_0935_decision : searchedAccepted ⟨4398, 10, 749, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4398, 10, 749, .complement⟩).symm.trans (by decide +kernel)

theorem block_0935 : accepted blocks[935]! = true :=
(congrArg accepted (show blocks[935]! = ⟨4398, 10, 749, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4398, 10, 749, .complement⟩).trans block_0935_decision)

#print axioms block_0935_decision
#print axioms block_0935

theorem block_0936_decision : searchedAccepted ⟨4408, 3, 1379, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4408, 3, 1379, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0936 : accepted blocks[936]! = true :=
(congrArg accepted (show blocks[936]! = ⟨4408, 3, 1379, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨4408, 3, 1379, .insertJump⟩).trans block_0936_decision)

#print axioms block_0936_decision
#print axioms block_0936

theorem block_0937_decision : searchedAccepted ⟨4411, 1, 4265, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4411, 1, 4265, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0937 : accepted blocks[937]! = true :=
(congrArg accepted (show blocks[937]! = ⟨4411, 1, 4265, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4411, 1, 4265, .unchanged⟩).trans block_0937_decision)

#print axioms block_0937_decision
#print axioms block_0937

theorem block_0938_decision : searchedAccepted ⟨4412, 5, 759, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4412, 5, 759, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0938 : accepted blocks[938]! = true :=
(congrArg accepted (show blocks[938]! = ⟨4412, 5, 759, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4412, 5, 759, .unchanged⟩).trans block_0938_decision)

#print axioms block_0938_decision
#print axioms block_0938

theorem block_0939_decision : searchedAccepted ⟨4417, 6, 764, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4417, 6, 764, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0939 : accepted blocks[939]! = true :=
(congrArg accepted (show blocks[939]! = ⟨4417, 6, 764, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4417, 6, 764, .deleteJump⟩).trans block_0939_decision)

#print axioms block_0939_decision
#print axioms block_0939

theorem group_29 : checkedRange 928 12 :=
  (range_cons (start := 928) (count := 11) block_0928 (range_cons (start := 929) (count := 10) block_0929 (range_cons (start := 930) (count := 9) block_0930 (range_cons (start := 931) (count := 8) block_0931 (range_cons (start := 932) (count := 7) block_0932 (range_cons (start := 933) (count := 6) block_0933 (range_cons (start := 934) (count := 5) block_0934 (range_cons (start := 935) (count := 4) block_0935 (range_cons (start := 936) (count := 3) block_0936 (range_cons (start := 937) (count := 2) block_0937 (range_cons (start := 938) (count := 1) block_0938 (range_cons (start := 939) (count := 0) block_0939 (range_nil 940)))))))))))))


end CheckCostLayout.Blocks
