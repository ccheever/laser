import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0800_decision : searchedAccepted ⟨4007, 2, 4144, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4007, 2, 4144, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0800 : accepted blocks[800]! = true :=
(congrArg accepted (show blocks[800]! = ⟨4007, 2, 4144, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4007, 2, 4144, .unchanged⟩).trans block_0800_decision)

#print axioms block_0800_decision
#print axioms block_0800

theorem block_0801_decision : searchedAccepted ⟨4009, 2, 4146, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4009, 2, 4146, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0801 : accepted blocks[801]! = true :=
(congrArg accepted (show blocks[801]! = ⟨4009, 2, 4146, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4009, 2, 4146, .unchanged⟩).trans block_0801_decision)

#print axioms block_0801_decision
#print axioms block_0801

theorem block_0802_decision : searchedAccepted ⟨4011, 2, 4148, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4011, 2, 4148, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0802 : accepted blocks[802]! = true :=
(congrArg accepted (show blocks[802]! = ⟨4011, 2, 4148, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨4011, 2, 4148, .deleteJump⟩).trans block_0802_decision)

#print axioms block_0802_decision
#print axioms block_0802

theorem block_0803_decision : searchedAccepted ⟨4013, 1, 4149, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4013, 1, 4149, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0803 : accepted blocks[803]! = true :=
(congrArg accepted (show blocks[803]! = ⟨4013, 1, 4149, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4013, 1, 4149, .unchanged⟩).trans block_0803_decision)

#print axioms block_0803_decision
#print axioms block_0803

theorem block_0804_decision : searchedAccepted ⟨4014, 2, 4150, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4014, 2, 4150, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0804 : accepted blocks[804]! = true :=
(congrArg accepted (show blocks[804]! = ⟨4014, 2, 4150, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4014, 2, 4150, .unchanged⟩).trans block_0804_decision)

#print axioms block_0804_decision
#print axioms block_0804

theorem block_0805_decision : searchedAccepted ⟨4016, 2, 4152, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4016, 2, 4152, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0805 : accepted blocks[805]! = true :=
(congrArg accepted (show blocks[805]! = ⟨4016, 2, 4152, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4016, 2, 4152, .unchanged⟩).trans block_0805_decision)

#print axioms block_0805_decision
#print axioms block_0805

theorem block_0806_decision : searchedAccepted ⟨4018, 3, 4154, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4018, 3, 4154, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0806 : accepted blocks[806]! = true :=
(congrArg accepted (show blocks[806]! = ⟨4018, 3, 4154, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4018, 3, 4154, .unchanged⟩).trans block_0806_decision)

#print axioms block_0806_decision
#print axioms block_0806

theorem block_0807_decision : searchedAccepted ⟨4021, 2, 4157, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4021, 2, 4157, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0807 : accepted blocks[807]! = true :=
(congrArg accepted (show blocks[807]! = ⟨4021, 2, 4157, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4021, 2, 4157, .unchanged⟩).trans block_0807_decision)

#print axioms block_0807_decision
#print axioms block_0807

theorem block_0808_decision : searchedAccepted ⟨4023, 3, 4159, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4023, 3, 4159, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0808 : accepted blocks[808]! = true :=
(congrArg accepted (show blocks[808]! = ⟨4023, 3, 4159, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4023, 3, 4159, .unchanged⟩).trans block_0808_decision)

#print axioms block_0808_decision
#print axioms block_0808

theorem block_0809_decision : searchedAccepted ⟨4026, 2, 4162, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4026, 2, 4162, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0809 : accepted blocks[809]! = true :=
(congrArg accepted (show blocks[809]! = ⟨4026, 2, 4162, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4026, 2, 4162, .unchanged⟩).trans block_0809_decision)

#print axioms block_0809_decision
#print axioms block_0809

theorem block_0810_decision : searchedAccepted ⟨4028, 3, 4164, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4028, 3, 4164, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0810 : accepted blocks[810]! = true :=
(congrArg accepted (show blocks[810]! = ⟨4028, 3, 4164, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4028, 3, 4164, .unchanged⟩).trans block_0810_decision)

#print axioms block_0810_decision
#print axioms block_0810

theorem block_0811_decision : searchedAccepted ⟨4031, 2, 4167, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4031, 2, 4167, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0811 : accepted blocks[811]! = true :=
(congrArg accepted (show blocks[811]! = ⟨4031, 2, 4167, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4031, 2, 4167, .unchanged⟩).trans block_0811_decision)

#print axioms block_0811_decision
#print axioms block_0811

