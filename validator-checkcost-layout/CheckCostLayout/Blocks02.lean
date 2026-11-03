import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0064_decision : searchedAccepted ⟨570, 2, 2552, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨570, 2, 2552, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0064 : accepted blocks[64]! = true :=
(congrArg accepted (show blocks[64]! = ⟨570, 2, 2552, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨570, 2, 2552, .unchanged⟩).trans block_0064_decision)

#print axioms block_0064_decision
#print axioms block_0064

theorem block_0065_decision : searchedAccepted ⟨572, 1, 924, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨572, 1, 924, .complement⟩).symm.trans (by decide +kernel)

theorem block_0065 : accepted blocks[65]! = true :=
(congrArg accepted (show blocks[65]! = ⟨572, 1, 924, .complement⟩ from rfl)).trans
    ((searched_eq ⟨572, 1, 924, .complement⟩).trans block_0065_decision)

#print axioms block_0065_decision
#print axioms block_0065

theorem block_0066_decision : searchedAccepted ⟨573, 17, 2554, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨573, 17, 2554, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0066 : accepted blocks[66]! = true :=
(congrArg accepted (show blocks[66]! = ⟨573, 17, 2554, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨573, 17, 2554, .unchanged⟩).trans block_0066_decision)

#print axioms block_0066_decision
#print axioms block_0066

theorem block_0067_decision : searchedAccepted ⟨590, 2, 925, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨590, 2, 925, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0067 : accepted blocks[67]! = true :=
(congrArg accepted (show blocks[67]! = ⟨590, 2, 925, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨590, 2, 925, .unchanged⟩).trans block_0067_decision)

#print axioms block_0067_decision
#print axioms block_0067

theorem block_0068_decision : searchedAccepted ⟨592, 3, 927, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨592, 3, 927, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0068 : accepted blocks[68]! = true :=
(congrArg accepted (show blocks[68]! = ⟨592, 3, 927, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨592, 3, 927, .unchanged⟩).trans block_0068_decision)

#print axioms block_0068_decision
#print axioms block_0068

theorem block_0069_decision : searchedAccepted ⟨595, 7, 930, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨595, 7, 930, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0069 : accepted blocks[69]! = true :=
(congrArg accepted (show blocks[69]! = ⟨595, 7, 930, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨595, 7, 930, .unchanged⟩).trans block_0069_decision)

#print axioms block_0069_decision
#print axioms block_0069

theorem block_0070_decision : searchedAccepted ⟨602, 45, 937, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨602, 45, 937, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0070 : accepted blocks[70]! = true :=
(congrArg accepted (show blocks[70]! = ⟨602, 45, 937, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨602, 45, 937, .deleteJump⟩).trans block_0070_decision)

#print axioms block_0070_decision
#print axioms block_0070

theorem block_0071_decision : searchedAccepted ⟨647, 3, 981, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨647, 3, 981, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0071 : accepted blocks[71]! = true :=
(congrArg accepted (show blocks[71]! = ⟨647, 3, 981, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨647, 3, 981, .unchanged⟩).trans block_0071_decision)

#print axioms block_0071_decision
#print axioms block_0071

theorem block_0072_decision : searchedAccepted ⟨650, 2, 992, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨650, 2, 992, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0072 : accepted blocks[72]! = true :=
(congrArg accepted (show blocks[72]! = ⟨650, 2, 992, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨650, 2, 992, .unchanged⟩).trans block_0072_decision)

#print axioms block_0072_decision
#print axioms block_0072

theorem block_0073_decision : searchedAccepted ⟨652, 3, 994, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨652, 3, 994, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0073 : accepted blocks[73]! = true :=
(congrArg accepted (show blocks[73]! = ⟨652, 3, 994, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨652, 3, 994, .unchanged⟩).trans block_0073_decision)

#print axioms block_0073_decision
#print axioms block_0073

theorem block_0074_decision : searchedAccepted ⟨655, 11, 997, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨655, 11, 997, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0074 : accepted blocks[74]! = true :=
(congrArg accepted (show blocks[74]! = ⟨655, 11, 997, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨655, 11, 997, .unchanged⟩).trans block_0074_decision)

#print axioms block_0074_decision
#print axioms block_0074

theorem block_0075_decision : searchedAccepted ⟨666, 7, 1244, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨666, 7, 1244, .complement⟩).symm.trans (by decide +kernel)

theorem block_0075 : accepted blocks[75]! = true :=
(congrArg accepted (show blocks[75]! = ⟨666, 7, 1244, .complement⟩ from rfl)).trans
    ((searched_eq ⟨666, 7, 1244, .complement⟩).trans block_0075_decision)

#print axioms block_0075_decision
#print axioms block_0075

