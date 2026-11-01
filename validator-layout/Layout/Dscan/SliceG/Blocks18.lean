import Layout.Dscan.SliceG.Searched

/-! [observed] Kernel checks for literal block indices 576–607.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem block_0576 : accepted blocks[576]! = true :=
  (congrArg accepted (show blocks[576]! = ⟨3138, 3, 3720, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3138, 3, 3720, .unchanged⟩).trans (by decide +kernel))
theorem block_0577 : accepted blocks[577]! = true :=
  (congrArg accepted (show blocks[577]! = ⟨3141, 2, 3723, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3141, 2, 3723, .unchanged⟩).trans (by decide +kernel))
theorem block_0578 : accepted blocks[578]! = true :=
  (congrArg accepted (show blocks[578]! = ⟨3143, 3, 3725, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3143, 3, 3725, .unchanged⟩).trans (by decide +kernel))
theorem block_0579 : accepted blocks[579]! = true :=
  (congrArg accepted (show blocks[579]! = ⟨3146, 2, 3728, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3146, 2, 3728, .unchanged⟩).trans (by decide +kernel))
theorem block_0580 : accepted blocks[580]! = true :=
  (congrArg accepted (show blocks[580]! = ⟨3148, 3, 3730, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3148, 3, 3730, .unchanged⟩).trans (by decide +kernel))
theorem block_0581 : accepted blocks[581]! = true :=
  (congrArg accepted (show blocks[581]! = ⟨3151, 2, 3733, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3151, 2, 3733, .unchanged⟩).trans (by decide +kernel))
theorem block_0582 : accepted blocks[582]! = true :=
  (congrArg accepted (show blocks[582]! = ⟨3153, 3, 3735, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3153, 3, 3735, .unchanged⟩).trans (by decide +kernel))
theorem block_0583 : accepted blocks[583]! = true :=
  (congrArg accepted (show blocks[583]! = ⟨3156, 2, 3738, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3156, 2, 3738, .unchanged⟩).trans (by decide +kernel))
theorem block_0584 : accepted blocks[584]! = true :=
  (congrArg accepted (show blocks[584]! = ⟨3158, 3, 3740, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3158, 3, 3740, .unchanged⟩).trans (by decide +kernel))
theorem block_0585 : accepted blocks[585]! = true :=
  (congrArg accepted (show blocks[585]! = ⟨3161, 2, 3743, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3161, 2, 3743, .unchanged⟩).trans (by decide +kernel))
theorem block_0586 : accepted blocks[586]! = true :=
  (congrArg accepted (show blocks[586]! = ⟨3163, 3, 3745, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3163, 3, 3745, .unchanged⟩).trans (by decide +kernel))
theorem block_0587 : accepted blocks[587]! = true :=
  (congrArg accepted (show blocks[587]! = ⟨3166, 2, 3748, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3166, 2, 3748, .unchanged⟩).trans (by decide +kernel))
theorem block_0588 : accepted blocks[588]! = true :=
  (congrArg accepted (show blocks[588]! = ⟨3168, 3, 3750, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3168, 3, 3750, .unchanged⟩).trans (by decide +kernel))
theorem block_0589 : accepted blocks[589]! = true :=
  (congrArg accepted (show blocks[589]! = ⟨3171, 2, 3753, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3171, 2, 3753, .unchanged⟩).trans (by decide +kernel))
theorem block_0590 : accepted blocks[590]! = true :=
  (congrArg accepted (show blocks[590]! = ⟨3173, 3, 3755, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3173, 3, 3755, .unchanged⟩).trans (by decide +kernel))
theorem block_0591 : accepted blocks[591]! = true :=
  (congrArg accepted (show blocks[591]! = ⟨3176, 2, 3758, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3176, 2, 3758, .unchanged⟩).trans (by decide +kernel))
theorem block_0592 : accepted blocks[592]! = true :=
  (congrArg accepted (show blocks[592]! = ⟨3178, 3, 3760, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3178, 3, 3760, .unchanged⟩).trans (by decide +kernel))
theorem block_0593 : accepted blocks[593]! = true :=
  (congrArg accepted (show blocks[593]! = ⟨3181, 2, 3763, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3181, 2, 3763, .unchanged⟩).trans (by decide +kernel))
theorem block_0594 : accepted blocks[594]! = true :=
  (congrArg accepted (show blocks[594]! = ⟨3183, 3, 3765, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3183, 3, 3765, .unchanged⟩).trans (by decide +kernel))
theorem block_0595 : accepted blocks[595]! = true :=
  (congrArg accepted (show blocks[595]! = ⟨3186, 2, 3768, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3186, 2, 3768, .unchanged⟩).trans (by decide +kernel))
