import SDscan.Split.HelperIdent.AlphaPlans

/-! [inferred] Actual scalar path with abstract intermediate machine states.
-- @ref LLP 0002.003#34-producers — kernel check each proposed path.
-/
namespace SDscan.Split.HelperIdent.Alpha
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
open SShape.Split.Values SShape.Split.Values.Asm SShape.Split.Values.ProjectionAsm SShape.Split.Values.MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [local irreducible] Arm64.exec

theorem case_G8_aux (state : Arm64.State)
    (state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 state13 state14 state15 state16 : Arm64.State) (base : Addr)
    (e0 : Arm64.exec code_2178 state = state1)
    (e1 : Arm64.exec code_2179 state1 = state2)
    (e2 : Arm64.exec code_2180 state2 = state3)
    (e3 : Arm64.exec code_2181 state3 = state4)
    (e4 : Arm64.exec code_2182 state4 = state5)
    (e5 : Arm64.exec code_2183 state5 = state6)
    (e6 : Arm64.exec code_2184 state6 = state7)
    (e7 : Arm64.exec code_2186 state7 = state8)
    (e8 : Arm64.exec code_2187 state8 = state9)
    (e9 : Arm64.exec code_2188 state9 = state10)
    (e10 : Arm64.exec code_2189 state10 = state11)
    (e11 : Arm64.exec code_2190 state11 = state12)
    (e12 : Arm64.exec code_2191 state12 = state13)
    (e13 : Arm64.exec code_2192 state13 = state14)
    (e14 : Arm64.exec code_2193 state14 = state15)
    (e15 : Arm64.exec code_2194 state15 = state16)
    (pc : state.pc = base+8712) (guard : Guard (state.x 3) 8) :
    PCs base 2195 pG8 state ∧
      (Lower.execList (instructions pG8) state).x 4 = 1 := by
  have bounds := guard
  change 123 ≤ (state.x (⟨3,by decide⟩ : Fin 31)).toNat ∧
    (state.x (⟨3,by decide⟩ : Fin 31)).toNat < 18446744073709551616 at bounds
  have h65lt : decide ((state.x (⟨3,by decide⟩ : Fin 31)).toNat < 65) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h65le : decide ((state.x (⟨3,by decide⟩ : Fin 31)).toNat ≤ 65) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h65ge : decide (65 ≤ (state.x (⟨3,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h65gt : decide (65 < (state.x (⟨3,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h90lt : decide ((state.x (⟨3,by decide⟩ : Fin 31)).toNat < 90) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h90le : decide ((state.x (⟨3,by decide⟩ : Fin 31)).toNat ≤ 90) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h90ge : decide (90 ≤ (state.x (⟨3,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h90gt : decide (90 < (state.x (⟨3,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h97lt : decide ((state.x (⟨3,by decide⟩ : Fin 31)).toNat < 97) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h97le : decide ((state.x (⟨3,by decide⟩ : Fin 31)).toNat ≤ 97) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h97ge : decide (97 ≤ (state.x (⟨3,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h97gt : decide (97 < (state.x (⟨3,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h122lt : decide ((state.x (⟨3,by decide⟩ : Fin 31)).toNat < 122) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h122le : decide ((state.x (⟨3,by decide⟩ : Fin 31)).toNat ≤ 122) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h122ge : decide (122 ≤ (state.x (⟨3,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h122gt : decide (122 < (state.x (⟨3,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (PCs base 2195 [(2179,code_2179),(2180,code_2180),(2181,code_2181),(2182,code_2182),(2183,code_2183),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2178 state))) ∧ (Lower.execList [code_2179,code_2180,code_2181,code_2182,code_2183,code_2184,code_2186,code_2187,code_2188,code_2189,code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2178 state)).x 4 = 1
  rw [e0]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (PCs base 2195 [(2180,code_2180),(2181,code_2181),(2182,code_2182),(2183,code_2183),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2179 state1)))) ∧ (Lower.execList [code_2180,code_2181,code_2182,code_2183,code_2184,code_2186,code_2187,code_2188,code_2189,code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2179 state1)).x 4 = 1
  rw [e1]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (PCs base 2195 [(2181,code_2181),(2182,code_2182),(2183,code_2183),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2180 state2))))) ∧ (Lower.execList [code_2181,code_2182,code_2183,code_2184,code_2186,code_2187,code_2188,code_2189,code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2180 state2)).x 4 = 1
  rw [e2]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (PCs base 2195 [(2182,code_2182),(2183,code_2183),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2181 state3)))))) ∧ (Lower.execList [code_2182,code_2183,code_2184,code_2186,code_2187,code_2188,code_2189,code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2181 state3)).x 4 = 1
  rw [e3]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (PCs base 2195 [(2183,code_2183),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2182 state4))))))) ∧ (Lower.execList [code_2183,code_2184,code_2186,code_2187,code_2188,code_2189,code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2182 state4)).x 4 = 1
  rw [e4]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (PCs base 2195 [(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2183 state5)))))))) ∧ (Lower.execList [code_2184,code_2186,code_2187,code_2188,code_2189,code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2183 state5)).x 4 = 1
  rw [e5]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (PCs base 2195 [(2186,code_2186),(2187,code_2187),(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2184 state6))))))))) ∧ (Lower.execList [code_2186,code_2187,code_2188,code_2189,code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2184 state6)).x 4 = 1
  rw [e6]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (state7.pc = base+BitVec.ofNat 64 (4*2186) ∧ (PCs base 2195 [(2187,code_2187),(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2186 state7)))))))))) ∧ (Lower.execList [code_2187,code_2188,code_2189,code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2186 state7)).x 4 = 1
  rw [e7]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (state7.pc = base+BitVec.ofNat 64 (4*2186) ∧ (state8.pc = base+BitVec.ofNat 64 (4*2187) ∧ (PCs base 2195 [(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2187 state8))))))))))) ∧ (Lower.execList [code_2188,code_2189,code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2187 state8)).x 4 = 1
  rw [e8]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (state7.pc = base+BitVec.ofNat 64 (4*2186) ∧ (state8.pc = base+BitVec.ofNat 64 (4*2187) ∧ (state9.pc = base+BitVec.ofNat 64 (4*2188) ∧ (PCs base 2195 [(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2188 state9)))))))))))) ∧ (Lower.execList [code_2189,code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2188 state9)).x 4 = 1
  rw [e9]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (state7.pc = base+BitVec.ofNat 64 (4*2186) ∧ (state8.pc = base+BitVec.ofNat 64 (4*2187) ∧ (state9.pc = base+BitVec.ofNat 64 (4*2188) ∧ (state10.pc = base+BitVec.ofNat 64 (4*2189) ∧ (PCs base 2195 [(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2189 state10))))))))))))) ∧ (Lower.execList [code_2190,code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2189 state10)).x 4 = 1
  rw [e10]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (state7.pc = base+BitVec.ofNat 64 (4*2186) ∧ (state8.pc = base+BitVec.ofNat 64 (4*2187) ∧ (state9.pc = base+BitVec.ofNat 64 (4*2188) ∧ (state10.pc = base+BitVec.ofNat 64 (4*2189) ∧ (state11.pc = base+BitVec.ofNat 64 (4*2190) ∧ (PCs base 2195 [(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2190 state11)))))))))))))) ∧ (Lower.execList [code_2191,code_2192,code_2193,code_2194] (Arm64.exec code_2190 state11)).x 4 = 1
  rw [e11]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (state7.pc = base+BitVec.ofNat 64 (4*2186) ∧ (state8.pc = base+BitVec.ofNat 64 (4*2187) ∧ (state9.pc = base+BitVec.ofNat 64 (4*2188) ∧ (state10.pc = base+BitVec.ofNat 64 (4*2189) ∧ (state11.pc = base+BitVec.ofNat 64 (4*2190) ∧ (state12.pc = base+BitVec.ofNat 64 (4*2191) ∧ (PCs base 2195 [(2192,code_2192),(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2191 state12))))))))))))))) ∧ (Lower.execList [code_2192,code_2193,code_2194] (Arm64.exec code_2191 state12)).x 4 = 1
  rw [e12]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (state7.pc = base+BitVec.ofNat 64 (4*2186) ∧ (state8.pc = base+BitVec.ofNat 64 (4*2187) ∧ (state9.pc = base+BitVec.ofNat 64 (4*2188) ∧ (state10.pc = base+BitVec.ofNat 64 (4*2189) ∧ (state11.pc = base+BitVec.ofNat 64 (4*2190) ∧ (state12.pc = base+BitVec.ofNat 64 (4*2191) ∧ (state13.pc = base+BitVec.ofNat 64 (4*2192) ∧ (PCs base 2195 [(2193,code_2193),(2194,code_2194)] (Arm64.exec code_2192 state13)))))))))))))))) ∧ (Lower.execList [code_2193,code_2194] (Arm64.exec code_2192 state13)).x 4 = 1
  rw [e13]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (state7.pc = base+BitVec.ofNat 64 (4*2186) ∧ (state8.pc = base+BitVec.ofNat 64 (4*2187) ∧ (state9.pc = base+BitVec.ofNat 64 (4*2188) ∧ (state10.pc = base+BitVec.ofNat 64 (4*2189) ∧ (state11.pc = base+BitVec.ofNat 64 (4*2190) ∧ (state12.pc = base+BitVec.ofNat 64 (4*2191) ∧ (state13.pc = base+BitVec.ofNat 64 (4*2192) ∧ (state14.pc = base+BitVec.ofNat 64 (4*2193) ∧ (PCs base 2195 [(2194,code_2194)] (Arm64.exec code_2193 state14))))))))))))))))) ∧ (Lower.execList [code_2194] (Arm64.exec code_2193 state14)).x 4 = 1
  rw [e14]
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (state7.pc = base+BitVec.ofNat 64 (4*2186) ∧ (state8.pc = base+BitVec.ofNat 64 (4*2187) ∧ (state9.pc = base+BitVec.ofNat 64 (4*2188) ∧ (state10.pc = base+BitVec.ofNat 64 (4*2189) ∧ (state11.pc = base+BitVec.ofNat 64 (4*2190) ∧ (state12.pc = base+BitVec.ofNat 64 (4*2191) ∧ (state13.pc = base+BitVec.ofNat 64 (4*2192) ∧ (state14.pc = base+BitVec.ofNat 64 (4*2193) ∧ (state15.pc = base+BitVec.ofNat 64 (4*2194) ∧ (PCs base 2195 [] (Arm64.exec code_2194 state15)))))))))))))))))) ∧ (Lower.execList [] (Arm64.exec code_2194 state15)).x 4 = 1
  rw [e15]
  have xp0 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e0).symm
  have fp0 := (congrArg Arm64.State.flags e0).symm
  have pp0 := (congrArg Arm64.State.pc e0).symm
  simp only [code_2178,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp0 fp0 pp0
  have xp1 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e1).symm
  have fp1 := (congrArg Arm64.State.flags e1).symm
  have pp1 := (congrArg Arm64.State.pc e1).symm
  simp only [code_2179,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp1 fp1 pp1
  have xp2 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e2).symm
  have fp2 := (congrArg Arm64.State.flags e2).symm
  have pp2 := (congrArg Arm64.State.pc e2).symm
  simp only [code_2180,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp2 fp2 pp2
  have xp3 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e3).symm
  have fp3 := (congrArg Arm64.State.flags e3).symm
  have pp3 := (congrArg Arm64.State.pc e3).symm
  simp only [code_2181,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp3 fp3 pp3
  have xp4 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e4).symm
  have fp4 := (congrArg Arm64.State.flags e4).symm
  have pp4 := (congrArg Arm64.State.pc e4).symm
  simp only [code_2182,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp4 fp4 pp4
  have xp5 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e5).symm
  have fp5 := (congrArg Arm64.State.flags e5).symm
  have pp5 := (congrArg Arm64.State.pc e5).symm
  simp only [code_2183,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp5 fp5 pp5
  have xp6 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e6).symm
  have fp6 := (congrArg Arm64.State.flags e6).symm
  have pp6 := (congrArg Arm64.State.pc e6).symm
  simp only [code_2184,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp6 fp6 pp6
  have xp7 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e7).symm
  have fp7 := (congrArg Arm64.State.flags e7).symm
  have pp7 := (congrArg Arm64.State.pc e7).symm
  simp only [code_2186,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp7 fp7 pp7
  have xp8 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e8).symm
  have fp8 := (congrArg Arm64.State.flags e8).symm
  have pp8 := (congrArg Arm64.State.pc e8).symm
  simp only [code_2187,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp8 fp8 pp8
  have xp9 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e9).symm
  have fp9 := (congrArg Arm64.State.flags e9).symm
  have pp9 := (congrArg Arm64.State.pc e9).symm
  simp only [code_2188,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp9 fp9 pp9
  have xp10 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e10).symm
  have fp10 := (congrArg Arm64.State.flags e10).symm
  have pp10 := (congrArg Arm64.State.pc e10).symm
  simp only [code_2189,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp10 fp10 pp10
  have xp11 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e11).symm
  have fp11 := (congrArg Arm64.State.flags e11).symm
  have pp11 := (congrArg Arm64.State.pc e11).symm
  simp only [code_2190,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp11 fp11 pp11
  have xp12 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e12).symm
  have fp12 := (congrArg Arm64.State.flags e12).symm
  have pp12 := (congrArg Arm64.State.pc e12).symm
  simp only [code_2191,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp12 fp12 pp12
  have xp13 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e13).symm
  have fp13 := (congrArg Arm64.State.flags e13).symm
  have pp13 := (congrArg Arm64.State.pc e13).symm
  simp only [code_2192,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp13 fp13 pp13
  have xp14 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e14).symm
  have fp14 := (congrArg Arm64.State.flags e14).symm
  have pp14 := (congrArg Arm64.State.pc e14).symm
  simp only [code_2193,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp14 fp14 pp14
  have xp15 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e15).symm
  have fp15 := (congrArg Arm64.State.flags e15).symm
  have pp15 := (congrArg Arm64.State.pc e15).symm
  simp only [code_2194,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp15 fp15 pp15
  change (state.pc = base+BitVec.ofNat 64 (4*2178) ∧ (state1.pc = base+BitVec.ofNat 64 (4*2179) ∧ (state2.pc = base+BitVec.ofNat 64 (4*2180) ∧ (state3.pc = base+BitVec.ofNat 64 (4*2181) ∧ (state4.pc = base+BitVec.ofNat 64 (4*2182) ∧ (state5.pc = base+BitVec.ofNat 64 (4*2183) ∧ (state6.pc = base+BitVec.ofNat 64 (4*2184) ∧ (state7.pc = base+BitVec.ofNat 64 (4*2186) ∧ (state8.pc = base+BitVec.ofNat 64 (4*2187) ∧ (state9.pc = base+BitVec.ofNat 64 (4*2188) ∧ (state10.pc = base+BitVec.ofNat 64 (4*2189) ∧ (state11.pc = base+BitVec.ofNat 64 (4*2190) ∧ (state12.pc = base+BitVec.ofNat 64 (4*2191) ∧ (state13.pc = base+BitVec.ofNat 64 (4*2192) ∧ (state14.pc = base+BitVec.ofNat 64 (4*2193) ∧ (state15.pc = base+BitVec.ofNat 64 (4*2194) ∧ (state16.pc = base+BitVec.ofNat 64 (4*2195)))))))))))))))))) ∧ state16.x 4 = 1
  simp only [xp15,fp15,pp15,xp14,fp14,pp14,xp13,fp13,pp13,xp12,fp12,pp12,xp11,fp11,pp11,xp10,fp10,pp10,xp9,fp9,pp9,xp8,fp8,pp8,xp7,fp7,pp7,xp6,fp6,pp6,xp5,fp5,pp5,xp4,fp4,pp4,xp3,fp3,pp3,xp2,fp2,pp2,xp1,fp1,pp1,xp0,fp0,pp0,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,cond0_bits,cond1_bits,cond2_bits,cond3_bits,cond8_bits,cond9_bits,Asm.beq_nat,bne,h65lt,h65le,h65ge,h65gt,h90lt,h90le,h90ge,h90gt,h97lt,h97le,h97ge,h97gt,h122lt,h122le,h122ge,h122gt]
  simp only [Bool.false_eq_true,Bool.true_eq_false,↓reduceIte,pc,BitVec.add_assoc]
  repeat' constructor
  all_goals rfl

theorem case_G8 (state : Arm64.State) (base : Addr)
    (pc : state.pc = base+8712) (guard : Guard (state.x 3) 8) :
    PCs base 2195 pG8 state ∧ (Lower.execList (instructions pG8) state).x 4 = 1 := by
  let state1 := Arm64.exec code_2178 state
  let state2 := Arm64.exec code_2179 state1
  let state3 := Arm64.exec code_2180 state2
  let state4 := Arm64.exec code_2181 state3
  let state5 := Arm64.exec code_2182 state4
  let state6 := Arm64.exec code_2183 state5
  let state7 := Arm64.exec code_2184 state6
  let state8 := Arm64.exec code_2186 state7
  let state9 := Arm64.exec code_2187 state8
  let state10 := Arm64.exec code_2188 state9
  let state11 := Arm64.exec code_2189 state10
  let state12 := Arm64.exec code_2190 state11
  let state13 := Arm64.exec code_2191 state12
  let state14 := Arm64.exec code_2192 state13
  let state15 := Arm64.exec code_2193 state14
  let state16 := Arm64.exec code_2194 state15
  exact case_G8_aux state state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 state13 state14 state15 state16 base rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl pc guard
#print axioms case_G8
end SDscan.Split.HelperIdent.Alpha
