import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0000_decision : searchedAccepted ⟨0, 34, 0, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨0, 34, 0, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0000 : accepted blocks[0]! = true :=
(congrArg accepted (show blocks[0]! = ⟨0, 34, 0, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨0, 34, 0, .unchanged⟩).trans block_0000_decision)

#print axioms block_0000_decision
#print axioms block_0000

theorem block_0001_decision : searchedAccepted ⟨34, 2, 34, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨34, 2, 34, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0001 : accepted blocks[1]! = true :=
(congrArg accepted (show blocks[1]! = ⟨34, 2, 34, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨34, 2, 34, .deleteJump⟩).trans block_0001_decision)

#print axioms block_0001_decision
#print axioms block_0001

theorem block_0002_decision : searchedAccepted ⟨36, 4, 35, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨36, 4, 35, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0002 : accepted blocks[2]! = true :=
(congrArg accepted (show blocks[2]! = ⟨36, 4, 35, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨36, 4, 35, .unchanged⟩).trans block_0002_decision)

#print axioms block_0002_decision
#print axioms block_0002

theorem block_0003_decision : searchedAccepted ⟨40, 1, 39, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨40, 1, 39, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0003 : accepted blocks[3]! = true :=
(congrArg accepted (show blocks[3]! = ⟨40, 1, 39, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨40, 1, 39, .deleteJump⟩).trans block_0003_decision)

#print axioms block_0003_decision
#print axioms block_0003

theorem block_0004_decision : searchedAccepted ⟨41, 27, 39, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨41, 27, 39, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0004 : accepted blocks[4]! = true :=
(congrArg accepted (show blocks[4]! = ⟨41, 27, 39, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨41, 27, 39, .insertJump⟩).trans block_0004_decision)

#print axioms block_0004_decision
#print axioms block_0004

theorem block_0005_decision : searchedAccepted ⟨68, 3, 833, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨68, 3, 833, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0005 : accepted blocks[5]! = true :=
(congrArg accepted (show blocks[5]! = ⟨68, 3, 833, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨68, 3, 833, .unchanged⟩).trans block_0005_decision)

#print axioms block_0005_decision
#print axioms block_0005

theorem block_0006_decision : searchedAccepted ⟨71, 5, 836, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨71, 5, 836, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0006 : accepted blocks[6]! = true :=
(congrArg accepted (show blocks[6]! = ⟨71, 5, 836, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨71, 5, 836, .unchanged⟩).trans block_0006_decision)

#print axioms block_0006_decision
#print axioms block_0006

theorem block_0007_decision : searchedAccepted ⟨76, 1, 841, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨76, 1, 841, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0007 : accepted blocks[7]! = true :=
(congrArg accepted (show blocks[7]! = ⟨76, 1, 841, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨76, 1, 841, .unchanged⟩).trans block_0007_decision)

#print axioms block_0007_decision
#print axioms block_0007

theorem block_0008_decision : searchedAccepted ⟨77, 1, 2362, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨77, 1, 2362, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0008 : accepted blocks[8]! = true :=
(congrArg accepted (show blocks[8]! = ⟨77, 1, 2362, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨77, 1, 2362, .unchanged⟩).trans block_0008_decision)

#print axioms block_0008_decision
#print axioms block_0008

theorem block_0009_decision : searchedAccepted ⟨78, 4, 2363, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨78, 4, 2363, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0009 : accepted blocks[9]! = true :=
(congrArg accepted (show blocks[9]! = ⟨78, 4, 2363, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨78, 4, 2363, .unchanged⟩).trans block_0009_decision)

#print axioms block_0009_decision
#print axioms block_0009

theorem block_0010_decision : searchedAccepted ⟨82, 2, 2367, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨82, 2, 2367, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0010 : accepted blocks[10]! = true :=
(congrArg accepted (show blocks[10]! = ⟨82, 2, 2367, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨82, 2, 2367, .unchanged⟩).trans block_0010_decision)

#print axioms block_0010_decision
#print axioms block_0010

theorem block_0011_decision : searchedAccepted ⟨84, 2, 320, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨84, 2, 320, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0011 : accepted blocks[11]! = true :=
(congrArg accepted (show blocks[11]! = ⟨84, 2, 320, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨84, 2, 320, .unchanged⟩).trans block_0011_decision)

#print axioms block_0011_decision
#print axioms block_0011

theorem block_0012_decision : searchedAccepted ⟨86, 2, 322, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨86, 2, 322, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0012 : accepted blocks[12]! = true :=
(congrArg accepted (show blocks[12]! = ⟨86, 2, 322, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨86, 2, 322, .deleteJump⟩).trans block_0012_decision)

#print axioms block_0012_decision
#print axioms block_0012

