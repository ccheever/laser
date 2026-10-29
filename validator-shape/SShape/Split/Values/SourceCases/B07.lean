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

theorem source_07_aux (state : Arm64.State)
    (state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 : Arm64.State) (base : Addr)
    (e0 : Arm64.exec code_3362 state = state1)
    (e1 : Arm64.exec code_3363 state1 = state2)
    (e2 : Arm64.exec code_3364 state2 = state3)
    (e3 : Arm64.exec code_3365 state3 = state4)
    (e4 : Arm64.exec code_3366 state4 = state5)
    (e5 : Arm64.exec code_3367 state5 = state6)
    (e6 : Arm64.exec code_3368 state6 = state7)
    (e7 : Arm64.exec code_3369 state7 = state8)
    (e8 : Arm64.exec code_3370 state8 = state9)
    (e9 : Arm64.exec code_3371 state9 = state10)
    (e10 : Arm64.exec code_3372 state10 = state11)
    (e11 : Arm64.exec code_3373 state11 = state12)
    (pc : state.pc = base+13448) (guard : Guard (state.x 12) 7) :
    PCs base 3376 p07 state ∧
      (Lower.execList (instructions p07) state).x 0 = 1 := by
  have bounds := guard
  change 97 ≤ (state.x (⟨12,by decide⟩ : Fin 31)).toNat ∧
    (state.x (⟨12,by decide⟩ : Fin 31)).toNat < 123 at bounds
  have h48l : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat < 48) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h57h : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat > 57) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h65l : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat < 65) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h90h : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat > 90) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h95e : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat = 95) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h97l : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat < 97) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h122h : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat > 122) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h48g : decide (48 ≤ (state.x (⟨12,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h65g : decide (65 ≤ (state.x (⟨12,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h97g : decide (97 ≤ (state.x (⟨12,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h57b : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat ≤ 57) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h90b : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat ≤ 90) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h122b : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat ≤ 122) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (PCs base 3376 [(3363,code_3363),(3364,code_3364),(3365,code_3365),(3366,code_3366),(3367,code_3367),(3368,code_3368),(3369,code_3369),(3370,code_3370),(3371,code_3371),(3372,code_3372),(3373,code_3373)] (Arm64.exec code_3362 state))) ∧ (Lower.execList [code_3363,code_3364,code_3365,code_3366,code_3367,code_3368,code_3369,code_3370,code_3371,code_3372,code_3373] (Arm64.exec code_3362 state)).x 0 = 1
  rw [e0]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (PCs base 3376 [(3364,code_3364),(3365,code_3365),(3366,code_3366),(3367,code_3367),(3368,code_3368),(3369,code_3369),(3370,code_3370),(3371,code_3371),(3372,code_3372),(3373,code_3373)] (Arm64.exec code_3363 state1)))) ∧ (Lower.execList [code_3364,code_3365,code_3366,code_3367,code_3368,code_3369,code_3370,code_3371,code_3372,code_3373] (Arm64.exec code_3363 state1)).x 0 = 1
  rw [e1]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (PCs base 3376 [(3365,code_3365),(3366,code_3366),(3367,code_3367),(3368,code_3368),(3369,code_3369),(3370,code_3370),(3371,code_3371),(3372,code_3372),(3373,code_3373)] (Arm64.exec code_3364 state2))))) ∧ (Lower.execList [code_3365,code_3366,code_3367,code_3368,code_3369,code_3370,code_3371,code_3372,code_3373] (Arm64.exec code_3364 state2)).x 0 = 1
  rw [e2]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3365) ∧ (PCs base 3376 [(3366,code_3366),(3367,code_3367),(3368,code_3368),(3369,code_3369),(3370,code_3370),(3371,code_3371),(3372,code_3372),(3373,code_3373)] (Arm64.exec code_3365 state3)))))) ∧ (Lower.execList [code_3366,code_3367,code_3368,code_3369,code_3370,code_3371,code_3372,code_3373] (Arm64.exec code_3365 state3)).x 0 = 1
  rw [e3]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3365) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3366) ∧ (PCs base 3376 [(3367,code_3367),(3368,code_3368),(3369,code_3369),(3370,code_3370),(3371,code_3371),(3372,code_3372),(3373,code_3373)] (Arm64.exec code_3366 state4))))))) ∧ (Lower.execList [code_3367,code_3368,code_3369,code_3370,code_3371,code_3372,code_3373] (Arm64.exec code_3366 state4)).x 0 = 1
  rw [e4]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3365) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3366) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3367) ∧ (PCs base 3376 [(3368,code_3368),(3369,code_3369),(3370,code_3370),(3371,code_3371),(3372,code_3372),(3373,code_3373)] (Arm64.exec code_3367 state5)))))))) ∧ (Lower.execList [code_3368,code_3369,code_3370,code_3371,code_3372,code_3373] (Arm64.exec code_3367 state5)).x 0 = 1
  rw [e5]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3365) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3366) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3367) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3368) ∧ (PCs base 3376 [(3369,code_3369),(3370,code_3370),(3371,code_3371),(3372,code_3372),(3373,code_3373)] (Arm64.exec code_3368 state6))))))))) ∧ (Lower.execList [code_3369,code_3370,code_3371,code_3372,code_3373] (Arm64.exec code_3368 state6)).x 0 = 1
  rw [e6]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3365) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3366) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3367) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3368) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3369) ∧ (PCs base 3376 [(3370,code_3370),(3371,code_3371),(3372,code_3372),(3373,code_3373)] (Arm64.exec code_3369 state7)))))))))) ∧ (Lower.execList [code_3370,code_3371,code_3372,code_3373] (Arm64.exec code_3369 state7)).x 0 = 1
  rw [e7]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3365) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3366) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3367) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3368) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3369) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3370) ∧ (PCs base 3376 [(3371,code_3371),(3372,code_3372),(3373,code_3373)] (Arm64.exec code_3370 state8))))))))))) ∧ (Lower.execList [code_3371,code_3372,code_3373] (Arm64.exec code_3370 state8)).x 0 = 1
  rw [e8]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3365) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3366) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3367) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3368) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3369) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3370) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3371) ∧ (PCs base 3376 [(3372,code_3372),(3373,code_3373)] (Arm64.exec code_3371 state9)))))))))))) ∧ (Lower.execList [code_3372,code_3373] (Arm64.exec code_3371 state9)).x 0 = 1
  rw [e9]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3365) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3366) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3367) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3368) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3369) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3370) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3371) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3372) ∧ (PCs base 3376 [(3373,code_3373)] (Arm64.exec code_3372 state10))))))))))))) ∧ (Lower.execList [code_3373] (Arm64.exec code_3372 state10)).x 0 = 1
  rw [e10]
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3365) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3366) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3367) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3368) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3369) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3370) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3371) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3372) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3373) ∧ (PCs base 3376 [] (Arm64.exec code_3373 state11)))))))))))))) ∧ (Lower.execList [] (Arm64.exec code_3373 state11)).x 0 = 1
  rw [e11]
  have xp0 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e0).symm
  have fp0 := (congrArg Arm64.State.flags e0).symm
  have pp0 := (congrArg Arm64.State.pc e0).symm
  simp only [code_3362,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3363,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3364,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3365,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3366,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3367,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3368,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3369,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3370,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3371,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3372,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [code_3373,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  change (state.pc = base+BitVec.ofNat 64 (4*3362) ∧ (state1.pc = base+BitVec.ofNat 64 (4*3363) ∧ (state2.pc = base+BitVec.ofNat 64 (4*3364) ∧ (state3.pc = base+BitVec.ofNat 64 (4*3365) ∧ (state4.pc = base+BitVec.ofNat 64 (4*3366) ∧ (state5.pc = base+BitVec.ofNat 64 (4*3367) ∧ (state6.pc = base+BitVec.ofNat 64 (4*3368) ∧ (state7.pc = base+BitVec.ofNat 64 (4*3369) ∧ (state8.pc = base+BitVec.ofNat 64 (4*3370) ∧ (state9.pc = base+BitVec.ofNat 64 (4*3371) ∧ (state10.pc = base+BitVec.ofNat 64 (4*3372) ∧ (state11.pc = base+BitVec.ofNat 64 (4*3373) ∧ (state12.pc = base+BitVec.ofNat 64 (4*3376)))))))))))))) ∧ state12.x 0 = 1
  simp only [xp11,fp11,pp11,xp10,fp10,pp10,xp9,fp9,pp9,xp8,fp8,pp8,xp7,fp7,pp7,xp6,fp6,pp6,xp5,fp5,pp5,xp4,fp4,pp4,xp3,fp3,pp3,xp2,fp2,pp2,xp1,fp1,pp1,xp0,fp0,pp0,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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

theorem source_07 (state : Arm64.State) (base : Addr)
    (pc : state.pc = base+13448) (guard : Guard (state.x 12) 7) :
    PCs base 3376 p07 state ∧ (Lower.execList (instructions p07) state).x 0 = 1 := by
  let state1 := Arm64.exec code_3362 state
  let state2 := Arm64.exec code_3363 state1
  let state3 := Arm64.exec code_3364 state2
  let state4 := Arm64.exec code_3365 state3
  let state5 := Arm64.exec code_3366 state4
  let state6 := Arm64.exec code_3367 state5
  let state7 := Arm64.exec code_3368 state6
  let state8 := Arm64.exec code_3369 state7
  let state9 := Arm64.exec code_3370 state8
  let state10 := Arm64.exec code_3371 state9
  let state11 := Arm64.exec code_3372 state10
  let state12 := Arm64.exec code_3373 state11
  exact source_07_aux state state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 base rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl pc guard
#print axioms source_07
end SShape.Split.Values.MacroPaths