theorem block_0076_decision : searchedAccepted ⟨673, 2, 2571, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨673, 2, 2571, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0076 : accepted blocks[76]! = true :=
(congrArg accepted (show blocks[76]! = ⟨673, 2, 2571, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨673, 2, 2571, .unchanged⟩).trans block_0076_decision)

#print axioms block_0076_decision
#print axioms block_0076

theorem block_0077_decision : searchedAccepted ⟨675, 1, 1251, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨675, 1, 1251, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0077 : accepted blocks[77]! = true :=
(congrArg accepted (show blocks[77]! = ⟨675, 1, 1251, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨675, 1, 1251, .unchanged⟩).trans block_0077_decision)

#print axioms block_0077_decision
#print axioms block_0077

theorem block_0078_decision : searchedAccepted ⟨676, 1, 499, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨676, 1, 499, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0078 : accepted blocks[78]! = true :=
(congrArg accepted (show blocks[78]! = ⟨676, 1, 499, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨676, 1, 499, .deleteJump⟩).trans block_0078_decision)

#print axioms block_0078_decision
#print axioms block_0078

theorem block_0079_decision : searchedAccepted ⟨677, 6, 499, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨677, 6, 499, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0079 : accepted blocks[79]! = true :=
(congrArg accepted (show blocks[79]! = ⟨677, 6, 499, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨677, 6, 499, .unchanged⟩).trans block_0079_decision)

#print axioms block_0079_decision
#print axioms block_0079

theorem block_0080_decision : searchedAccepted ⟨683, 55, 505, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨683, 55, 505, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0080 : accepted blocks[80]! = true :=
(congrArg accepted (show blocks[80]! = ⟨683, 55, 505, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨683, 55, 505, .unchanged⟩).trans block_0080_decision)

#print axioms block_0080_decision
#print axioms block_0080

theorem block_0081_decision : searchedAccepted ⟨738, 18, 560, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨738, 18, 560, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0081 : accepted blocks[81]! = true :=
(congrArg accepted (show blocks[81]! = ⟨738, 18, 560, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨738, 18, 560, .deleteJump⟩).trans block_0081_decision)

#print axioms block_0081_decision
#print axioms block_0081

theorem block_0082_decision : searchedAccepted ⟨756, 2, 577, .complement⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨756, 2, 577, .complement⟩).symm.trans (by decide +kernel)

theorem block_0082 : accepted blocks[82]! = true :=
(congrArg accepted (show blocks[82]! = ⟨756, 2, 577, .complement⟩ from rfl)).trans
    ((searched_eq ⟨756, 2, 577, .complement⟩).trans block_0082_decision)

#print axioms block_0082_decision
#print axioms block_0082

theorem block_0083_decision : searchedAccepted ⟨758, 3, 2573, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨758, 3, 2573, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0083 : accepted blocks[83]! = true :=
(congrArg accepted (show blocks[83]! = ⟨758, 3, 2573, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨758, 3, 2573, .unchanged⟩).trans block_0083_decision)

#print axioms block_0083_decision
#print axioms block_0083

theorem block_0084_decision : searchedAccepted ⟨761, 3, 2576, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨761, 3, 2576, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0084 : accepted blocks[84]! = true :=
(congrArg accepted (show blocks[84]! = ⟨761, 3, 2576, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨761, 3, 2576, .unchanged⟩).trans block_0084_decision)

#print axioms block_0084_decision
#print axioms block_0084

theorem block_0085_decision : searchedAccepted ⟨764, 27, 2579, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨764, 27, 2579, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0085 : accepted blocks[85]! = true :=
(congrArg accepted (show blocks[85]! = ⟨764, 27, 2579, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨764, 27, 2579, .unchanged⟩).trans block_0085_decision)

#print axioms block_0085_decision
#print axioms block_0085

theorem block_0086_decision : searchedAccepted ⟨791, 3, 2606, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨791, 3, 2606, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0086 : accepted blocks[86]! = true :=
(congrArg accepted (show blocks[86]! = ⟨791, 3, 2606, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨791, 3, 2606, .unchanged⟩).trans block_0086_decision)

#print axioms block_0086_decision
#print axioms block_0086

theorem block_0087_decision : searchedAccepted ⟨794, 2, 2609, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨794, 2, 2609, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0087 : accepted blocks[87]! = true :=
(congrArg accepted (show blocks[87]! = ⟨794, 2, 2609, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨794, 2, 2609, .unchanged⟩).trans block_0087_decision)

#print axioms block_0087_decision
#print axioms block_0087

