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

theorem source_38_aux (state : Arm64.State)
    (state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 state13 state14 state15 state16 state17 state18 state19 state20 state21 state22 state23 state24 state25 state26 state27 state28 state29 state30 : Arm64.State) (base : Addr)
    (e0 : Arm64.exec code_3934 state = state1)
    (e1 : Arm64.exec code_3935 state1 = state2)
    (e2 : Arm64.exec code_3936 state2 = state3)
    (e3 : Arm64.exec code_3937 state3 = state4)
    (e4 : Arm64.exec code_3938 state4 = state5)
    (e5 : Arm64.exec code_3939 state5 = state6)
    (e6 : Arm64.exec code_3940 state6 = state7)
    (e7 : Arm64.exec code_3941 state7 = state8)
    (e8 : Arm64.exec code_3942 state8 = state9)
    (e9 : Arm64.exec code_3944 state9 = state10)
    (e10 : Arm64.exec code_3945 state10 = state11)
    (e11 : Arm64.exec code_3946 state11 = state12)
    (e12 : Arm64.exec code_3947 state12 = state13)
    (e13 : Arm64.exec code_3948 state13 = state14)
    (e14 : Arm64.exec code_3949 state14 = state15)
    (e15 : Arm64.exec code_3950 state15 = state16)
    (e16 : Arm64.exec code_3951 state16 = state17)
    (e17 : Arm64.exec code_3952 state17 = state18)
    (e18 : Arm64.exec code_3953 state18 = state19)
    (e19 : Arm64.exec code_3955 state19 = state20)
    (e20 : Arm64.exec code_3956 state20 = state21)
    (e21 : Arm64.exec code_3957 state21 = state22)
    (e22 : Arm64.exec code_3958 state22 = state23)
    (e23 : Arm64.exec code_3959 state23 = state24)
    (e24 : Arm64.exec code_3960 state24 = state25)
    (e25 : Arm64.exec code_3961 state25 = state26)
    (e26 : Arm64.exec code_3962 state26 = state27)
    (e27 : Arm64.exec code_3963 state27 = state28)
    (e28 : Arm64.exec code_3965 state28 = state29)
    (e29 : Arm64.exec code_3966 state29 = state30)
    (pc : state.pc = base+15736) (guard : Guard (state.x 4) 8) :
    PCs base 3967 p38 state ∧
      (Lower.execList (instructions p38) state).x 7 = 0 := by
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
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (PCs base 3967 [(3935,code_3935),(3936,code_3936),(3937,code_3937),(3938,code_3938),(3939,code_3939),(3940,code_3940),(3941,code_3941),(3942,code_3942),(3944,code_3944),(3945,code_3945),(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3934 state))) ∧ (Lower.execList [code_3935,code_3936,code_3937,code_3938,code_3939,code_3940,code_3941,code_3942,code_3944,code_3945,code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3934 state)).x 7 = 0
  rw [e0]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (PCs base 3967 [(3936,code_3936),(3937,code_3937),(3938,code_3938),(3939,code_3939),(3940,code_3940),(3941,code_3941),(3942,code_3942),(3944,code_3944),(3945,code_3945),(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3935 state1)))) ∧ (Lower.execList [code_3936,code_3937,code_3938,code_3939,code_3940,code_3941,code_3942,code_3944,code_3945,code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3935 state1)).x 7 = 0
  rw [e1]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (PCs base 3967 [(3937,code_3937),(3938,code_3938),(3939,code_3939),(3940,code_3940),(3941,code_3941),(3942,code_3942),(3944,code_3944),(3945,code_3945),(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3936 state2))))) ∧ (Lower.execList [code_3937,code_3938,code_3939,code_3940,code_3941,code_3942,code_3944,code_3945,code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3936 state2)).x 7 = 0
  rw [e2]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (PCs base 3967 [(3938,code_3938),(3939,code_3939),(3940,code_3940),(3941,code_3941),(3942,code_3942),(3944,code_3944),(3945,code_3945),(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3937 state3)))))) ∧ (Lower.execList [code_3938,code_3939,code_3940,code_3941,code_3942,code_3944,code_3945,code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3937 state3)).x 7 = 0
  rw [e3]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (PCs base 3967 [(3939,code_3939),(3940,code_3940),(3941,code_3941),(3942,code_3942),(3944,code_3944),(3945,code_3945),(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3938 state4))))))) ∧ (Lower.execList [code_3939,code_3940,code_3941,code_3942,code_3944,code_3945,code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3938 state4)).x 7 = 0
  rw [e4]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (PCs base 3967 [(3940,code_3940),(3941,code_3941),(3942,code_3942),(3944,code_3944),(3945,code_3945),(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3939 state5)))))))) ∧ (Lower.execList [code_3940,code_3941,code_3942,code_3944,code_3945,code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3939 state5)).x 7 = 0
  rw [e5]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (PCs base 3967 [(3941,code_3941),(3942,code_3942),(3944,code_3944),(3945,code_3945),(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3940 state6))))))))) ∧ (Lower.execList [code_3941,code_3942,code_3944,code_3945,code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3940 state6)).x 7 = 0
  rw [e6]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (PCs base 3967 [(3942,code_3942),(3944,code_3944),(3945,code_3945),(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3941 state7)))))))))) ∧ (Lower.execList [code_3942,code_3944,code_3945,code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3941 state7)).x 7 = 0
  rw [e7]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (PCs base 3967 [(3944,code_3944),(3945,code_3945),(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3942 state8))))))))))) ∧ (Lower.execList [code_3944,code_3945,code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3942 state8)).x 7 = 0
  rw [e8]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (PCs base 3967 [(3945,code_3945),(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3944 state9)))))))))))) ∧ (Lower.execList [code_3945,code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3944 state9)).x 7 = 0
  rw [e9]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (PCs base 3967 [(3946,code_3946),(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3945 state10))))))))))))) ∧ (Lower.execList [code_3946,code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3945 state10)).x 7 = 0
  rw [e10]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (PCs base 3967 [(3947,code_3947),(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3946 state11)))))))))))))) ∧ (Lower.execList [code_3947,code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3946 state11)).x 7 = 0
  rw [e11]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (PCs base 3967 [(3948,code_3948),(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3947 state12))))))))))))))) ∧ (Lower.execList [code_3948,code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3947 state12)).x 7 = 0
  rw [e12]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (PCs base 3967 [(3949,code_3949),(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3948 state13)))))))))))))))) ∧ (Lower.execList [code_3949,code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3948 state13)).x 7 = 0
  rw [e13]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (PCs base 3967 [(3950,code_3950),(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3949 state14))))))))))))))))) ∧ (Lower.execList [code_3950,code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3949 state14)).x 7 = 0
  rw [e14]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (PCs base 3967 [(3951,code_3951),(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3950 state15)))))))))))))))))) ∧ (Lower.execList [code_3951,code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3950 state15)).x 7 = 0
  rw [e15]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (PCs base 3967 [(3952,code_3952),(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3951 state16))))))))))))))))))) ∧ (Lower.execList [code_3952,code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3951 state16)).x 7 = 0
  rw [e16]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (PCs base 3967 [(3953,code_3953),(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3952 state17)))))))))))))))))))) ∧ (Lower.execList [code_3953,code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3952 state17)).x 7 = 0
  rw [e17]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (PCs base 3967 [(3955,code_3955),(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3953 state18))))))))))))))))))))) ∧ (Lower.execList [code_3955,code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3953 state18)).x 7 = 0
  rw [e18]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (PCs base 3967 [(3956,code_3956),(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3955 state19)))))))))))))))))))))) ∧ (Lower.execList [code_3956,code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3955 state19)).x 7 = 0
  rw [e19]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (PCs base 3967 [(3957,code_3957),(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3956 state20))))))))))))))))))))))) ∧ (Lower.execList [code_3957,code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3956 state20)).x 7 = 0
  rw [e20]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3957) ∧ (PCs base 3967 [(3958,code_3958),(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3957 state21)))))))))))))))))))))))) ∧ (Lower.execList [code_3958,code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3957 state21)).x 7 = 0
  rw [e21]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3957) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3958) ∧ (PCs base 3967 [(3959,code_3959),(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3958 state22))))))))))))))))))))))))) ∧ (Lower.execList [code_3959,code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3958 state22)).x 7 = 0
  rw [e22]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3957) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3958) ∧ (state23.pc = base+BitVec.ofNat 64 (4*3959) ∧ (PCs base 3967 [(3960,code_3960),(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3959 state23)))))))))))))))))))))))))) ∧ (Lower.execList [code_3960,code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3959 state23)).x 7 = 0
  rw [e23]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3957) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3958) ∧ (state23.pc = base+BitVec.ofNat 64 (4*3959) ∧ (state24.pc = base+BitVec.ofNat 64 (4*3960) ∧ (PCs base 3967 [(3961,code_3961),(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3960 state24))))))))))))))))))))))))))) ∧ (Lower.execList [code_3961,code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3960 state24)).x 7 = 0
  rw [e24]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3957) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3958) ∧ (state23.pc = base+BitVec.ofNat 64 (4*3959) ∧ (state24.pc = base+BitVec.ofNat 64 (4*3960) ∧ (state25.pc = base+BitVec.ofNat 64 (4*3961) ∧ (PCs base 3967 [(3962,code_3962),(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3961 state25)))))))))))))))))))))))))))) ∧ (Lower.execList [code_3962,code_3963,code_3965,code_3966] (Arm64.exec code_3961 state25)).x 7 = 0
  rw [e25]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3957) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3958) ∧ (state23.pc = base+BitVec.ofNat 64 (4*3959) ∧ (state24.pc = base+BitVec.ofNat 64 (4*3960) ∧ (state25.pc = base+BitVec.ofNat 64 (4*3961) ∧ (state26.pc = base+BitVec.ofNat 64 (4*3962) ∧ (PCs base 3967 [(3963,code_3963),(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3962 state26))))))))))))))))))))))))))))) ∧ (Lower.execList [code_3963,code_3965,code_3966] (Arm64.exec code_3962 state26)).x 7 = 0
  rw [e26]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3957) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3958) ∧ (state23.pc = base+BitVec.ofNat 64 (4*3959) ∧ (state24.pc = base+BitVec.ofNat 64 (4*3960) ∧ (state25.pc = base+BitVec.ofNat 64 (4*3961) ∧ (state26.pc = base+BitVec.ofNat 64 (4*3962) ∧ (state27.pc = base+BitVec.ofNat 64 (4*3963) ∧ (PCs base 3967 [(3965,code_3965),(3966,code_3966)] (Arm64.exec code_3963 state27)))))))))))))))))))))))))))))) ∧ (Lower.execList [code_3965,code_3966] (Arm64.exec code_3963 state27)).x 7 = 0
  rw [e27]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3957) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3958) ∧ (state23.pc = base+BitVec.ofNat 64 (4*3959) ∧ (state24.pc = base+BitVec.ofNat 64 (4*3960) ∧ (state25.pc = base+BitVec.ofNat 64 (4*3961) ∧ (state26.pc = base+BitVec.ofNat 64 (4*3962) ∧ (state27.pc = base+BitVec.ofNat 64 (4*3963) ∧ (state28.pc = base+BitVec.ofNat 64 (4*3965) ∧ (PCs base 3967 [(3966,code_3966)] (Arm64.exec code_3965 state28))))))))))))))))))))))))))))))) ∧ (Lower.execList [code_3966] (Arm64.exec code_3965 state28)).x 7 = 0
  rw [e28]
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3957) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3958) ∧ (state23.pc = base+BitVec.ofNat 64 (4*3959) ∧ (state24.pc = base+BitVec.ofNat 64 (4*3960) ∧ (state25.pc = base+BitVec.ofNat 64 (4*3961) ∧ (state26.pc = base+BitVec.ofNat 64 (4*3962) ∧ (state27.pc = base+BitVec.ofNat 64 (4*3963) ∧ (state28.pc = base+BitVec.ofNat 64 (4*3965) ∧ (state29.pc = base+BitVec.ofNat 64 (4*3966) ∧ (PCs base 3967 [] (Arm64.exec code_3966 state29)))))))))))))))))))))))))))))))) ∧ (Lower.execList [] (Arm64.exec code_3966 state29)).x 7 = 0
  rw [e29]
  have xp0 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e0).symm
  have fp0 := (congrArg Arm64.State.flags e0).symm
  have pp0 := (congrArg Arm64.State.pc e0).symm
  simp only [code_3934,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3935,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3936,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3937,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3938,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3939,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3940,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3941,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3942,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3944,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3945,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3946,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3947,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3948,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3949,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3950,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3951,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3952,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3953,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3955,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3956,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3957,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3958,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  have xp23 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e23).symm
  have fp23 := (congrArg Arm64.State.flags e23).symm
  have pp23 := (congrArg Arm64.State.pc e23).symm
  simp only [code_3959,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp23 fp23 pp23
  have xp24 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e24).symm
  have fp24 := (congrArg Arm64.State.flags e24).symm
  have pp24 := (congrArg Arm64.State.pc e24).symm
  simp only [code_3960,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp24 fp24 pp24
  have xp25 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e25).symm
  have fp25 := (congrArg Arm64.State.flags e25).symm
  have pp25 := (congrArg Arm64.State.pc e25).symm
  simp only [code_3961,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp25 fp25 pp25
  have xp26 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e26).symm
  have fp26 := (congrArg Arm64.State.flags e26).symm
  have pp26 := (congrArg Arm64.State.pc e26).symm
  simp only [code_3962,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp26 fp26 pp26
  have xp27 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e27).symm
  have fp27 := (congrArg Arm64.State.flags e27).symm
  have pp27 := (congrArg Arm64.State.pc e27).symm
  simp only [code_3963,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp27 fp27 pp27
  have xp28 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e28).symm
  have fp28 := (congrArg Arm64.State.flags e28).symm
  have pp28 := (congrArg Arm64.State.pc e28).symm
  simp only [code_3965,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp28 fp28 pp28
  have xp29 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e29).symm
  have fp29 := (congrArg Arm64.State.flags e29).symm
  have pp29 := (congrArg Arm64.State.pc e29).symm
  simp only [code_3966,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp29 fp29 pp29
  change (state.pc = base+BitVec.ofNat 64 (4*3934) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3935) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3936) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3937) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3938) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3939) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3940) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3941) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3942) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3944) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3945) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3946) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3947) ∧ (state13.pc = base+BitVec.ofNat 64 (4*3948) ∧ (state14.pc = base+BitVec.ofNat 64 (4*3949) ∧ (state15.pc = base+BitVec.ofNat 64 (4*3950) ∧ (state16.pc = base+BitVec.ofNat 64 (4*3951) ∧ (state17.pc = base+BitVec.ofNat 64 (4*3952) ∧ (state18.pc = base+BitVec.ofNat 64 (4*3953) ∧ (state19.pc = base+BitVec.ofNat 64 (4*3955) ∧ (state20.pc = base+BitVec.ofNat 64 (4*3956) ∧ (state21.pc = base+BitVec.ofNat 64 (4*3957) ∧ (state22.pc = base+BitVec.ofNat 64 (4*3958) ∧ (state23.pc = base+BitVec.ofNat 64 (4*3959) ∧ (state24.pc = base+BitVec.ofNat 64 (4*3960) ∧ (state25.pc = base+BitVec.ofNat 64 (4*3961) ∧ (state26.pc = base+BitVec.ofNat 64 (4*3962) ∧ (state27.pc = base+BitVec.ofNat 64 (4*3963) ∧ (state28.pc = base+BitVec.ofNat 64 (4*3965) ∧ (state29.pc = base+BitVec.ofNat 64 (4*3966) ∧ (state30.pc = base+BitVec.ofNat 64 (4*3967)))))))))))))))))))))))))))))))) ∧ state30.x 7 = 0
  simp only [xp29,fp29,pp29,xp28,fp28,pp28,xp27,fp27,pp27,xp26,fp26,pp26,xp25,fp25,pp25,xp24,fp24,pp24,xp23,fp23,pp23,xp22,fp22,pp22,xp21,fp21,pp21,xp20,fp20,pp20,xp19,fp19,pp19,xp18,fp18,pp18,xp17,fp17,pp17,xp16,fp16,pp16,xp15,fp15,pp15,xp14,fp14,pp14,xp13,fp13,pp13,xp12,fp12,pp12,xp11,fp11,pp11,xp10,fp10,pp10,xp9,fp9,pp9,xp8,fp8,pp8,xp7,fp7,pp7,xp6,fp6,pp6,xp5,fp5,pp5,xp4,fp4,pp4,xp3,fp3,pp3,xp2,fp2,pp2,xp1,fp1,pp1,xp0,fp0,pp0,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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

theorem source_38 (state : Arm64.State) (base : Addr)
    (pc : state.pc = base+15736) (guard : Guard (state.x 4) 8) :
    PCs base 3967 p38 state ∧ (Lower.execList (instructions p38) state).x 7 = 0 := by
  let state1 := Arm64.exec code_3934 state
  let state2 := Arm64.exec code_3935 state1
  let state3 := Arm64.exec code_3936 state2
  let state4 := Arm64.exec code_3937 state3
  let state5 := Arm64.exec code_3938 state4
  let state6 := Arm64.exec code_3939 state5
  let state7 := Arm64.exec code_3940 state6
  let state8 := Arm64.exec code_3941 state7
  let state9 := Arm64.exec code_3942 state8
  let state10 := Arm64.exec code_3944 state9
  let state11 := Arm64.exec code_3945 state10
  let state12 := Arm64.exec code_3946 state11
  let state13 := Arm64.exec code_3947 state12
  let state14 := Arm64.exec code_3948 state13
  let state15 := Arm64.exec code_3949 state14
  let state16 := Arm64.exec code_3950 state15
  let state17 := Arm64.exec code_3951 state16
  let state18 := Arm64.exec code_3952 state17
  let state19 := Arm64.exec code_3953 state18
  let state20 := Arm64.exec code_3955 state19
  let state21 := Arm64.exec code_3956 state20
  let state22 := Arm64.exec code_3957 state21
  let state23 := Arm64.exec code_3958 state22
  let state24 := Arm64.exec code_3959 state23
  let state25 := Arm64.exec code_3960 state24
  let state26 := Arm64.exec code_3961 state25
  let state27 := Arm64.exec code_3962 state26
  let state28 := Arm64.exec code_3963 state27
  let state29 := Arm64.exec code_3965 state28
  let state30 := Arm64.exec code_3966 state29
  exact source_38_aux state state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 state13 state14 state15 state16 state17 state18 state19 state20 state21 state22 state23 state24 state25 state26 state27 state28 state29 state30 base rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl pc guard
#print axioms source_38
end SShape.Split.Values.MacroPaths
