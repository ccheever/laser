import SShape.Split.Values.SourcePlans
import SShape.Split.Values.SourceCode

-- @ref LLP 0002.003#34-producers — keep each intermediate machine abstract while checking the actual local path.
namespace SShape.Split.Values.MacroPaths
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Asm ProjectionAsm SourceCode
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [local irreducible] Arm64.exec

theorem source_18_aux (state : Arm64.State)
    (state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 state13 state14 state15 state16 state17 state18 state19 state20 state21 state22 state23 : Arm64.State) (base : Addr)
    (e0 : Arm64.exec code_3390 state = state1)
    (e1 : Arm64.exec code_3391 state1 = state2)
    (e2 : Arm64.exec code_3392 state2 = state3)
    (e3 : Arm64.exec code_3393 state3 = state4)
    (e4 : Arm64.exec code_3394 state4 = state5)
    (e5 : Arm64.exec code_3395 state5 = state6)
    (e6 : Arm64.exec code_3396 state6 = state7)
    (e7 : Arm64.exec code_3397 state7 = state8)
    (e8 : Arm64.exec code_3398 state8 = state9)
    (e9 : Arm64.exec code_3399 state9 = state10)
    (e10 : Arm64.exec code_3400 state10 = state11)
    (e11 : Arm64.exec code_3401 state11 = state12)
    (e12 : Arm64.exec code_3402 state12 = state13)
    (e13 : Arm64.exec code_3403 state13 = state14)
    (e14 : Arm64.exec code_3404 state14 = state15)
    (e15 : Arm64.exec code_3405 state15 = state16)
    (e16 : Arm64.exec code_3406 state16 = state17)
    (e17 : Arm64.exec code_3407 state17 = state18)
    (e18 : Arm64.exec code_3408 state18 = state19)
    (e19 : Arm64.exec code_3409 state19 = state20)
    (e20 : Arm64.exec code_3410 state20 = state21)
    (e21 : Arm64.exec code_3411 state21 = state22)
    (e22 : Arm64.exec code_3412 state22 = state23)
    (pc : state.pc = base+13560) (guard : Guard (state.x 4) 8) :
    PCs base 3413 p18 state ∧
      (Lower.execList (instructions p18) state).x 0 = 0 := by
  have bounds := guard
  change 123 ≤ (state.x (⟨4,by decide⟩ : Fin 31)).toNat ∧
    (state.x (⟨4,by decide⟩ : Fin 31)).toNat < 18446744073709551616 at bounds
  have h48l : decide ((state.x (⟨4,by decide⟩ : Fin 31)).toNat < 48) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h57h : decide ((state.x (⟨4,by decide⟩ : Fin 31)).toNat > 57) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h65l : decide ((state.x (⟨4,by decide⟩ : Fin 31)).toNat < 65) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h90h : decide ((state.x (⟨4,by decide⟩ : Fin 31)).toNat > 90) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h95e : decide ((state.x (⟨4,by decide⟩ : Fin 31)).toNat = 95) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h97l : decide ((state.x (⟨4,by decide⟩ : Fin 31)).toNat < 97) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h122h : decide ((state.x (⟨4,by decide⟩ : Fin 31)).toNat > 122) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h48g : decide (48 ≤ (state.x (⟨4,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h65g : decide (65 ≤ (state.x (⟨4,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h97g : decide (97 ≤ (state.x (⟨4,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h57b : decide ((state.x (⟨4,by decide⟩ : Fin 31)).toNat ≤ 57) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h90b : decide ((state.x (⟨4,by decide⟩ : Fin 31)).toNat ≤ 90) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h122b : decide ((state.x (⟨4,by decide⟩ : Fin 31)).toNat ≤ 122) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (PCs base 3413 [(3391,code_3391),(3392,code_3392),(3393,code_3393),(3394,code_3394),(3395,code_3395),(3396,code_3396),(3397,code_3397),(3398,code_3398),(3399,code_3399),(3400,code_3400),(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3390 state))) ∧ (Lower.execList [code_3391,code_3392,code_3393,code_3394,code_3395,code_3396,code_3397,code_3398,code_3399,code_3400,code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3390 state)).x 0 = 0
  rw [e0]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (PCs base 3413 [(3392,code_3392),(3393,code_3393),(3394,code_3394),(3395,code_3395),(3396,code_3396),(3397,code_3397),(3398,code_3398),(3399,code_3399),(3400,code_3400),(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3391 state1)))) ∧ (Lower.execList [code_3392,code_3393,code_3394,code_3395,code_3396,code_3397,code_3398,code_3399,code_3400,code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3391 state1)).x 0 = 0
  rw [e1]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (PCs base 3413 [(3393,code_3393),(3394,code_3394),(3395,code_3395),(3396,code_3396),(3397,code_3397),(3398,code_3398),(3399,code_3399),(3400,code_3400),(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3392 state2))))) ∧ (Lower.execList [code_3393,code_3394,code_3395,code_3396,code_3397,code_3398,code_3399,code_3400,code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3392 state2)).x 0 = 0
  rw [e2]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (PCs base 3413 [(3394,code_3394),(3395,code_3395),(3396,code_3396),(3397,code_3397),(3398,code_3398),(3399,code_3399),(3400,code_3400),(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3393 state3)))))) ∧ (Lower.execList [code_3394,code_3395,code_3396,code_3397,code_3398,code_3399,code_3400,code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3393 state3)).x 0 = 0
  rw [e3]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (PCs base 3413 [(3395,code_3395),(3396,code_3396),(3397,code_3397),(3398,code_3398),(3399,code_3399),(3400,code_3400),(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3394 state4))))))) ∧ (Lower.execList [code_3395,code_3396,code_3397,code_3398,code_3399,code_3400,code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3394 state4)).x 0 = 0
  rw [e4]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (PCs base 3413 [(3396,code_3396),(3397,code_3397),(3398,code_3398),(3399,code_3399),(3400,code_3400),(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3395 state5)))))))) ∧ (Lower.execList [code_3396,code_3397,code_3398,code_3399,code_3400,code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3395 state5)).x 0 = 0
  rw [e5]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (PCs base 3413 [(3397,code_3397),(3398,code_3398),(3399,code_3399),(3400,code_3400),(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3396 state6))))))))) ∧ (Lower.execList [code_3397,code_3398,code_3399,code_3400,code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3396 state6)).x 0 = 0
  rw [e6]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (PCs base 3413 [(3398,code_3398),(3399,code_3399),(3400,code_3400),(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3397 state7)))))))))) ∧ (Lower.execList [code_3398,code_3399,code_3400,code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3397 state7)).x 0 = 0
  rw [e7]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (PCs base 3413 [(3399,code_3399),(3400,code_3400),(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3398 state8))))))))))) ∧ (Lower.execList [code_3399,code_3400,code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3398 state8)).x 0 = 0
  rw [e8]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (PCs base 3413 [(3400,code_3400),(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3399 state9)))))))))))) ∧ (Lower.execList [code_3400,code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3399 state9)).x 0 = 0
  rw [e9]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (PCs base 3413 [(3401,code_3401),(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3400 state10))))))))))))) ∧ (Lower.execList [code_3401,code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3400 state10)).x 0 = 0
  rw [e10]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (PCs base 3413 [(3402,code_3402),(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3401 state11)))))))))))))) ∧ (Lower.execList [code_3402,code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3401 state11)).x 0 = 0
  rw [e11]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (PCs base 3413 [(3403,code_3403),(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3402 state12))))))))))))))) ∧ (Lower.execList [code_3403,code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3402 state12)).x 0 = 0
  rw [e12]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (PCs base 3413 [(3404,code_3404),(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3403 state13)))))))))))))))) ∧ (Lower.execList [code_3404,code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3403 state13)).x 0 = 0
  rw [e13]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3404) ∧ (PCs base 3413 [(3405,code_3405),(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3404 state14))))))))))))))))) ∧ (Lower.execList [code_3405,code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3404 state14)).x 0 = 0
  rw [e14]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3404) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3405) ∧ (PCs base 3413 [(3406,code_3406),(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3405 state15)))))))))))))))))) ∧ (Lower.execList [code_3406,code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3405 state15)).x 0 = 0
  rw [e15]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3404) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3405) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3406) ∧ (PCs base 3413 [(3407,code_3407),(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3406 state16))))))))))))))))))) ∧ (Lower.execList [code_3407,code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3406 state16)).x 0 = 0
  rw [e16]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3404) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3405) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3406) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3407) ∧ (PCs base 3413 [(3408,code_3408),(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3407 state17)))))))))))))))))))) ∧ (Lower.execList [code_3408,code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3407 state17)).x 0 = 0
  rw [e17]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3404) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3405) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3406) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3407) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3408) ∧ (PCs base 3413 [(3409,code_3409),(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3408 state18))))))))))))))))))))) ∧ (Lower.execList [code_3409,code_3410,code_3411,code_3412] (Arm64.exec code_3408 state18)).x 0 = 0
  rw [e18]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3404) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3405) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3406) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3407) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3408) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3409) ∧ (PCs base 3413 [(3410,code_3410),(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3409 state19)))))))))))))))))))))) ∧ (Lower.execList [code_3410,code_3411,code_3412] (Arm64.exec code_3409 state19)).x 0 = 0
  rw [e19]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3404) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3405) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3406) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3407) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3408) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3409) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3410) ∧ (PCs base 3413 [(3411,code_3411),(3412,code_3412)] (Arm64.exec code_3410 state20))))))))))))))))))))))) ∧ (Lower.execList [code_3411,code_3412] (Arm64.exec code_3410 state20)).x 0 = 0
  rw [e20]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3404) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3405) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3406) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3407) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3408) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3409) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3410) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3411) ∧ (PCs base 3413 [(3412,code_3412)] (Arm64.exec code_3411 state21)))))))))))))))))))))))) ∧ (Lower.execList [code_3412] (Arm64.exec code_3411 state21)).x 0 = 0
  rw [e21]
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3404) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3405) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3406) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3407) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3408) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3409) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3410) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3411) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3412) ∧ (PCs base 3413 [] (Arm64.exec code_3412 state22))))))))))))))))))))))))) ∧ (Lower.execList [] (Arm64.exec code_3412 state22)).x 0 = 0
  rw [e22]
  have xp0 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e0).symm
  have fp0 := (congrArg Arm64.State.flags e0).symm
  have pp0 := (congrArg Arm64.State.pc e0).symm
  simp only [code_3390,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp0 fp0 pp0
  have xp1 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e1).symm
  have fp1 := (congrArg Arm64.State.flags e1).symm
  have pp1 := (congrArg Arm64.State.pc e1).symm
  simp only [code_3391,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp1 fp1 pp1
  have xp2 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e2).symm
  have fp2 := (congrArg Arm64.State.flags e2).symm
  have pp2 := (congrArg Arm64.State.pc e2).symm
  simp only [code_3392,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp2 fp2 pp2
  have xp3 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e3).symm
  have fp3 := (congrArg Arm64.State.flags e3).symm
  have pp3 := (congrArg Arm64.State.pc e3).symm
  simp only [code_3393,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp3 fp3 pp3
  have xp4 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e4).symm
  have fp4 := (congrArg Arm64.State.flags e4).symm
  have pp4 := (congrArg Arm64.State.pc e4).symm
  simp only [code_3394,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp4 fp4 pp4
  have xp5 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e5).symm
  have fp5 := (congrArg Arm64.State.flags e5).symm
  have pp5 := (congrArg Arm64.State.pc e5).symm
  simp only [code_3395,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp5 fp5 pp5
  have xp6 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e6).symm
  have fp6 := (congrArg Arm64.State.flags e6).symm
  have pp6 := (congrArg Arm64.State.pc e6).symm
  simp only [code_3396,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp6 fp6 pp6
  have xp7 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e7).symm
  have fp7 := (congrArg Arm64.State.flags e7).symm
  have pp7 := (congrArg Arm64.State.pc e7).symm
  simp only [code_3397,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp7 fp7 pp7
  have xp8 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e8).symm
  have fp8 := (congrArg Arm64.State.flags e8).symm
  have pp8 := (congrArg Arm64.State.pc e8).symm
  simp only [code_3398,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp8 fp8 pp8
  have xp9 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e9).symm
  have fp9 := (congrArg Arm64.State.flags e9).symm
  have pp9 := (congrArg Arm64.State.pc e9).symm
  simp only [code_3399,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp9 fp9 pp9
  have xp10 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e10).symm
  have fp10 := (congrArg Arm64.State.flags e10).symm
  have pp10 := (congrArg Arm64.State.pc e10).symm
  simp only [code_3400,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp10 fp10 pp10
  have xp11 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e11).symm
  have fp11 := (congrArg Arm64.State.flags e11).symm
  have pp11 := (congrArg Arm64.State.pc e11).symm
  simp only [code_3401,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp11 fp11 pp11
  have xp12 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e12).symm
  have fp12 := (congrArg Arm64.State.flags e12).symm
  have pp12 := (congrArg Arm64.State.pc e12).symm
  simp only [code_3402,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp12 fp12 pp12
  have xp13 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e13).symm
  have fp13 := (congrArg Arm64.State.flags e13).symm
  have pp13 := (congrArg Arm64.State.pc e13).symm
  simp only [code_3403,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp13 fp13 pp13
  have xp14 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e14).symm
  have fp14 := (congrArg Arm64.State.flags e14).symm
  have pp14 := (congrArg Arm64.State.pc e14).symm
  simp only [code_3404,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp14 fp14 pp14
  have xp15 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e15).symm
  have fp15 := (congrArg Arm64.State.flags e15).symm
  have pp15 := (congrArg Arm64.State.pc e15).symm
  simp only [code_3405,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp15 fp15 pp15
  have xp16 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e16).symm
  have fp16 := (congrArg Arm64.State.flags e16).symm
  have pp16 := (congrArg Arm64.State.pc e16).symm
  simp only [code_3406,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp16 fp16 pp16
  have xp17 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e17).symm
  have fp17 := (congrArg Arm64.State.flags e17).symm
  have pp17 := (congrArg Arm64.State.pc e17).symm
  simp only [code_3407,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp17 fp17 pp17
  have xp18 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e18).symm
  have fp18 := (congrArg Arm64.State.flags e18).symm
  have pp18 := (congrArg Arm64.State.pc e18).symm
  simp only [code_3408,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp18 fp18 pp18
  have xp19 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e19).symm
  have fp19 := (congrArg Arm64.State.flags e19).symm
  have pp19 := (congrArg Arm64.State.pc e19).symm
  simp only [code_3409,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp19 fp19 pp19
  have xp20 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e20).symm
  have fp20 := (congrArg Arm64.State.flags e20).symm
  have pp20 := (congrArg Arm64.State.pc e20).symm
  simp only [code_3410,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp20 fp20 pp20
  have xp21 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e21).symm
  have fp21 := (congrArg Arm64.State.flags e21).symm
  have pp21 := (congrArg Arm64.State.pc e21).symm
  simp only [code_3411,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp21 fp21 pp21
  have xp22 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e22).symm
  have fp22 := (congrArg Arm64.State.flags e22).symm
  have pp22 := (congrArg Arm64.State.pc e22).symm
  simp only [code_3412,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp22 fp22 pp22
  change (state.pc = base+BitVec.ofNat 64 (4*3390) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3391) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3392) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3393) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3394) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3395) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3396) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3397) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3398) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3399) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3400) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3401) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3402) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3403) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3404) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3405) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3406) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3407) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3408) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3409) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3410) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3411) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3412) ∧ (state23.pc = base+BitVec.ofNat 64 (4*3413))))))))))))))))))))))))) ∧ state23.x 0 = 0
  simp only [xp22,fp22,pp22,xp21,fp21,pp21,xp20,fp20,pp20,xp19,fp19,pp19,xp18,fp18,pp18,xp17,fp17,pp17,xp16,fp16,pp16,xp15,fp15,pp15,xp14,fp14,pp14,xp13,fp13,pp13,xp12,fp12,pp12,xp11,fp11,pp11,xp10,fp10,pp10,xp9,fp9,pp9,xp8,fp8,pp8,xp7,fp7,pp7,xp6,fp6,pp6,xp5,fp5,pp5,xp4,fp4,pp4,xp3,fp3,pp3,xp2,fp2,pp2,xp1,fp1,pp1,xp0,fp0,pp0,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,cond0_bits,cond1_bits,cond2_bits,cond3_bits,cond8_bits,cond9_bits,Asm.beq_nat,bne,h48l,h57h,h65l,h90h,h95e,h97l,h122h,h48g,h65g,h97g,h57b,h90b,h122b]
  simp only [Bool.false_eq_true,Bool.true_eq_false,↓reduceIte,pc,BitVec.add_assoc]
  repeat' constructor
  all_goals rfl