theorem block_0088_decision : searchedAccepted ⟨796, 1, 2611, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨796, 1, 2611, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0088 : accepted blocks[88]! = true :=
(congrArg accepted (show blocks[88]! = ⟨796, 1, 2611, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨796, 1, 2611, .unchanged⟩).trans block_0088_decision)

#print axioms block_0088_decision
#print axioms block_0088

theorem block_0089_decision : searchedAccepted ⟨797, 34, 2612, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨797, 34, 2612, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0089 : accepted blocks[89]! = true :=
(congrArg accepted (show blocks[89]! = ⟨797, 34, 2612, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨797, 34, 2612, .unchanged⟩).trans block_0089_decision)

#print axioms block_0089_decision
#print axioms block_0089

theorem block_0090_decision : searchedAccepted ⟨831, 2, 2646, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨831, 2, 2646, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0090 : accepted blocks[90]! = true :=
(congrArg accepted (show blocks[90]! = ⟨831, 2, 2646, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨831, 2, 2646, .unchanged⟩).trans block_0090_decision)

#print axioms block_0090_decision
#print axioms block_0090

theorem block_0091_decision : searchedAccepted ⟨833, 1, 2648, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨833, 1, 2648, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0091 : accepted blocks[91]! = true :=
(congrArg accepted (show blocks[91]! = ⟨833, 1, 2648, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨833, 1, 2648, .deleteJump⟩).trans block_0091_decision)

#print axioms block_0091_decision
#print axioms block_0091

theorem block_0092_decision : searchedAccepted ⟨834, 1, 2648, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨834, 1, 2648, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0092 : accepted blocks[92]! = true :=
(congrArg accepted (show blocks[92]! = ⟨834, 1, 2648, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨834, 1, 2648, .unchanged⟩).trans block_0092_decision)

#print axioms block_0092_decision
#print axioms block_0092

theorem block_0093_decision : searchedAccepted ⟨835, 3, 579, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨835, 3, 579, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0093 : accepted blocks[93]! = true :=
(congrArg accepted (show blocks[93]! = ⟨835, 3, 579, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨835, 3, 579, .unchanged⟩).trans block_0093_decision)

#print axioms block_0093_decision
#print axioms block_0093

theorem block_0094_decision : searchedAccepted ⟨838, 2, 582, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨838, 2, 582, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0094 : accepted blocks[94]! = true :=
(congrArg accepted (show blocks[94]! = ⟨838, 2, 582, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨838, 2, 582, .unchanged⟩).trans block_0094_decision)

#print axioms block_0094_decision
#print axioms block_0094

theorem block_0095_decision : searchedAccepted ⟨840, 1, 584, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨840, 1, 584, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0095 : accepted blocks[95]! = true :=
(congrArg accepted (show blocks[95]! = ⟨840, 1, 584, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨840, 1, 584, .unchanged⟩).trans block_0095_decision)

#print axioms block_0095_decision
#print axioms block_0095

theorem group_02 : checkedRange 64 32 :=
  (range_cons (start := 64) (count := 31) block_0064 (range_cons (start := 65) (count := 30) block_0065 (range_cons (start := 66) (count := 29) block_0066 (range_cons (start := 67) (count := 28) block_0067 (range_cons (start := 68) (count := 27) block_0068 (range_cons (start := 69) (count := 26) block_0069 (range_cons (start := 70) (count := 25) block_0070 (range_cons (start := 71) (count := 24) block_0071 (range_cons (start := 72) (count := 23) block_0072 (range_cons (start := 73) (count := 22) block_0073 (range_cons (start := 74) (count := 21) block_0074 (range_cons (start := 75) (count := 20) block_0075 (range_cons (start := 76) (count := 19) block_0076 (range_cons (start := 77) (count := 18) block_0077 (range_cons (start := 78) (count := 17) block_0078 (range_cons (start := 79) (count := 16) block_0079 (range_cons (start := 80) (count := 15) block_0080 (range_cons (start := 81) (count := 14) block_0081 (range_cons (start := 82) (count := 13) block_0082 (range_cons (start := 83) (count := 12) block_0083 (range_cons (start := 84) (count := 11) block_0084 (range_cons (start := 85) (count := 10) block_0085 (range_cons (start := 86) (count := 9) block_0086 (range_cons (start := 87) (count := 8) block_0087 (range_cons (start := 88) (count := 7) block_0088 (range_cons (start := 89) (count := 6) block_0089 (range_cons (start := 90) (count := 5) block_0090 (range_cons (start := 91) (count := 4) block_0091 (range_cons (start := 92) (count := 3) block_0092 (range_cons (start := 93) (count := 2) block_0093 (range_cons (start := 94) (count := 1) block_0094 (range_cons (start := 95) (count := 0) block_0095 (range_nil 96)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
