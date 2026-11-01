import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 320–351.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0320 : accepted blocks[320]! = true :=
  (congrArg accepted (show blocks[320]! = ⟨1879, 2, 3226, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1879, 2, 3226, .unchanged⟩).trans (by decide +kernel))
theorem block_0321 : accepted blocks[321]! = true :=
  (congrArg accepted (show blocks[321]! = ⟨1881, 1, 3228, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1881, 1, 3228, .unchanged⟩).trans (by decide +kernel))
theorem block_0322 : accepted blocks[322]! = true :=
  (congrArg accepted (show blocks[322]! = ⟨1882, 1, 3229, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1882, 1, 3229, .deleteJump⟩).trans (by decide +kernel))
theorem block_0323 : accepted blocks[323]! = true :=
  (congrArg accepted (show blocks[323]! = ⟨1883, 1, 3229, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1883, 1, 3229, .unchanged⟩).trans (by decide +kernel))
theorem block_0324 : accepted blocks[324]! = true :=
  (congrArg accepted (show blocks[324]! = ⟨1884, 1, 3230, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1884, 1, 3230, .unchanged⟩).trans (by decide +kernel))
theorem block_0325 : accepted blocks[325]! = true :=
  (congrArg accepted (show blocks[325]! = ⟨1885, 1, 3231, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1885, 1, 3231, .deleteJump⟩).trans (by decide +kernel))
theorem block_0326 : accepted blocks[326]! = true :=
  (congrArg accepted (show blocks[326]! = ⟨1886, 3, 3231, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1886, 3, 3231, .unchanged⟩).trans (by decide +kernel))
theorem block_0327 : accepted blocks[327]! = true :=
  (congrArg accepted (show blocks[327]! = ⟨1889, 3, 1855, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1889, 3, 1855, .deleteJump⟩).trans (by decide +kernel))
theorem block_0328 : accepted blocks[328]! = true :=
  (congrArg accepted (show blocks[328]! = ⟨1892, 2, 1857, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1892, 2, 1857, .unchanged⟩).trans (by decide +kernel))
theorem block_0329 : accepted blocks[329]! = true :=
  (congrArg accepted (show blocks[329]! = ⟨1894, 13, 1126, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1894, 13, 1126, .unchanged⟩).trans (by decide +kernel))
theorem block_0330 : accepted blocks[330]! = true :=
  (congrArg accepted (show blocks[330]! = ⟨1907, 9, 1139, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1907, 9, 1139, .deleteJump⟩).trans (by decide +kernel))
theorem block_0331 : accepted blocks[331]! = true :=
  (congrArg accepted (show blocks[331]! = ⟨1916, 2, 1147, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1916, 2, 1147, .unchanged⟩).trans (by decide +kernel))
theorem block_0332 : accepted blocks[332]! = true :=
  (congrArg accepted (show blocks[332]! = ⟨1918, 8, 1149, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1918, 8, 1149, .deleteJump⟩).trans (by decide +kernel))
theorem block_0333 : accepted blocks[333]! = true :=
  (congrArg accepted (show blocks[333]! = ⟨1926, 1, 1156, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1926, 1, 1156, .complement⟩).trans (by decide +kernel))
theorem block_0334 : accepted blocks[334]! = true :=
  (congrArg accepted (show blocks[334]! = ⟨1927, 8, 2226, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1927, 8, 2226, .unchanged⟩).trans (by decide +kernel))
theorem block_0335 : accepted blocks[335]! = true :=
  (congrArg accepted (show blocks[335]! = ⟨1935, 1, 1157, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1935, 1, 1157, .complement⟩).trans (by decide +kernel))
theorem block_0336 : accepted blocks[336]! = true :=
  (congrArg accepted (show blocks[336]! = ⟨1936, 8, 2234, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1936, 8, 2234, .unchanged⟩).trans (by decide +kernel))
theorem block_0337 : accepted blocks[337]! = true :=
  (congrArg accepted (show blocks[337]! = ⟨1944, 1, 1158, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1944, 1, 1158, .complement⟩).trans (by decide +kernel))
theorem block_0338 : accepted blocks[338]! = true :=
  (congrArg accepted (show blocks[338]! = ⟨1945, 8, 2242, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1945, 8, 2242, .unchanged⟩).trans (by decide +kernel))
theorem block_0339 : accepted blocks[339]! = true :=
  (congrArg accepted (show blocks[339]! = ⟨1953, 1, 1159, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1953, 1, 1159, .complement⟩).trans (by decide +kernel))