theorem block_0596 : accepted blocks[596]! = true :=
  (congrArg accepted (show blocks[596]! = ⟨3188, 3, 3770, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3188, 3, 3770, .unchanged⟩).trans (by decide +kernel))
theorem block_0597 : accepted blocks[597]! = true :=
  (congrArg accepted (show blocks[597]! = ⟨3191, 2, 3773, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3191, 2, 3773, .unchanged⟩).trans (by decide +kernel))
theorem block_0598 : accepted blocks[598]! = true :=
  (congrArg accepted (show blocks[598]! = ⟨3193, 2, 3775, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3193, 2, 3775, .deleteJump⟩).trans (by decide +kernel))
theorem block_0599 : accepted blocks[599]! = true :=
  (congrArg accepted (show blocks[599]! = ⟨3195, 3, 3776, .deleteJump⟩ from rfl)).trans
    ((searched_eq ⟨3195, 3, 3776, .deleteJump⟩).trans (by decide +kernel))
theorem block_0600 : accepted blocks[600]! = true :=
  (congrArg accepted (show blocks[600]! = ⟨3198, 2, 3778, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3198, 2, 3778, .unchanged⟩).trans (by decide +kernel))
theorem block_0601 : accepted blocks[601]! = true :=
  (congrArg accepted (show blocks[601]! = ⟨3200, 4, 1103, .insertJump⟩ from rfl)).trans
    ((searched_eq ⟨3200, 4, 1103, .insertJump⟩).trans (by decide +kernel))
theorem block_0602 : accepted blocks[602]! = true :=
  (congrArg accepted (show blocks[602]! = ⟨3204, 3, 179, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3204, 3, 179, .unchanged⟩).trans (by decide +kernel))
theorem block_0603 : accepted blocks[603]! = true :=
  (congrArg accepted (show blocks[603]! = ⟨3207, 5, 182, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3207, 5, 182, .unchanged⟩).trans (by decide +kernel))
theorem block_0604 : accepted blocks[604]! = true :=
  (congrArg accepted (show blocks[604]! = ⟨3212, 1, 187, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3212, 1, 187, .unchanged⟩).trans (by decide +kernel))
theorem block_0605 : accepted blocks[605]! = true :=
  (congrArg accepted (show blocks[605]! = ⟨3213, 1, 188, .complement⟩ from rfl)).trans
    ((searched_eq ⟨3213, 1, 188, .complement⟩).trans (by decide +kernel))
theorem block_0606 : accepted blocks[606]! = true :=
  (congrArg accepted (show blocks[606]! = ⟨3214, 3, 908, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3214, 3, 908, .unchanged⟩).trans (by decide +kernel))
theorem block_0607 : accepted blocks[607]! = true :=
  (congrArg accepted (show blocks[607]! = ⟨3217, 1, 3780, .unchanged⟩ from rfl)).trans
    ((searched_eq ⟨3217, 1, 3780, .unchanged⟩).trans (by decide +kernel))

theorem group_18 : checkedRange 576 32 :=
  (range_cons (start := 576) (count := 31) block_0576 (range_cons (start := 577) (count := 30) block_0577 (range_cons (start := 578) (count := 29) block_0578 (range_cons (start := 579) (count := 28) block_0579 (range_cons (start := 580) (count := 27) block_0580 (range_cons (start := 581) (count := 26) block_0581 (range_cons (start := 582) (count := 25) block_0582 (range_cons (start := 583) (count := 24) block_0583 (range_cons (start := 584) (count := 23) block_0584 (range_cons (start := 585) (count := 22) block_0585 (range_cons (start := 586) (count := 21) block_0586 (range_cons (start := 587) (count := 20) block_0587 (range_cons (start := 588) (count := 19) block_0588 (range_cons (start := 589) (count := 18) block_0589 (range_cons (start := 590) (count := 17) block_0590 (range_cons (start := 591) (count := 16) block_0591 (range_cons (start := 592) (count := 15) block_0592 (range_cons (start := 593) (count := 14) block_0593 (range_cons (start := 594) (count := 13) block_0594 (range_cons (start := 595) (count := 12) block_0595 (range_cons (start := 596) (count := 11) block_0596 (range_cons (start := 597) (count := 10) block_0597 (range_cons (start := 598) (count := 9) block_0598 (range_cons (start := 599) (count := 8) block_0599 (range_cons (start := 600) (count := 7) block_0600 (range_cons (start := 601) (count := 6) block_0601 (range_cons (start := 602) (count := 5) block_0602 (range_cons (start := 603) (count := 4) block_0603 (range_cons (start := 604) (count := 3) block_0604 (range_cons (start := 605) (count := 2) block_0605 (range_cons (start := 606) (count := 1) block_0606 (range_cons (start := 607) (count := 0) block_0607 (range_nil 608)))))))))))))))))))))))))))))))))

end Layout.Dscan.SliceG
