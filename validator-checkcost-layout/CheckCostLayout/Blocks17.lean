import CheckCostLayout.Parameterized

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem block_0544_decision : searchedAccepted ⟨3053, 1, 3642, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3053, 1, 3642, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0544 : accepted blocks[544]! = true :=
(congrArg accepted (show blocks[544]! = ⟨3053, 1, 3642, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3053, 1, 3642, .deleteJump⟩).trans block_0544_decision)

#print axioms block_0544_decision
#print axioms block_0544

theorem block_0545_decision : searchedAccepted ⟨3054, 7, 3642, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3054, 7, 3642, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0545 : accepted blocks[545]! = true :=
(congrArg accepted (show blocks[545]! = ⟨3054, 7, 3642, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3054, 7, 3642, .unchanged⟩).trans block_0545_decision)

#print axioms block_0545_decision
#print axioms block_0545

theorem block_0546_decision : searchedAccepted ⟨3061, 5, 3649, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3061, 5, 3649, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0546 : accepted blocks[546]! = true :=
(congrArg accepted (show blocks[546]! = ⟨3061, 5, 3649, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3061, 5, 3649, .deleteJump⟩).trans block_0546_decision)

#print axioms block_0546_decision
#print axioms block_0546

theorem block_0547_decision : searchedAccepted ⟨3066, 1, 3653, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3066, 1, 3653, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0547 : accepted blocks[547]! = true :=
(congrArg accepted (show blocks[547]! = ⟨3066, 1, 3653, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3066, 1, 3653, .unchanged⟩).trans block_0547_decision)

#print axioms block_0547_decision
#print axioms block_0547

theorem block_0548_decision : searchedAccepted ⟨3067, 3, 3654, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3067, 3, 3654, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0548 : accepted blocks[548]! = true :=
(congrArg accepted (show blocks[548]! = ⟨3067, 3, 3654, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3067, 3, 3654, .unchanged⟩).trans block_0548_decision)

#print axioms block_0548_decision
#print axioms block_0548

theorem block_0549_decision : searchedAccepted ⟨3070, 1, 3657, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3070, 1, 3657, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0549 : accepted blocks[549]! = true :=
(congrArg accepted (show blocks[549]! = ⟨3070, 1, 3657, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3070, 1, 3657, .deleteJump⟩).trans block_0549_decision)

#print axioms block_0549_decision
#print axioms block_0549

theorem block_0550_decision : searchedAccepted ⟨3071, 4, 3657, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3071, 4, 3657, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0550 : accepted blocks[550]! = true :=
(congrArg accepted (show blocks[550]! = ⟨3071, 4, 3657, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3071, 4, 3657, .unchanged⟩).trans block_0550_decision)

#print axioms block_0550_decision
#print axioms block_0550

theorem block_0551_decision : searchedAccepted ⟨3075, 4, 3661, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3075, 4, 3661, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0551 : accepted blocks[551]! = true :=
(congrArg accepted (show blocks[551]! = ⟨3075, 4, 3661, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3075, 4, 3661, .deleteJump⟩).trans block_0551_decision)

#print axioms block_0551_decision
#print axioms block_0551

theorem block_0552_decision : searchedAccepted ⟨3079, 1, 3664, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3079, 1, 3664, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0552 : accepted blocks[552]! = true :=
(congrArg accepted (show blocks[552]! = ⟨3079, 1, 3664, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3079, 1, 3664, .unchanged⟩).trans block_0552_decision)

#print axioms block_0552_decision
#print axioms block_0552

theorem block_0553_decision : searchedAccepted ⟨3080, 3, 3665, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3080, 3, 3665, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0553 : accepted blocks[553]! = true :=
(congrArg accepted (show blocks[553]! = ⟨3080, 3, 3665, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3080, 3, 3665, .unchanged⟩).trans block_0553_decision)

#print axioms block_0553_decision
#print axioms block_0553

theorem block_0554_decision : searchedAccepted ⟨3083, 1, 3668, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3083, 1, 3668, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0554 : accepted blocks[554]! = true :=
(congrArg accepted (show blocks[554]! = ⟨3083, 1, 3668, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3083, 1, 3668, .deleteJump⟩).trans block_0554_decision)

#print axioms block_0554_decision
#print axioms block_0554

theorem block_0555_decision : searchedAccepted ⟨3084, 4, 3668, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3084, 4, 3668, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0555 : accepted blocks[555]! = true :=
(congrArg accepted (show blocks[555]! = ⟨3084, 4, 3668, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3084, 4, 3668, .unchanged⟩).trans block_0555_decision)

#print axioms block_0555_decision
#print axioms block_0555