theorem block_0340 : accepted blocks[340]! = true :=
  (congrArg accepted (show blocks[340]! = ⟨1954, 8, 2250, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1954, 8, 2250, .unchanged⟩).trans (by decide +kernel))
theorem block_0341 : accepted blocks[341]! = true :=
  (congrArg accepted (show blocks[341]! = ⟨1962, 1, 1160, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1962, 1, 1160, .complement⟩).trans (by decide +kernel))
theorem block_0342 : accepted blocks[342]! = true :=
  (congrArg accepted (show blocks[342]! = ⟨1963, 8, 2258, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1963, 8, 2258, .unchanged⟩).trans (by decide +kernel))
theorem block_0343 : accepted blocks[343]! = true :=
  (congrArg accepted (show blocks[343]! = ⟨1971, 1, 1161, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1971, 1, 1161, .complement⟩).trans (by decide +kernel))
theorem block_0344 : accepted blocks[344]! = true :=
  (congrArg accepted (show blocks[344]! = ⟨1972, 8, 2266, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1972, 8, 2266, .unchanged⟩).trans (by decide +kernel))
theorem block_0345 : accepted blocks[345]! = true :=
  (congrArg accepted (show blocks[345]! = ⟨1980, 1, 1162, .complement⟩ from rfl)).trans
    ((searched_eq ⟨1980, 1, 1162, .complement⟩).trans (by decide +kernel))
theorem block_0346 : accepted blocks[346]! = true :=
  (congrArg accepted (show blocks[346]! = ⟨1981, 2, 2274, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1981, 2, 2274, .unchanged⟩).trans (by decide +kernel))
theorem block_0347 : accepted blocks[347]! = true :=
  (congrArg accepted (show blocks[347]! = ⟨1983, 7, 1163, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1983, 7, 1163, .unchanged⟩).trans (by decide +kernel))
theorem block_0348 : accepted blocks[348]! = true :=
  (congrArg accepted (show blocks[348]! = ⟨1990, 8, 1170, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1990, 8, 1170, .deleteJump⟩).trans (by decide +kernel))
theorem block_0349 : accepted blocks[349]! = true :=
  (congrArg accepted (show blocks[349]! = ⟨1998, 1, 1177, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨1998, 1, 1177, .unchanged⟩).trans (by decide +kernel))
theorem block_0350 : accepted blocks[350]! = true :=
  (congrArg accepted (show blocks[350]! = ⟨1999, 8, 1178, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨1999, 8, 1178, .deleteJump⟩).trans (by decide +kernel))
theorem block_0351 : accepted blocks[351]! = true :=
  (congrArg accepted (show blocks[351]! = ⟨2007, 1, 1185, .complement⟩ from rfl)).trans
    ((searched_eq ⟨2007, 1, 1185, .complement⟩).trans (by decide +kernel))

theorem group_10 : checkedRange 320 32 :=
  (range_cons (start := 320) (count := 31) block_0320 (range_cons (start := 321) (count := 30) block_0321 (range_cons (start := 322) (count := 29) block_0322 (range_cons (start := 323) (count := 28) block_0323 (range_cons (start := 324) (count := 27) block_0324 (range_cons (start := 325) (count := 26) block_0325 (range_cons (start := 326) (count := 25) block_0326 (range_cons (start := 327) (count := 24) block_0327 (range_cons (start := 328) (count := 23) block_0328 (range_cons (start := 329) (count := 22) block_0329 (range_cons (start := 330) (count := 21) block_0330 (range_cons (start := 331) (count := 20) block_0331 (range_cons (start := 332) (count := 19) block_0332 (range_cons (start := 333) (count := 18) block_0333 (range_cons (start := 334) (count := 17) block_0334 (range_cons (start := 335) (count := 16) block_0335 (range_cons (start := 336) (count := 15) block_0336 (range_cons (start := 337) (count := 14) block_0337 (range_cons (start := 338) (count := 13) block_0338 (range_cons (start := 339) (count := 12) block_0339 (range_cons (start := 340) (count := 11) block_0340 (range_cons (start := 341) (count := 10) block_0341 (range_cons (start := 342) (count := 9) block_0342 (range_cons (start := 343) (count := 8) block_0343 (range_cons (start := 344) (count := 7) block_0344 (range_cons (start := 345) (count := 6) block_0345 (range_cons (start := 346) (count := 5) block_0346 (range_cons (start := 347) (count := 4) block_0347 (range_cons (start := 348) (count := 3) block_0348 (range_cons (start := 349) (count := 2) block_0349 (range_cons (start := 350) (count := 1) block_0350 (range_cons (start := 351) (count := 0) block_0351 (range_nil 352)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
