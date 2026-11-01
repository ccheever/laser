import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 32–63.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0032 : accepted blocks[32]! = true :=
  (congrArg accepted (show blocks[32]! = ⟨214, 2, 1541, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨214, 2, 1541, .unchanged⟩).trans (by decide +kernel))
theorem block_0033 : accepted blocks[33]! = true :=
  (congrArg accepted (show blocks[33]! = ⟨216, 1, 2373, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨216, 1, 2373, .unchanged⟩).trans (by decide +kernel))
theorem block_0034 : accepted blocks[34]! = true :=
  (congrArg accepted (show blocks[34]! = ⟨217, 8, 613, .complement⟩ from rfl)).trans
    ((searched_eq ⟨217, 8, 613, .complement⟩).trans (by decide +kernel))
theorem block_0035 : accepted blocks[35]! = true :=
  (congrArg accepted (show blocks[35]! = ⟨225, 3, 1998, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨225, 3, 1998, .unchanged⟩).trans (by decide +kernel))
theorem block_0036 : accepted blocks[36]! = true :=
  (congrArg accepted (show blocks[36]! = ⟨228, 2, 621, .complement⟩ from rfl)).trans
    ((searched_eq ⟨228, 2, 621, .complement⟩).trans (by decide +kernel))
theorem block_0037 : accepted blocks[37]! = true :=
  (congrArg accepted (show blocks[37]! = ⟨230, 24, 2374, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨230, 24, 2374, .unchanged⟩).trans (by decide +kernel))
theorem block_0038 : accepted blocks[38]! = true :=
  (congrArg accepted (show blocks[38]! = ⟨254, 16, 2398, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨254, 16, 2398, .unchanged⟩).trans (by decide +kernel))
theorem block_0039 : accepted blocks[39]! = true :=
  (congrArg accepted (show blocks[39]! = ⟨270, 1, 623, .complement⟩ from rfl)).trans
    ((searched_eq ⟨270, 1, 623, .complement⟩).trans (by decide +kernel))
theorem block_0040 : accepted blocks[40]! = true :=
  (congrArg accepted (show blocks[40]! = ⟨271, 6, 2414, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨271, 6, 2414, .unchanged⟩).trans (by decide +kernel))
theorem block_0041 : accepted blocks[41]! = true :=
  (congrArg accepted (show blocks[41]! = ⟨277, 3, 2420, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨277, 3, 2420, .unchanged⟩).trans (by decide +kernel))
theorem block_0042 : accepted blocks[42]! = true :=
  (congrArg accepted (show blocks[42]! = ⟨280, 1, 2423, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨280, 1, 2423, .unchanged⟩).trans (by decide +kernel))
theorem block_0043 : accepted blocks[43]! = true :=
  (congrArg accepted (show blocks[43]! = ⟨281, 74, 2424, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨281, 74, 2424, .unchanged⟩).trans (by decide +kernel))
theorem block_0044 : accepted blocks[44]! = true :=
  (congrArg accepted (show blocks[44]! = ⟨355, 7, 2498, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨355, 7, 2498, .unchanged⟩).trans (by decide +kernel))
theorem block_0045 : accepted blocks[45]! = true :=
  (congrArg accepted (show blocks[45]! = ⟨362, 45, 2505, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨362, 45, 2505, .deleteJump⟩).trans (by decide +kernel))
theorem block_0046 : accepted blocks[46]! = true :=
  (congrArg accepted (show blocks[46]! = ⟨407, 1, 2549, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨407, 1, 2549, .unchanged⟩).trans (by decide +kernel))
theorem block_0047 : accepted blocks[47]! = true :=
  (congrArg accepted (show blocks[47]! = ⟨408, 4, 624, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨408, 4, 624, .unchanged⟩).trans (by decide +kernel))
theorem block_0048 : accepted blocks[48]! = true :=
  (congrArg accepted (show blocks[48]! = ⟨412, 3, 628, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨412, 3, 628, .unchanged⟩).trans (by decide +kernel))
theorem block_0049 : accepted blocks[49]! = true :=
  (congrArg accepted (show blocks[49]! = ⟨415, 27, 631, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨415, 27, 631, .unchanged⟩).trans (by decide +kernel))
theorem block_0050 : accepted blocks[50]! = true :=
  (congrArg accepted (show blocks[50]! = ⟨442, 6, 478, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨442, 6, 478, .unchanged⟩).trans (by decide +kernel))
theorem block_0051 : accepted blocks[51]! = true :=
  (congrArg accepted (show blocks[51]! = ⟨448, 1, 484, .complement⟩ from rfl)).trans
    ((searched_eq ⟨448, 1, 484, .complement⟩).trans (by decide +kernel))
