import SShape.Split.Values.Scan.Asm

-- @ref LLP 0002.003#34-producers — check the actual guarded scan path with abstract intermediate fields.
namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Asm ProjectionAsm MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [local irreducible] Arm64.exec

def targetMorePlan : Plan := [(76,t76), (77,t77), (78,t78), (79,t79), (80,t80), (81,t81), (82,t82), (83,t83)]
theorem targetMore_aux (state : Arm64.State)
    (state1 state2 state3 state4 state5 state6 state7 state8 : Arm64.State) (base : Addr)
    (e0 : Arm64.exec t76 state = state1)
    (e1 : Arm64.exec t77 state1 = state2)
    (e2 : Arm64.exec t78 state2 = state3)
    (e3 : Arm64.exec t79 state3 = state4)
    (e4 : Arm64.exec t80 state4 = state5)
    (e5 : Arm64.exec t81 state5 = state6)
    (e6 : Arm64.exec t82 state6 = state7)
    (e7 : Arm64.exec t83 state7 = state8)
    (pc : state.pc = base+304)
    (guard : decide ((state.x 9).toNat ≤ (state.x 13).toNat) = false)
    (hbyte : (byte state == 10) = false)
    : PCs base 76 targetMorePlan state ∧ (Lower.execList (instructions targetMorePlan) state).x 13 = state.x 13+1 := by
  have gb := guard
  change decide ((state.x (⟨9,by decide⟩ : Fin 31)).toNat ≤ (state.x (⟨13,by decide⟩ : Fin 31)).toNat) = false at gb
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (PCs base 76 [(77,t77),(78,t78),(79,t79),(80,t80),(81,t81),(82,t82),(83,t83)] (Arm64.exec t76 state))) ∧ (Lower.execList [t77,t78,t79,t80,t81,t82,t83] (Arm64.exec t76 state)).x 13 = state.x 13+1
  rw [e0]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (PCs base 76 [(78,t78),(79,t79),(80,t80),(81,t81),(82,t82),(83,t83)] (Arm64.exec t77 state1)))) ∧ (Lower.execList [t78,t79,t80,t81,t82,t83] (Arm64.exec t77 state1)).x 13 = state.x 13+1
  rw [e1]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (PCs base 76 [(79,t79),(80,t80),(81,t81),(82,t82),(83,t83)] (Arm64.exec t78 state2))))) ∧ (Lower.execList [t79,t80,t81,t82,t83] (Arm64.exec t78 state2)).x 13 = state.x 13+1
  rw [e2]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (PCs base 76 [(80,t80),(81,t81),(82,t82),(83,t83)] (Arm64.exec t79 state3)))))) ∧ (Lower.execList [t80,t81,t82,t83] (Arm64.exec t79 state3)).x 13 = state.x 13+1
  rw [e3]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (PCs base 76 [(81,t81),(82,t82),(83,t83)] (Arm64.exec t80 state4))))))) ∧ (Lower.execList [t81,t82,t83] (Arm64.exec t80 state4)).x 13 = state.x 13+1
  rw [e4]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (PCs base 76 [(82,t82),(83,t83)] (Arm64.exec t81 state5)))))))) ∧ (Lower.execList [t82,t83] (Arm64.exec t81 state5)).x 13 = state.x 13+1
  rw [e5]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (PCs base 76 [(83,t83)] (Arm64.exec t82 state6))))))))) ∧ (Lower.execList [t83] (Arm64.exec t82 state6)).x 13 = state.x 13+1
  rw [e6]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (PCs base 76 [] (Arm64.exec t83 state7)))))))))) ∧ (Lower.execList [] (Arm64.exec t83 state7)).x 13 = state.x 13+1
  rw [e7]
  have xp0 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e0).symm
  have fp0 := (congrArg Arm64.State.flags e0).symm
  have pp0 := (congrArg Arm64.State.pc e0).symm
  have mp0 := (congrArg Arm64.State.mem e0).symm
  simp only [t76,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceXOr,BitVec.reduceSetWidth,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,frame_load_x,byte_load_x,frame_load_flags,byte_load_flags,add_x,add_flags,eor_x,eor_flags,
    descriptor,readOnly_memory,readOnly,
    show (13 : Fin 31).val = 13 from rfl,show (9 : Fin 31).val = 9 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (6 : Fin 31).val = 6 from rfl] at xp0 fp0 pp0 mp0
  have xp1 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e1).symm
  have fp1 := (congrArg Arm64.State.flags e1).symm
  have pp1 := (congrArg Arm64.State.pc e1).symm
  have mp1 := (congrArg Arm64.State.mem e1).symm
  simp only [t77,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceXOr,BitVec.reduceSetWidth,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,frame_load_x,byte_load_x,frame_load_flags,byte_load_flags,add_x,add_flags,eor_x,eor_flags,
    descriptor,readOnly_memory,readOnly,
    show (13 : Fin 31).val = 13 from rfl,show (9 : Fin 31).val = 9 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (6 : Fin 31).val = 6 from rfl] at xp1 fp1 pp1 mp1
  have xp2 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e2).symm
  have fp2 := (congrArg Arm64.State.flags e2).symm
  have pp2 := (congrArg Arm64.State.pc e2).symm
  have mp2 := (congrArg Arm64.State.mem e2).symm
  simp only [t78,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceXOr,BitVec.reduceSetWidth,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,frame_load_x,byte_load_x,frame_load_flags,byte_load_flags,add_x,add_flags,eor_x,eor_flags,
    descriptor,readOnly_memory,readOnly,
    show (13 : Fin 31).val = 13 from rfl,show (9 : Fin 31).val = 9 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (6 : Fin 31).val = 6 from rfl] at xp2 fp2 pp2 mp2
  have xp3 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e3).symm
  have fp3 := (congrArg Arm64.State.flags e3).symm
  have pp3 := (congrArg Arm64.State.pc e3).symm
  have mp3 := (congrArg Arm64.State.mem e3).symm
  simp only [t79,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceXOr,BitVec.reduceSetWidth,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,frame_load_x,byte_load_x,frame_load_flags,byte_load_flags,add_x,add_flags,eor_x,eor_flags,
    descriptor,readOnly_memory,readOnly,
    show (13 : Fin 31).val = 13 from rfl,show (9 : Fin 31).val = 9 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (6 : Fin 31).val = 6 from rfl] at xp3 fp3 pp3 mp3
  have xp4 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e4).symm
  have fp4 := (congrArg Arm64.State.flags e4).symm
  have pp4 := (congrArg Arm64.State.pc e4).symm
  have mp4 := (congrArg Arm64.State.mem e4).symm
  simp only [t80,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceXOr,BitVec.reduceSetWidth,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,frame_load_x,byte_load_x,frame_load_flags,byte_load_flags,add_x,add_flags,eor_x,eor_flags,
    descriptor,readOnly_memory,readOnly,
    show (13 : Fin 31).val = 13 from rfl,show (9 : Fin 31).val = 9 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (6 : Fin 31).val = 6 from rfl] at xp4 fp4 pp4 mp4
  have xp5 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e5).symm
  have fp5 := (congrArg Arm64.State.flags e5).symm
  have pp5 := (congrArg Arm64.State.pc e5).symm
  have mp5 := (congrArg Arm64.State.mem e5).symm
  simp only [t81,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceXOr,BitVec.reduceSetWidth,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,frame_load_x,byte_load_x,frame_load_flags,byte_load_flags,add_x,add_flags,eor_x,eor_flags,
    descriptor,readOnly_memory,readOnly,
    show (13 : Fin 31).val = 13 from rfl,show (9 : Fin 31).val = 9 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (6 : Fin 31).val = 6 from rfl] at xp5 fp5 pp5 mp5
  have xp6 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e6).symm
  have fp6 := (congrArg Arm64.State.flags e6).symm
  have pp6 := (congrArg Arm64.State.pc e6).symm
  have mp6 := (congrArg Arm64.State.mem e6).symm
  simp only [t82,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceXOr,BitVec.reduceSetWidth,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,frame_load_x,byte_load_x,frame_load_flags,byte_load_flags,add_x,add_flags,eor_x,eor_flags,
    descriptor,readOnly_memory,readOnly,
    show (13 : Fin 31).val = 13 from rfl,show (9 : Fin 31).val = 9 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (6 : Fin 31).val = 6 from rfl] at xp6 fp6 pp6 mp6
  have xp7 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e7).symm
  have fp7 := (congrArg Arm64.State.flags e7).symm
  have pp7 := (congrArg Arm64.State.pc e7).symm
  have mp7 := (congrArg Arm64.State.mem e7).symm
  simp only [t83,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceXOr,BitVec.reduceSetWidth,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,frame_load_x,byte_load_x,frame_load_flags,byte_load_flags,add_x,add_flags,eor_x,eor_flags,
    descriptor,readOnly_memory,readOnly,
    show (13 : Fin 31).val = 13 from rfl,show (9 : Fin 31).val = 9 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (6 : Fin 31).val = 6 from rfl] at xp7 fp7 pp7 mp7
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (state8.pc = base+BitVec.ofNat 64 (4*76)))))))))) ∧ state8.x 13 = state.x 13+1
  have hb := hbyte
  change ((state.mem.readLE ((state.mem.readLE (state.x 6+19616) 8)+state.x 13) 1).setWidth 64 == 10#64) = false at hb
  simp only [xp7,fp7,pp7,mp7,xp6,fp6,pp6,mp6,xp5,fp5,pp5,mp5,xp4,fp4,pp4,mp4,xp3,fp3,pp3,mp3,xp2,fp2,pp2,mp2,xp1,fp1,pp1,mp1,xp0,fp0,pp0,mp0,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceXOr,BitVec.reduceSetWidth,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,frame_load_x,byte_load_x,frame_load_flags,byte_load_flags,add_x,add_flags,eor_x,eor_flags,
    descriptor,readOnly_memory,readOnly,
    show (13 : Fin 31).val = 13 from rfl,show (9 : Fin 31).val = 9 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (6 : Fin 31).val = 6 from rfl,cond0_bits,cond1_bits,cond2_bits,bne,gb,hb]
  simp only [Bool.false_eq_true,Bool.true_eq_false,↓reduceIte,pc,BitVec.add_assoc]
  repeat' constructor
  all_goals first | rfl | (simp only [show ∀ x : Addr, (0 : Addr) ||| x = x from fun x => BitVec.zero_or]; rfl)

theorem targetMore (state : Arm64.State) (base : Addr) (pc : state.pc = base+304)
    (guard : decide ((state.x 9).toNat ≤ (state.x 13).toNat) = false)
    (hbyte : (byte state == 10) = false)
    : PCs base 76 targetMorePlan state ∧ (Lower.execList (instructions targetMorePlan) state).x 13 = state.x 13+1 := by
  let state1 := Arm64.exec t76 state
  let state2 := Arm64.exec t77 state1
  let state3 := Arm64.exec t78 state2
  let state4 := Arm64.exec t79 state3
  let state5 := Arm64.exec t80 state4
  let state6 := Arm64.exec t81 state5
  let state7 := Arm64.exec t82 state6
  let state8 := Arm64.exec t83 state7
  exact targetMore_aux state state1 state2 state3 state4 state5 state6 state7 state8 base rfl rfl rfl rfl rfl rfl rfl rfl pc guard hbyte
#print axioms targetMore
end SShape.Split.Values.Scan