theorem block_0013_decision : searchedAccepted ⟨88, 1, 2369, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨88, 1, 2369, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0013 : accepted blocks[13]! = true :=
(congrArg accepted (show blocks[13]! = ⟨88, 1, 2369, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨88, 1, 2369, .insertJump⟩).trans block_0013_decision)

#print axioms block_0013_decision
#print axioms block_0013

theorem block_0014_decision : searchedAccepted ⟨89, 25, 323, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨89, 25, 323, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0014 : accepted blocks[14]! = true :=
(congrArg accepted (show blocks[14]! = ⟨89, 25, 323, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨89, 25, 323, .unchanged⟩).trans block_0014_decision)

#print axioms block_0014_decision
#print axioms block_0014

theorem block_0015_decision : searchedAccepted ⟨114, 17, 348, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨114, 17, 348, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0015 : accepted blocks[15]! = true :=
(congrArg accepted (show blocks[15]! = ⟨114, 17, 348, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨114, 17, 348, .unchanged⟩).trans block_0015_decision)

#print axioms block_0015_decision
#print axioms block_0015

theorem block_0016_decision : searchedAccepted ⟨131, 4, 365, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨131, 4, 365, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0016 : accepted blocks[16]! = true :=
(congrArg accepted (show blocks[16]! = ⟨131, 4, 365, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨131, 4, 365, .unchanged⟩).trans block_0016_decision)

#print axioms block_0016_decision
#print axioms block_0016

theorem block_0017_decision : searchedAccepted ⟨135, 6, 369, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨135, 6, 369, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0017 : accepted blocks[17]! = true :=
(congrArg accepted (show blocks[17]! = ⟨135, 6, 369, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨135, 6, 369, .unchanged⟩).trans block_0017_decision)

#print axioms block_0017_decision
#print axioms block_0017

theorem block_0018_decision : searchedAccepted ⟨141, 1, 375, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨141, 1, 375, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0018 : accepted blocks[18]! = true :=
(congrArg accepted (show blocks[18]! = ⟨141, 1, 375, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨141, 1, 375, .deleteJump⟩).trans block_0018_decision)

#print axioms block_0018_decision
#print axioms block_0018

theorem block_0019_decision : searchedAccepted ⟨142, 2, 1010, .insertJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨142, 2, 1010, .insertJump⟩).symm.trans (by decide +kernel)

theorem block_0019 : accepted blocks[19]! = true :=
(congrArg accepted (show blocks[19]! = ⟨142, 2, 1010, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨142, 2, 1010, .insertJump⟩).trans block_0019_decision)

#print axioms block_0019_decision
#print axioms block_0019

theorem block_0020_decision : searchedAccepted ⟨144, 2, 375, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨144, 2, 375, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0020 : accepted blocks[20]! = true :=
(congrArg accepted (show blocks[20]! = ⟨144, 2, 375, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨144, 2, 375, .deleteJump⟩).trans block_0020_decision)

#print axioms block_0020_decision
#print axioms block_0020

theorem block_0021_decision : searchedAccepted ⟨146, 1, 376, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨146, 1, 376, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0021 : accepted blocks[21]! = true :=
(congrArg accepted (show blocks[21]! = ⟨146, 1, 376, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨146, 1, 376, .unchanged⟩).trans block_0021_decision)

#print axioms block_0021_decision
#print axioms block_0021

theorem block_0022_decision : searchedAccepted ⟨147, 4, 377, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨147, 4, 377, .complement⟩).symm.trans (by decide +kernel)

theorem block_0022 : accepted blocks[22]! = true :=
(congrArg accepted (show blocks[22]! = ⟨147, 4, 377, .complement⟩ from rfl)).trans
    ((searched_eq ⟨147, 4, 377, .complement⟩).trans block_0022_decision)

#print axioms block_0022_decision
#print axioms block_0022

theorem block_0023_decision : searchedAccepted ⟨151, 2, 2371, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨151, 2, 2371, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0023 : accepted blocks[23]! = true :=
(congrArg accepted (show blocks[23]! = ⟨151, 2, 2371, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨151, 2, 2371, .unchanged⟩).trans block_0023_decision)

#print axioms block_0023_decision
#print axioms block_0023

theorem block_0024_decision : searchedAccepted ⟨153, 3, 381, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨153, 3, 381, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0024 : accepted blocks[24]! = true :=
(congrArg accepted (show blocks[24]! = ⟨153, 3, 381, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨153, 3, 381, .unchanged⟩).trans block_0024_decision)

#print axioms block_0024_decision
#print axioms block_0024

theorem block_0025_decision : searchedAccepted ⟨156, 4, 601, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨156, 4, 601, .complement⟩).symm.trans (by decide +kernel)