theorem block_0556_decision : searchedAccepted ⟨3088, 4, 3672, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3088, 4, 3672, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0556 : accepted blocks[556]! = true :=
(congrArg accepted (show blocks[556]! = ⟨3088, 4, 3672, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3088, 4, 3672, .deleteJump⟩).trans block_0556_decision)

#print axioms block_0556_decision
#print axioms block_0556

theorem block_0557_decision : searchedAccepted ⟨3092, 1, 3675, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3092, 1, 3675, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0557 : accepted blocks[557]! = true :=
(congrArg accepted (show blocks[557]! = ⟨3092, 1, 3675, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3092, 1, 3675, .unchanged⟩).trans block_0557_decision)

#print axioms block_0557_decision
#print axioms block_0557

theorem block_0558_decision : searchedAccepted ⟨3093, 3, 3676, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3093, 3, 3676, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0558 : accepted blocks[558]! = true :=
(congrArg accepted (show blocks[558]! = ⟨3093, 3, 3676, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3093, 3, 3676, .unchanged⟩).trans block_0558_decision)

#print axioms block_0558_decision
#print axioms block_0558

theorem block_0559_decision : searchedAccepted ⟨3096, 1, 3679, .deleteJump⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3096, 1, 3679, .deleteJump⟩).symm.trans (by decide +kernel)

theorem block_0559 : accepted blocks[559]! = true :=
(congrArg accepted (show blocks[559]! = ⟨3096, 1, 3679, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3096, 1, 3679, .deleteJump⟩).trans block_0559_decision)

#print axioms block_0559_decision
#print axioms block_0559

theorem block_0560_decision : searchedAccepted ⟨3097, 4, 3679, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3097, 4, 3679, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0560 : accepted blocks[560]! = true :=
(congrArg accepted (show blocks[560]! = ⟨3097, 4, 3679, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3097, 4, 3679, .unchanged⟩).trans block_0560_decision)

#print axioms block_0560_decision
#print axioms block_0560

theorem block_0561_decision : searchedAccepted ⟨3101, 2, 3683, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3101, 2, 3683, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0561 : accepted blocks[561]! = true :=
(congrArg accepted (show blocks[561]! = ⟨3101, 2, 3683, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3101, 2, 3683, .unchanged⟩).trans block_0561_decision)

#print axioms block_0561_decision
#print axioms block_0561

theorem block_0562_decision : searchedAccepted ⟨3103, 3, 3685, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3103, 3, 3685, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0562 : accepted blocks[562]! = true :=
(congrArg accepted (show blocks[562]! = ⟨3103, 3, 3685, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3103, 3, 3685, .unchanged⟩).trans block_0562_decision)

#print axioms block_0562_decision
#print axioms block_0562

theorem block_0563_decision : searchedAccepted ⟨3106, 2, 3688, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3106, 2, 3688, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0563 : accepted blocks[563]! = true :=
(congrArg accepted (show blocks[563]! = ⟨3106, 2, 3688, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3106, 2, 3688, .unchanged⟩).trans block_0563_decision)

#print axioms block_0563_decision
#print axioms block_0563

theorem block_0564_decision : searchedAccepted ⟨3108, 3, 3690, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3108, 3, 3690, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0564 : accepted blocks[564]! = true :=
(congrArg accepted (show blocks[564]! = ⟨3108, 3, 3690, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3108, 3, 3690, .unchanged⟩).trans block_0564_decision)

#print axioms block_0564_decision
#print axioms block_0564

theorem block_0565_decision : searchedAccepted ⟨3111, 2, 3693, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3111, 2, 3693, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0565 : accepted blocks[565]! = true :=
(congrArg accepted (show blocks[565]! = ⟨3111, 2, 3693, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3111, 2, 3693, .unchanged⟩).trans block_0565_decision)

#print axioms block_0565_decision
#print axioms block_0565

theorem block_0566_decision : searchedAccepted ⟨3113, 3, 3695, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3113, 3, 3695, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0566 : accepted blocks[566]! = true :=
(congrArg accepted (show blocks[566]! = ⟨3113, 3, 3695, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3113, 3, 3695, .unchanged⟩).trans block_0566_decision)

#print axioms block_0566_decision
#print axioms block_0566

theorem block_0567_decision : searchedAccepted ⟨3116, 2, 3698, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3116, 2, 3698, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0567 : accepted blocks[567]! = true :=
(congrArg accepted (show blocks[567]! = ⟨3116, 2, 3698, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3116, 2, 3698, .unchanged⟩).trans block_0567_decision)

#print axioms block_0567_decision
#print axioms block_0567

theorem block_0568_decision : searchedAccepted ⟨3118, 3, 3700, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3118, 3, 3700, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0568 : accepted blocks[568]! = true :=
(congrArg accepted (show blocks[568]! = ⟨3118, 3, 3700, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3118, 3, 3700, .unchanged⟩).trans block_0568_decision)