theorem block_0812_decision : searchedAccepted ⟨4033, 3, 4169, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4033, 3, 4169, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0812 : accepted blocks[812]! = true :=
(congrArg accepted (show blocks[812]! = ⟨4033, 3, 4169, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4033, 3, 4169, .unchanged⟩).trans block_0812_decision)

#print axioms block_0812_decision
#print axioms block_0812

theorem block_0813_decision : searchedAccepted ⟨4036, 2, 4172, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4036, 2, 4172, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0813 : accepted blocks[813]! = true :=
(congrArg accepted (show blocks[813]! = ⟨4036, 2, 4172, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4036, 2, 4172, .unchanged⟩).trans block_0813_decision)

#print axioms block_0813_decision
#print axioms block_0813

theorem block_0814_decision : searchedAccepted ⟨4038, 3, 4174, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4038, 3, 4174, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0814 : accepted blocks[814]! = true :=
(congrArg accepted (show blocks[814]! = ⟨4038, 3, 4174, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4038, 3, 4174, .unchanged⟩).trans block_0814_decision)

#print axioms block_0814_decision
#print axioms block_0814

theorem block_0815_decision : searchedAccepted ⟨4041, 2, 4177, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4041, 2, 4177, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0815 : accepted blocks[815]! = true :=
(congrArg accepted (show blocks[815]! = ⟨4041, 2, 4177, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4041, 2, 4177, .unchanged⟩).trans block_0815_decision)

#print axioms block_0815_decision
#print axioms block_0815

theorem block_0816_decision : searchedAccepted ⟨4043, 3, 4179, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4043, 3, 4179, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0816 : accepted blocks[816]! = true :=
(congrArg accepted (show blocks[816]! = ⟨4043, 3, 4179, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4043, 3, 4179, .unchanged⟩).trans block_0816_decision)

#print axioms block_0816_decision
#print axioms block_0816

theorem block_0817_decision : searchedAccepted ⟨4046, 2, 4182, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4046, 2, 4182, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0817 : accepted blocks[817]! = true :=
(congrArg accepted (show blocks[817]! = ⟨4046, 2, 4182, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4046, 2, 4182, .unchanged⟩).trans block_0817_decision)

#print axioms block_0817_decision
#print axioms block_0817

theorem block_0818_decision : searchedAccepted ⟨4048, 3, 4184, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4048, 3, 4184, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0818 : accepted blocks[818]! = true :=
(congrArg accepted (show blocks[818]! = ⟨4048, 3, 4184, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4048, 3, 4184, .unchanged⟩).trans block_0818_decision)

#print axioms block_0818_decision
#print axioms block_0818

theorem block_0819_decision : searchedAccepted ⟨4051, 2, 4187, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4051, 2, 4187, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0819 : accepted blocks[819]! = true :=
(congrArg accepted (show blocks[819]! = ⟨4051, 2, 4187, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4051, 2, 4187, .unchanged⟩).trans block_0819_decision)

#print axioms block_0819_decision
#print axioms block_0819

theorem block_0820_decision : searchedAccepted ⟨4053, 3, 4189, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4053, 3, 4189, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0820 : accepted blocks[820]! = true :=
(congrArg accepted (show blocks[820]! = ⟨4053, 3, 4189, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4053, 3, 4189, .unchanged⟩).trans block_0820_decision)

#print axioms block_0820_decision
#print axioms block_0820

theorem block_0821_decision : searchedAccepted ⟨4056, 2, 4192, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4056, 2, 4192, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0821 : accepted blocks[821]! = true :=
(congrArg accepted (show blocks[821]! = ⟨4056, 2, 4192, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4056, 2, 4192, .unchanged⟩).trans block_0821_decision)

#print axioms block_0821_decision
#print axioms block_0821

theorem block_0822_decision : searchedAccepted ⟨4058, 3, 4194, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4058, 3, 4194, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0822 : accepted blocks[822]! = true :=
(congrArg accepted (show blocks[822]! = ⟨4058, 3, 4194, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4058, 3, 4194, .unchanged⟩).trans block_0822_decision)

#print axioms block_0822_decision
#print axioms block_0822

theorem block_0823_decision : searchedAccepted ⟨4061, 2, 4197, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4061, 2, 4197, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0823 : accepted blocks[823]! = true :=
(congrArg accepted (show blocks[823]! = ⟨4061, 2, 4197, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4061, 2, 4197, .unchanged⟩).trans block_0823_decision)

#print axioms block_0823_decision
#print axioms block_0823

theorem block_0824_decision : searchedAccepted ⟨4063, 3, 4199, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4063, 3, 4199, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0824 : accepted blocks[824]! = true :=
(congrArg accepted (show blocks[824]! = ⟨4063, 3, 4199, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4063, 3, 4199, .unchanged⟩).trans block_0824_decision)