theorem block_0052 : accepted blocks[52]! = true :=
  (congrArg accepted (show blocks[52]! = ⟨449, 2, 2550, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨449, 2, 2550, .unchanged⟩).trans (by decide +kernel))
theorem block_0053 : accepted blocks[53]! = true :=
  (congrArg accepted (show blocks[53]! = ⟨451, 7, 485, .complement⟩ from rfl)).trans
    ((searched_eq ⟨451, 7, 485, .complement⟩).trans (by decide +kernel))
theorem block_0054 : accepted blocks[54]! = true :=
  (congrArg accepted (show blocks[54]! = ⟨458, 23, 1035, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨458, 23, 1035, .unchanged⟩).trans (by decide +kernel))
theorem block_0055 : accepted blocks[55]! = true :=
  (congrArg accepted (show blocks[55]! = ⟨481, 45, 1058, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨481, 45, 1058, .deleteJump⟩).trans (by decide +kernel))
theorem block_0056 : accepted blocks[56]! = true :=
  (congrArg accepted (show blocks[56]! = ⟨526, 1, 1102, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨526, 1, 1102, .unchanged⟩).trans (by decide +kernel))
theorem block_0057 : accepted blocks[57]! = true :=
  (congrArg accepted (show blocks[57]! = ⟨527, 7, 492, .complement⟩ from rfl)).trans
    ((searched_eq ⟨527, 7, 492, .complement⟩).trans (by decide +kernel))
theorem block_0058 : accepted blocks[58]! = true :=
  (congrArg accepted (show blocks[58]! = ⟨534, 2, 1013, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨534, 2, 1013, .unchanged⟩).trans (by decide +kernel))
theorem block_0059 : accepted blocks[59]! = true :=
  (congrArg accepted (show blocks[59]! = ⟨536, 7, 1015, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨536, 7, 1015, .unchanged⟩).trans (by decide +kernel))
theorem block_0060 : accepted blocks[60]! = true :=
  (congrArg accepted (show blocks[60]! = ⟨543, 13, 1022, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨543, 13, 1022, .unchanged⟩).trans (by decide +kernel))
theorem block_0061 : accepted blocks[61]! = true :=
  (congrArg accepted (show blocks[61]! = ⟨556, 4, 911, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨556, 4, 911, .unchanged⟩).trans (by decide +kernel))
theorem block_0062 : accepted blocks[62]! = true :=
  (congrArg accepted (show blocks[62]! = ⟨560, 8, 915, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨560, 8, 915, .deleteJump⟩).trans (by decide +kernel))
theorem block_0063 : accepted blocks[63]! = true :=
  (congrArg accepted (show blocks[63]! = ⟨568, 2, 922, .complement⟩ from rfl)).trans
    ((searched_eq ⟨568, 2, 922, .complement⟩).trans (by decide +kernel))

theorem group_01 : checkedRange 32 32 :=
  (range_cons (start := 32) (count := 31) block_0032 (range_cons (start := 33) (count := 30) block_0033 (range_cons (start := 34) (count := 29) block_0034 (range_cons (start := 35) (count := 28) block_0035 (range_cons (start := 36) (count := 27) block_0036 (range_cons (start := 37) (count := 26) block_0037 (range_cons (start := 38) (count := 25) block_0038 (range_cons (start := 39) (count := 24) block_0039 (range_cons (start := 40) (count := 23) block_0040 (range_cons (start := 41) (count := 22) block_0041 (range_cons (start := 42) (count := 21) block_0042 (range_cons (start := 43) (count := 20) block_0043 (range_cons (start := 44) (count := 19) block_0044 (range_cons (start := 45) (count := 18) block_0045 (range_cons (start := 46) (count := 17) block_0046 (range_cons (start := 47) (count := 16) block_0047 (range_cons (start := 48) (count := 15) block_0048 (range_cons (start := 49) (count := 14) block_0049 (range_cons (start := 50) (count := 13) block_0050 (range_cons (start := 51) (count := 12) block_0051 (range_cons (start := 52) (count := 11) block_0052 (range_cons (start := 53) (count := 10) block_0053 (range_cons (start := 54) (count := 9) block_0054 (range_cons (start := 55) (count := 8) block_0055 (range_cons (start := 56) (count := 7) block_0056 (range_cons (start := 57) (count := 6) block_0057 (range_cons (start := 58) (count := 5) block_0058 (range_cons (start := 59) (count := 4) block_0059 (range_cons (start := 60) (count := 3) block_0060 (range_cons (start := 61) (count := 2) block_0061 (range_cons (start := 62) (count := 1) block_0062 (range_cons (start := 63) (count := 0) block_0063 (range_nil 64)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
