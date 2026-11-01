import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 0–31.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0000 : accepted blocks[0]! = true :=
  (congrArg accepted (show blocks[0]! = ⟨0, 34, 0, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨0, 34, 0, .unchanged⟩).trans (by decide +kernel))
theorem block_0001 : accepted blocks[1]! = true :=
  (congrArg accepted (show blocks[1]! = ⟨34, 2, 34, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨34, 2, 34, .deleteJump⟩).trans (by decide +kernel))
theorem block_0002 : accepted blocks[2]! = true :=
  (congrArg accepted (show blocks[2]! = ⟨36, 4, 35, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨36, 4, 35, .unchanged⟩).trans (by decide +kernel))
theorem block_0003 : accepted blocks[3]! = true :=
  (congrArg accepted (show blocks[3]! = ⟨40, 1, 39, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨40, 1, 39, .deleteJump⟩).trans (by decide +kernel))
theorem block_0004 : accepted blocks[4]! = true :=
  (congrArg accepted (show blocks[4]! = ⟨41, 27, 39, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨41, 27, 39, .insertJump⟩).trans (by decide +kernel))
theorem block_0005 : accepted blocks[5]! = true :=
  (congrArg accepted (show blocks[5]! = ⟨68, 3, 833, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨68, 3, 833, .unchanged⟩).trans (by decide +kernel))
theorem block_0006 : accepted blocks[6]! = true :=
  (congrArg accepted (show blocks[6]! = ⟨71, 5, 836, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨71, 5, 836, .unchanged⟩).trans (by decide +kernel))
theorem block_0007 : accepted blocks[7]! = true :=
  (congrArg accepted (show blocks[7]! = ⟨76, 1, 841, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨76, 1, 841, .unchanged⟩).trans (by decide +kernel))
theorem block_0008 : accepted blocks[8]! = true :=
  (congrArg accepted (show blocks[8]! = ⟨77, 1, 2362, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨77, 1, 2362, .unchanged⟩).trans (by decide +kernel))
theorem block_0009 : accepted blocks[9]! = true :=
  (congrArg accepted (show blocks[9]! = ⟨78, 4, 2363, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨78, 4, 2363, .unchanged⟩).trans (by decide +kernel))
theorem block_0010 : accepted blocks[10]! = true :=
  (congrArg accepted (show blocks[10]! = ⟨82, 2, 2367, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨82, 2, 2367, .unchanged⟩).trans (by decide +kernel))
theorem block_0011 : accepted blocks[11]! = true :=
  (congrArg accepted (show blocks[11]! = ⟨84, 2, 320, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨84, 2, 320, .unchanged⟩).trans (by decide +kernel))
theorem block_0012 : accepted blocks[12]! = true :=
  (congrArg accepted (show blocks[12]! = ⟨86, 2, 322, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨86, 2, 322, .deleteJump⟩).trans (by decide +kernel))
theorem block_0013 : accepted blocks[13]! = true :=
  (congrArg accepted (show blocks[13]! = ⟨88, 1, 2369, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨88, 1, 2369, .insertJump⟩).trans (by decide +kernel))
theorem block_0014 : accepted blocks[14]! = true :=
  (congrArg accepted (show blocks[14]! = ⟨89, 25, 323, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨89, 25, 323, .unchanged⟩).trans (by decide +kernel))
theorem block_0015 : accepted blocks[15]! = true :=
  (congrArg accepted (show blocks[15]! = ⟨114, 17, 348, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨114, 17, 348, .unchanged⟩).trans (by decide +kernel))
theorem block_0016 : accepted blocks[16]! = true :=
  (congrArg accepted (show blocks[16]! = ⟨131, 4, 365, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨131, 4, 365, .unchanged⟩).trans (by decide +kernel))
theorem block_0017 : accepted blocks[17]! = true :=
  (congrArg accepted (show blocks[17]! = ⟨135, 6, 369, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨135, 6, 369, .unchanged⟩).trans (by decide +kernel))
theorem block_0018 : accepted blocks[18]! = true :=
  (congrArg accepted (show blocks[18]! = ⟨141, 1, 375, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨141, 1, 375, .deleteJump⟩).trans (by decide +kernel))
theorem block_0019 : accepted blocks[19]! = true :=
  (congrArg accepted (show blocks[19]! = ⟨142, 2, 1010, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨142, 2, 1010, .insertJump⟩).trans (by decide +kernel))
theorem block_0020 : accepted blocks[20]! = true :=
  (congrArg accepted (show blocks[20]! = ⟨144, 2, 375, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨144, 2, 375, .deleteJump⟩).trans (by decide +kernel))