theorem source_18 (state : Arm64.State) (base : Addr)
    (pc : state.pc = base+13560) (guard : Guard (state.x 4) 8) :
    PCs base 3413 p18 state ∧ (Lower.execList (instructions p18) state).x 0 = 0 := by
  let state1 := Arm64.exec code_3390 state
  let state2 := Arm64.exec code_3391 state1
  let state3 := Arm64.exec code_3392 state2
  let state4 := Arm64.exec code_3393 state3
  let state5 := Arm64.exec code_3394 state4
  let state6 := Arm64.exec code_3395 state5
  let state7 := Arm64.exec code_3396 state6
  let state8 := Arm64.exec code_3397 state7
  let state9 := Arm64.exec code_3398 state8
  let state10 := Arm64.exec code_3399 state9
  let state11 := Arm64.exec code_3400 state10
  let state12 := Arm64.exec code_3401 state11
  let state13 := Arm64.exec code_3402 state12
  let state14 := Arm64.exec code_3403 state13
  let state15 := Arm64.exec code_3404 state14
  let state16 := Arm64.exec code_3405 state15
  let state17 := Arm64.exec code_3406 state16
  let state18 := Arm64.exec code_3407 state17
  let state19 := Arm64.exec code_3408 state18
  let state20 := Arm64.exec code_3409 state19
  let state21 := Arm64.exec code_3410 state20
  let state22 := Arm64.exec code_3411 state21
  let state23 := Arm64.exec code_3412 state22
  exact source_18_aux state state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 state13 state14 state15 state16 state17 state18 state19 state20 state21 state22 state23 base rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl pc guard
#print axioms source_18
end SShape.Split.Values.MacroPaths
