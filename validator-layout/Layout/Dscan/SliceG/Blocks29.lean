import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 928–939.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0928 : accepted blocks[928]! = true :=
  (congrArg accepted (show blocks[928]! = ⟨4360, 2, 843, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4360, 2, 843, .unchanged⟩).trans (by decide +kernel))
theorem block_0929 : accepted blocks[929]! = true :=
  (congrArg accepted (show blocks[929]! = ⟨4362, 6, 845, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4362, 6, 845, .unchanged⟩).trans (by decide +kernel))
theorem block_0930 : accepted blocks[930]! = true :=
  (congrArg accepted (show blocks[930]! = ⟨4368, 2, 851, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4368, 2, 851, .unchanged⟩).trans (by decide +kernel))
theorem block_0931 : accepted blocks[931]! = true :=
  (congrArg accepted (show blocks[931]! = ⟨4370, 6, 315, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4370, 6, 315, .deleteJump⟩).trans (by decide +kernel))
theorem block_0932 : accepted blocks[932]! = true :=
  (congrArg accepted (show blocks[932]! = ⟨4376, 16, 727, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4376, 16, 727, .unchanged⟩).trans (by decide +kernel))
theorem block_0933 : accepted blocks[933]! = true :=
  (congrArg accepted (show blocks[933]! = ⟨4392, 2, 743, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4392, 2, 743, .unchanged⟩).trans (by decide +kernel))
theorem block_0934 : accepted blocks[934]! = true :=
  (congrArg accepted (show blocks[934]! = ⟨4394, 4, 745, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4394, 4, 745, .unchanged⟩).trans (by decide +kernel))
theorem block_0935 : accepted blocks[935]! = true :=
  (congrArg accepted (show blocks[935]! = ⟨4398, 10, 749, .complement⟩ from rfl)).trans
    ((searched_eq ⟨4398, 10, 749, .complement⟩).trans (by decide +kernel))
theorem block_0936 : accepted blocks[936]! = true :=
  (congrArg accepted (show blocks[936]! = ⟨4408, 3, 1379, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨4408, 3, 1379, .insertJump⟩).trans (by decide +kernel))
theorem block_0937 : accepted blocks[937]! = true :=
  (congrArg accepted (show blocks[937]! = ⟨4411, 1, 4265, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4411, 1, 4265, .unchanged⟩).trans (by decide +kernel))
theorem block_0938 : accepted blocks[938]! = true :=
  (congrArg accepted (show blocks[938]! = ⟨4412, 5, 759, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4412, 5, 759, .unchanged⟩).trans (by decide +kernel))
theorem block_0939 : accepted blocks[939]! = true :=
  (congrArg accepted (show blocks[939]! = ⟨4417, 6, 764, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4417, 6, 764, .deleteJump⟩).trans (by decide +kernel))

theorem group_29 : checkedRange 928 12 :=
  (range_cons (start := 928) (count := 11) block_0928 (range_cons (start := 929) (count := 10) block_0929 (range_cons (start := 930) (count := 9) block_0930 (range_cons (start := 931) (count := 8) block_0931 (range_cons (start := 932) (count := 7) block_0932 (range_cons (start := 933) (count := 6) block_0933 (range_cons (start := 934) (count := 5) block_0934 (range_cons (start := 935) (count := 4) block_0935 (range_cons (start := 936) (count := 3) block_0936 (range_cons (start := 937) (count := 2) block_0937 (range_cons (start := 938) (count := 1) block_0938 (range_cons (start := 939) (count := 0) block_0939 (range_nil 940)))))))))))))

end Layout.Dscan.SliceG