theorem block_0021 : accepted blocks[21]! = true :=
  (congrArg accepted (show blocks[21]! = ⟨146, 1, 376, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨146, 1, 376, .unchanged⟩).trans (by decide +kernel))
theorem block_0022 : accepted blocks[22]! = true :=
  (congrArg accepted (show blocks[22]! = ⟨147, 4, 377, .complement⟩ from rfl)).trans
    ((searched_eq ⟨147, 4, 377, .complement⟩).trans (by decide +kernel))
theorem block_0023 : accepted blocks[23]! = true :=
  (congrArg accepted (show blocks[23]! = ⟨151, 2, 2371, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨151, 2, 2371, .unchanged⟩).trans (by decide +kernel))
theorem block_0024 : accepted blocks[24]! = true :=
  (congrArg accepted (show blocks[24]! = ⟨153, 3, 381, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨153, 3, 381, .unchanged⟩).trans (by decide +kernel))
theorem block_0025 : accepted blocks[25]! = true :=
  (congrArg accepted (show blocks[25]! = ⟨156, 4, 601, .complement⟩ from rfl)).trans
    ((searched_eq ⟨156, 4, 601, .complement⟩).trans (by decide +kernel))
theorem block_0026 : accepted blocks[26]! = true :=
  (congrArg accepted (show blocks[26]! = ⟨160, 1, 1732, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨160, 1, 1732, .unchanged⟩).trans (by decide +kernel))
theorem block_0027 : accepted blocks[27]! = true :=
  (congrArg accepted (show blocks[27]! = ⟨161, 6, 605, .complement⟩ from rfl)).trans
    ((searched_eq ⟨161, 6, 605, .complement⟩).trans (by decide +kernel))
theorem block_0028 : accepted blocks[28]! = true :=
  (congrArg accepted (show blocks[28]! = ⟨167, 24, 1331, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨167, 24, 1331, .unchanged⟩).trans (by decide +kernel))
theorem block_0029 : accepted blocks[29]! = true :=
  (congrArg accepted (show blocks[29]! = ⟨191, 21, 1355, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨191, 21, 1355, .unchanged⟩).trans (by decide +kernel))
theorem block_0030 : accepted blocks[30]! = true :=
  (congrArg accepted (show blocks[30]! = ⟨212, 1, 611, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨212, 1, 611, .unchanged⟩).trans (by decide +kernel))
theorem block_0031 : accepted blocks[31]! = true :=
  (congrArg accepted (show blocks[31]! = ⟨213, 1, 612, .complement⟩ from rfl)).trans
    ((searched_eq ⟨213, 1, 612, .complement⟩).trans (by decide +kernel))

theorem group_00 : checkedRange 0 32 :=
  (range_cons (start := 0) (count := 31) block_0000 (range_cons (start := 1) (count := 30) block_0001 (range_cons (start := 2) (count := 29) block_0002 (range_cons (start := 3) (count := 28) block_0003 (range_cons (start := 4) (count := 27) block_0004 (range_cons (start := 5) (count := 26) block_0005 (range_cons (start := 6) (count := 25) block_0006 (range_cons (start := 7) (count := 24) block_0007 (range_cons (start := 8) (count := 23) block_0008 (range_cons (start := 9) (count := 22) block_0009 (range_cons (start := 10) (count := 21) block_0010 (range_cons (start := 11) (count := 20) block_0011 (range_cons (start := 12) (count := 19) block_0012 (range_cons (start := 13) (count := 18) block_0013 (range_cons (start := 14) (count := 17) block_0014 (range_cons (start := 15) (count := 16) block_0015 (range_cons (start := 16) (count := 15) block_0016 (range_cons (start := 17) (count := 14) block_0017 (range_cons (start := 18) (count := 13) block_0018 (range_cons (start := 19) (count := 12) block_0019 (range_cons (start := 20) (count := 11) block_0020 (range_cons (start := 21) (count := 10) block_0021 (range_cons (start := 22) (count := 9) block_0022 (range_cons (start := 23) (count := 8) block_0023 (range_cons (start := 24) (count := 7) block_0024 (range_cons (start := 25) (count := 6) block_0025 (range_cons (start := 26) (count := 5) block_0026 (range_cons (start := 27) (count := 4) block_0027 (range_cons (start := 28) (count := 3) block_0028 (range_cons (start := 29) (count := 2) block_0029 (range_cons (start := 30) (count := 1) block_0030 (range_cons (start := 31) (count := 0) block_0031 (range_nil 32)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