theorem block_0025 : accepted blocks[25]! = true :=
(congrArg accepted (show blocks[25]! = ⟨156, 4, 601, .complement⟩ from rfl)).trans
    ((searched_eq ⟨156, 4, 601, .complement⟩).trans block_0025_decision)

#print axioms block_0025_decision
#print axioms block_0025

theorem block_0026_decision : searchedAccepted ⟨160, 1, 1732, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨160, 1, 1732, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0026 : accepted blocks[26]! = true :=
(congrArg accepted (show blocks[26]! = ⟨160, 1, 1732, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨160, 1, 1732, .unchanged⟩).trans block_0026_decision)

#print axioms block_0026_decision
#print axioms block_0026

theorem block_0027_decision : searchedAccepted ⟨161, 6, 605, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨161, 6, 605, .complement⟩).symm.trans (by decide +kernel)

theorem block_0027 : accepted blocks[27]! = true :=
(congrArg accepted (show blocks[27]! = ⟨161, 6, 605, .complement⟩ from rfl)).trans
    ((searched_eq ⟨161, 6, 605, .complement⟩).trans block_0027_decision)

#print axioms block_0027_decision
#print axioms block_0027

theorem block_0028_decision : searchedAccepted ⟨167, 24, 1331, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨167, 24, 1331, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0028 : accepted blocks[28]! = true :=
(congrArg accepted (show blocks[28]! = ⟨167, 24, 1331, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨167, 24, 1331, .unchanged⟩).trans block_0028_decision)

#print axioms block_0028_decision
#print axioms block_0028

theorem block_0029_decision : searchedAccepted ⟨191, 21, 1355, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨191, 21, 1355, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0029 : accepted blocks[29]! = true :=
(congrArg accepted (show blocks[29]! = ⟨191, 21, 1355, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨191, 21, 1355, .unchanged⟩).trans block_0029_decision)

#print axioms block_0029_decision
#print axioms block_0029

theorem block_0030_decision : searchedAccepted ⟨212, 1, 611, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨212, 1, 611, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0030 : accepted blocks[30]! = true :=
(congrArg accepted (show blocks[30]! = ⟨212, 1, 611, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨212, 1, 611, .unchanged⟩).trans block_0030_decision)

#print axioms block_0030_decision
#print axioms block_0030

theorem block_0031_decision : searchedAccepted ⟨213, 1, 612, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨213, 1, 612, .complement⟩).symm.trans (by decide +kernel)

theorem block_0031 : accepted blocks[31]! = true :=
(congrArg accepted (show blocks[31]! = ⟨213, 1, 612, .complement⟩ from rfl)).trans
    ((searched_eq ⟨213, 1, 612, .complement⟩).trans block_0031_decision)

#print axioms block_0031_decision
#print axioms block_0031

theorem group_00 : checkedRange 0 32 :=
  (range_cons (start := 0) (count := 31) block_0000 (range_cons (start := 1) (count := 30) block_0001 (range_cons (start := 2) (count := 29) block_0002 (range_cons (start := 3) (count := 28) block_0003 (range_cons (start := 4) (count := 27) block_0004 (range_cons (start := 5) (count := 26) block_0005 (range_cons (start := 6) (count := 25) block_0006 (range_cons (start := 7) (count := 24) block_0007 (range_cons (start := 8) (count := 23) block_0008 (range_cons (start := 9) (count := 22) block_0009 (range_cons (start := 10) (count := 21) block_0010 (range_cons (start := 11) (count := 20) block_0011 (range_cons (start := 12) (count := 19) block_0012 (range_cons (start := 13) (count := 18) block_0013 (range_cons (start := 14) (count := 17) block_0014 (range_cons (start := 15) (count := 16) block_0015 (range_cons (start := 16) (count := 15) block_0016 (range_cons (start := 17) (count := 14) block_0017 (range_cons (start := 18) (count := 13) block_0018 (range_cons (start := 19) (count := 12) block_0019 (range_cons (start := 20) (count := 11) block_0020 (range_cons (start := 21) (count := 10) block_0021 (range_cons (start := 22) (count := 9) block_0022 (range_cons (start := 23) (count := 8) block_0023 (range_cons (start := 24) (count := 7) block_0024 (range_cons (start := 25) (count := 6) block_0025 (range_cons (start := 26) (count := 5) block_0026 (range_cons (start := 27) (count := 4) block_0027 (range_cons (start := 28) (count := 3) block_0028 (range_cons (start := 29) (count := 2) block_0029 (range_cons (start := 30) (count := 1) block_0030 (range_cons (start := 31) (count := 0) block_0031 (range_nil 32)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