#print axioms block_0824_decision
#print axioms block_0824

theorem block_0825_decision : searchedAccepted ⟨4066, 2, 4202, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4066, 2, 4202, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0825 : accepted blocks[825]! = true :=
(congrArg accepted (show blocks[825]! = ⟨4066, 2, 4202, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4066, 2, 4202, .unchanged⟩).trans block_0825_decision)

#print axioms block_0825_decision
#print axioms block_0825

theorem block_0826_decision : searchedAccepted ⟨4068, 3, 4204, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4068, 3, 4204, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0826 : accepted blocks[826]! = true :=
(congrArg accepted (show blocks[826]! = ⟨4068, 3, 4204, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4068, 3, 4204, .unchanged⟩).trans block_0826_decision)

#print axioms block_0826_decision
#print axioms block_0826

theorem block_0827_decision : searchedAccepted ⟨4071, 2, 4207, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4071, 2, 4207, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0827 : accepted blocks[827]! = true :=
(congrArg accepted (show blocks[827]! = ⟨4071, 2, 4207, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4071, 2, 4207, .unchanged⟩).trans block_0827_decision)

#print axioms block_0827_decision
#print axioms block_0827

theorem block_0828_decision : searchedAccepted ⟨4073, 3, 4209, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4073, 3, 4209, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0828 : accepted blocks[828]! = true :=
(congrArg accepted (show blocks[828]! = ⟨4073, 3, 4209, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4073, 3, 4209, .unchanged⟩).trans block_0828_decision)

#print axioms block_0828_decision
#print axioms block_0828

theorem block_0829_decision : searchedAccepted ⟨4076, 2, 4212, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4076, 2, 4212, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0829 : accepted blocks[829]! = true :=
(congrArg accepted (show blocks[829]! = ⟨4076, 2, 4212, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4076, 2, 4212, .unchanged⟩).trans block_0829_decision)

#print axioms block_0829_decision
#print axioms block_0829

theorem block_0830_decision : searchedAccepted ⟨4078, 3, 4214, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4078, 3, 4214, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0830 : accepted blocks[830]! = true :=
(congrArg accepted (show blocks[830]! = ⟨4078, 3, 4214, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4078, 3, 4214, .unchanged⟩).trans block_0830_decision)

#print axioms block_0830_decision
#print axioms block_0830

theorem block_0831_decision : searchedAccepted ⟨4081, 2, 4217, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨4081, 2, 4217, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0831 : accepted blocks[831]! = true :=
(congrArg accepted (show blocks[831]! = ⟨4081, 2, 4217, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4081, 2, 4217, .unchanged⟩).trans block_0831_decision)

#print axioms block_0831_decision
#print axioms block_0831

theorem group_25 : checkedRange 800 32 :=
  (range_cons (start := 800) (count := 31) block_0800 (range_cons (start := 801) (count := 30) block_0801 (range_cons (start := 802) (count := 29) block_0802 (range_cons (start := 803) (count := 28) block_0803 (range_cons (start := 804) (count := 27) block_0804 (range_cons (start := 805) (count := 26) block_0805 (range_cons (start := 806) (count := 25) block_0806 (range_cons (start := 807) (count := 24) block_0807 (range_cons (start := 808) (count := 23) block_0808 (range_cons (start := 809) (count := 22) block_0809 (range_cons (start := 810) (count := 21) block_0810 (range_cons (start := 811) (count := 20) block_0811 (range_cons (start := 812) (count := 19) block_0812 (range_cons (start := 813) (count := 18) block_0813 (range_cons (start := 814) (count := 17) block_0814 (range_cons (start := 815) (count := 16) block_0815 (range_cons (start := 816) (count := 15) block_0816 (range_cons (start := 817) (count := 14) block_0817 (range_cons (start := 818) (count := 13) block_0818 (range_cons (start := 819) (count := 12) block_0819 (range_cons (start := 820) (count := 11) block_0820 (range_cons (start := 821) (count := 10) block_0821 (range_cons (start := 822) (count := 9) block_0822 (range_cons (start := 823) (count := 8) block_0823 (range_cons (start := 824) (count := 7) block_0824 (range_cons (start := 825) (count := 6) block_0825 (range_cons (start := 826) (count := 5) block_0826 (range_cons (start := 827) (count := 4) block_0827 (range_cons (start := 828) (count := 3) block_0828 (range_cons (start := 829) (count := 2) block_0829 (range_cons (start := 830) (count := 1) block_0830 (range_cons (start := 831) (count := 0) block_0831 (range_nil 832)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