#print axioms block_0568_decision
#print axioms block_0568

theorem block_0569_decision : searchedAccepted ⟨3121, 2, 3703, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3121, 2, 3703, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0569 : accepted blocks[569]! = true :=
(congrArg accepted (show blocks[569]! = ⟨3121, 2, 3703, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3121, 2, 3703, .unchanged⟩).trans block_0569_decision)

#print axioms block_0569_decision
#print axioms block_0569

theorem block_0570_decision : searchedAccepted ⟨3123, 3, 3705, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3123, 3, 3705, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0570 : accepted blocks[570]! = true :=
(congrArg accepted (show blocks[570]! = ⟨3123, 3, 3705, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3123, 3, 3705, .unchanged⟩).trans block_0570_decision)

#print axioms block_0570_decision
#print axioms block_0570

theorem block_0571_decision : searchedAccepted ⟨3126, 2, 3708, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3126, 2, 3708, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0571 : accepted blocks[571]! = true :=
(congrArg accepted (show blocks[571]! = ⟨3126, 2, 3708, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3126, 2, 3708, .unchanged⟩).trans block_0571_decision)

#print axioms block_0571_decision
#print axioms block_0571

theorem block_0572_decision : searchedAccepted ⟨3128, 3, 3710, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3128, 3, 3710, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0572 : accepted blocks[572]! = true :=
(congrArg accepted (show blocks[572]! = ⟨3128, 3, 3710, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3128, 3, 3710, .unchanged⟩).trans block_0572_decision)

#print axioms block_0572_decision
#print axioms block_0572

theorem block_0573_decision : searchedAccepted ⟨3131, 2, 3713, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3131, 2, 3713, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0573 : accepted blocks[573]! = true :=
(congrArg accepted (show blocks[573]! = ⟨3131, 2, 3713, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3131, 2, 3713, .unchanged⟩).trans block_0573_decision)

#print axioms block_0573_decision
#print axioms block_0573

theorem block_0574_decision : searchedAccepted ⟨3133, 3, 3715, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3133, 3, 3715, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0574 : accepted blocks[574]! = true :=
(congrArg accepted (show blocks[574]! = ⟨3133, 3, 3715, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3133, 3, 3715, .unchanged⟩).trans block_0574_decision)

#print axioms block_0574_decision
#print axioms block_0574

theorem block_0575_decision : searchedAccepted ⟨3136, 2, 3718, .unchanged⟩ = true :=
  (CheckCostLayout.Parameterized.frozen_eq ⟨3136, 2, 3718, .unchanged⟩).symm.trans (by decide +kernel)

theorem block_0575 : accepted blocks[575]! = true :=
(congrArg accepted (show blocks[575]! = ⟨3136, 2, 3718, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3136, 2, 3718, .unchanged⟩).trans block_0575_decision)

#print axioms block_0575_decision
#print axioms block_0575

theorem group_17 : checkedRange 544 32 :=
  (range_cons (start := 544) (count := 31) block_0544 (range_cons (start := 545) (count := 30) block_0545 (range_cons (start := 546) (count := 29) block_0546 (range_cons (start := 547) (count := 28) block_0547 (range_cons (start := 548) (count := 27) block_0548 (range_cons (start := 549) (count := 26) block_0549 (range_cons (start := 550) (count := 25) block_0550 (range_cons (start := 551) (count := 24) block_0551 (range_cons (start := 552) (count := 23) block_0552 (range_cons (start := 553) (count := 22) block_0553 (range_cons (start := 554) (count := 21) block_0554 (range_cons (start := 555) (count := 20) block_0555 (range_cons (start := 556) (count := 19) block_0556 (range_cons (start := 557) (count := 18) block_0557 (range_cons (start := 558) (count := 17) block_0558 (range_cons (start := 559) (count := 16) block_0559 (range_cons (start := 560) (count := 15) block_0560 (range_cons (start := 561) (count := 14) block_0561 (range_cons (start := 562) (count := 13) block_0562 (range_cons (start := 563) (count := 12) block_0563 (range_cons (start := 564) (count := 11) block_0564 (range_cons (start := 565) (count := 10) block_0565 (range_cons (start := 566) (count := 9) block_0566 (range_cons (start := 567) (count := 8) block_0567 (range_cons (start := 568) (count := 7) block_0568 (range_cons (start := 569) (count := 6) block_0569 (range_cons (start := 570) (count := 5) block_0570 (range_cons (start := 571) (count := 4) block_0571 (range_cons (start := 572) (count := 3) block_0572 (range_cons (start := 573) (count := 2) block_0573 (range_cons (start := 574) (count := 1) block_0574 (range_cons (start := 575) (count := 0) block_0575 (range_nil 576)))))))))))))))))))))))))))))))))


end CheckCostLayout.Blocks
