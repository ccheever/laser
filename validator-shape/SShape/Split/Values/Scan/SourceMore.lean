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

def sourceMorePlan : Plan := [(76,s76), (77,s77), (78,s78), (79,s79), (80,s80), (81,s81), (82,s82), (83,s83), (84,s84), (85,s85), (86,s86), (87,s87), (88,s88), (89,s89), (90,s90)]
theorem sourceMore_aux (state : Arm64.State)
    (state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 state13 state14 state15 : Arm64.State) (base : Addr)
    (e0 : Arm64.exec s76 state = state1)
    (e1 : Arm64.exec s77 state1 = state2)
    (e2 : Arm64.exec s78 state2 = state3)
    (e3 : Arm64.exec s79 state3 = state4)
    (e4 : Arm64.exec s80 state4 = state5)
    (e5 : Arm64.exec s81 state5 = state6)
    (e6 : Arm64.exec s82 state6 = state7)
    (e7 : Arm64.exec s83 state7 = state8)
    (e8 : Arm64.exec s84 state8 = state9)
    (e9 : Arm64.exec s85 state9 = state10)
    (e10 : Arm64.exec s86 state10 = state11)
    (e11 : Arm64.exec s87 state11 = state12)
    (e12 : Arm64.exec s88 state12 = state13)
    (e13 : Arm64.exec s89 state13 = state14)
    (e14 : Arm64.exec s90 state14 = state15)
    (pc : state.pc = base+304)
    (guard : decide ((state.x 9).toNat ≤ (state.x 13).toNat) = false)
    (hbyte : (byte state == 10) = false)
    : PCs base 76 sourceMorePlan state ∧ (Lower.execList (instructions sourceMorePlan) state).x 13 = state.x 13+1 := by
  have gb := guard
  change decide ((state.x (⟨9,by decide⟩ : Fin 31)).toNat ≤ (state.x (⟨13,by decide⟩ : Fin 31)).toNat) = false at gb
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (PCs base 76 [(77,s77),(78,s78),(79,s79),(80,s80),(81,s81),(82,s82),(83,s83),(84,s84),(85,s85),(86,s86),(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s76 state))) ∧ (Lower.execList [s77,s78,s79,s80,s81,s82,s83,s84,s85,s86,s87,s88,s89,s90] (Arm64.exec s76 state)).x 13 = state.x 13+1
  rw [e0]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (PCs base 76 [(78,s78),(79,s79),(80,s80),(81,s81),(82,s82),(83,s83),(84,s84),(85,s85),(86,s86),(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s77 state1)))) ∧ (Lower.execList [s78,s79,s80,s81,s82,s83,s84,s85,s86,s87,s88,s89,s90] (Arm64.exec s77 state1)).x 13 = state.x 13+1
  rw [e1]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (PCs base 76 [(79,s79),(80,s80),(81,s81),(82,s82),(83,s83),(84,s84),(85,s85),(86,s86),(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s78 state2))))) ∧ (Lower.execList [s79,s80,s81,s82,s83,s84,s85,s86,s87,s88,s89,s90] (Arm64.exec s78 state2)).x 13 = state.x 13+1
  rw [e2]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (PCs base 76 [(80,s80),(81,s81),(82,s82),(83,s83),(84,s84),(85,s85),(86,s86),(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s79 state3)))))) ∧ (Lower.execList [s80,s81,s82,s83,s84,s85,s86,s87,s88,s89,s90] (Arm64.exec s79 state3)).x 13 = state.x 13+1
  rw [e3]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (PCs base 76 [(81,s81),(82,s82),(83,s83),(84,s84),(85,s85),(86,s86),(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s80 state4))))))) ∧ (Lower.execList [s81,s82,s83,s84,s85,s86,s87,s88,s89,s90] (Arm64.exec s80 state4)).x 13 = state.x 13+1
  rw [e4]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (PCs base 76 [(82,s82),(83,s83),(84,s84),(85,s85),(86,s86),(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s81 state5)))))))) ∧ (Lower.execList [s82,s83,s84,s85,s86,s87,s88,s89,s90] (Arm64.exec s81 state5)).x 13 = state.x 13+1
  rw [e5]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (PCs base 76 [(83,s83),(84,s84),(85,s85),(86,s86),(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s82 state6))))))))) ∧ (Lower.execList [s83,s84,s85,s86,s87,s88,s89,s90] (Arm64.exec s82 state6)).x 13 = state.x 13+1
  rw [e6]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (PCs base 76 [(84,s84),(85,s85),(86,s86),(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s83 state7)))))))))) ∧ (Lower.execList [s84,s85,s86,s87,s88,s89,s90] (Arm64.exec s83 state7)).x 13 = state.x 13+1
  rw [e7]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (state8.pc = base+BitVec.ofNat 64 (4*84) ∧ (PCs base 76 [(85,s85),(86,s86),(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s84 state8))))))))))) ∧ (Lower.execList [s85,s86,s87,s88,s89,s90] (Arm64.exec s84 state8)).x 13 = state.x 13+1
  rw [e8]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (state8.pc = base+BitVec.ofNat 64 (4*84) ∧ (state9.pc = base+BitVec.ofNat 64 (4*85) ∧ (PCs base 76 [(86,s86),(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s85 state9)))))))))))) ∧ (Lower.execList [s86,s87,s88,s89,s90] (Arm64.exec s85 state9)).x 13 = state.x 13+1
  rw [e9]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (state8.pc = base+BitVec.ofNat 64 (4*84) ∧ (state9.pc = base+BitVec.ofNat 64 (4*85) ∧ (state10.pc = base+BitVec.ofNat 64 (4*86) ∧ (PCs base 76 [(87,s87),(88,s88),(89,s89),(90,s90)] (Arm64.exec s86 state10))))))))))))) ∧ (Lower.execList [s87,s88,s89,s90] (Arm64.exec s86 state10)).x 13 = state.x 13+1
  rw [e10]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (state8.pc = base+BitVec.ofNat 64 (4*84) ∧ (state9.pc = base+BitVec.ofNat 64 (4*85) ∧ (state10.pc = base+BitVec.ofNat 64 (4*86) ∧ (state11.pc = base+BitVec.ofNat 64 (4*87) ∧ (PCs base 76 [(88,s88),(89,s89),(90,s90)] (Arm64.exec s87 state11)))))))))))))) ∧ (Lower.execList [s88,s89,s90] (Arm64.exec s87 state11)).x 13 = state.x 13+1
  rw [e11]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (state8.pc = base+BitVec.ofNat 64 (4*84) ∧ (state9.pc = base+BitVec.ofNat 64 (4*85) ∧ (state10.pc = base+BitVec.ofNat 64 (4*86) ∧ (state11.pc = base+BitVec.ofNat 64 (4*87) ∧ (state12.pc = base+BitVec.ofNat 64 (4*88) ∧ (PCs base 76 [(89,s89),(90,s90)] (Arm64.exec s88 state12))))))))))))))) ∧ (Lower.execList [s89,s90] (Arm64.exec s88 state12)).x 13 = state.x 13+1
  rw [e12]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (state8.pc = base+BitVec.ofNat 64 (4*84) ∧ (state9.pc = base+BitVec.ofNat 64 (4*85) ∧ (state10.pc = base+BitVec.ofNat 64 (4*86) ∧ (state11.pc = base+BitVec.ofNat 64 (4*87) ∧ (state12.pc = base+BitVec.ofNat 64 (4*88) ∧ (state13.pc = base+BitVec.ofNat 64 (4*89) ∧ (PCs base 76 [(90,s90)] (Arm64.exec s89 state13)))))))))))))))) ∧ (Lower.execList [s90] (Arm64.exec s89 state13)).x 13 = state.x 13+1
  rw [e13]
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (state8.pc = base+BitVec.ofNat 64 (4*84) ∧ (state9.pc = base+BitVec.ofNat 64 (4*85) ∧ (state10.pc = base+BitVec.ofNat 64 (4*86) ∧ (state11.pc = base+BitVec.ofNat 64 (4*87) ∧ (state12.pc = base+BitVec.ofNat 64 (4*88) ∧ (state13.pc = base+BitVec.ofNat 64 (4*89) ∧ (state14.pc = base+BitVec.ofNat 64 (4*90) ∧ (PCs base 76 [] (Arm64.exec s90 state14))))))))))))))))) ∧ (Lower.execList [] (Arm64.exec s90 state14)).x 13 = state.x 13+1
  rw [e14]
  have xp0 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e0).symm
  have fp0 := (congrArg Arm64.State.flags e0).symm
  have pp0 := (congrArg Arm64.State.pc e0).symm
  have mp0 := (congrArg Arm64.State.mem e0).symm
  simp only [s76,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [s77,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [s78,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [s79,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [s80,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [s81,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [s82,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  simp only [s83,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
  have xp8 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e8).symm
  have fp8 := (congrArg Arm64.State.flags e8).symm
  have pp8 := (congrArg Arm64.State.pc e8).symm
  have mp8 := (congrArg Arm64.State.mem e8).symm
  simp only [s84,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
    show (6 : Fin 31).val = 6 from rfl] at xp8 fp8 pp8 mp8
  have xp9 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e9).symm
  have fp9 := (congrArg Arm64.State.flags e9).symm
  have pp9 := (congrArg Arm64.State.pc e9).symm
  have mp9 := (congrArg Arm64.State.mem e9).symm
  simp only [s85,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
    show (6 : Fin 31).val = 6 from rfl] at xp9 fp9 pp9 mp9
  have xp10 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e10).symm
  have fp10 := (congrArg Arm64.State.flags e10).symm
  have pp10 := (congrArg Arm64.State.pc e10).symm
  have mp10 := (congrArg Arm64.State.mem e10).symm
  simp only [s86,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
    show (6 : Fin 31).val = 6 from rfl] at xp10 fp10 pp10 mp10
  have xp11 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e11).symm
  have fp11 := (congrArg Arm64.State.flags e11).symm
  have pp11 := (congrArg Arm64.State.pc e11).symm
  have mp11 := (congrArg Arm64.State.mem e11).symm
  simp only [s87,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
    show (6 : Fin 31).val = 6 from rfl] at xp11 fp11 pp11 mp11
  have xp12 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e12).symm
  have fp12 := (congrArg Arm64.State.flags e12).symm
  have pp12 := (congrArg Arm64.State.pc e12).symm
  have mp12 := (congrArg Arm64.State.mem e12).symm
  simp only [s88,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
    show (6 : Fin 31).val = 6 from rfl] at xp12 fp12 pp12 mp12
  have xp13 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e13).symm
  have fp13 := (congrArg Arm64.State.flags e13).symm
  have pp13 := (congrArg Arm64.State.pc e13).symm
  have mp13 := (congrArg Arm64.State.mem e13).symm
  simp only [s89,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
    show (6 : Fin 31).val = 6 from rfl] at xp13 fp13 pp13 mp13
  have xp14 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e14).symm
  have fp14 := (congrArg Arm64.State.flags e14).symm
  have pp14 := (congrArg Arm64.State.pc e14).symm
  have mp14 := (congrArg Arm64.State.mem e14).symm
  simp only [s90,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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
    show (6 : Fin 31).val = 6 from rfl] at xp14 fp14 pp14 mp14
  change (state.pc = base+BitVec.ofNat 64 (4*76) ∧ (state1.pc = base+BitVec.ofNat 64 (4*77) ∧ (state2.pc = base+BitVec.ofNat 64 (4*78) ∧ (state3.pc = base+BitVec.ofNat 64 (4*79) ∧ (state4.pc = base+BitVec.ofNat 64 (4*80) ∧ (state5.pc = base+BitVec.ofNat 64 (4*81) ∧ (state6.pc = base+BitVec.ofNat 64 (4*82) ∧ (state7.pc = base+BitVec.ofNat 64 (4*83) ∧ (state8.pc = base+BitVec.ofNat 64 (4*84) ∧ (state9.pc = base+BitVec.ofNat 64 (4*85) ∧ (state10.pc = base+BitVec.ofNat 64 (4*86) ∧ (state11.pc = base+BitVec.ofNat 64 (4*87) ∧ (state12.pc = base+BitVec.ofNat 64 (4*88) ∧ (state13.pc = base+BitVec.ofNat 64 (4*89) ∧ (state14.pc = base+BitVec.ofNat 64 (4*90) ∧ (state15.pc = base+BitVec.ofNat 64 (4*76))))))))))))))))) ∧ state15.x 13 = state.x 13+1
  have hb := hbyte
  change ((state.mem.readLE ((state.mem.readLE (state.x 6+19616) 8)+state.x 13) 1).setWidth 64 == 10#64) = false at hb
  simp only [xp14,fp14,pp14,mp14,xp13,fp13,pp13,mp13,xp12,fp12,pp12,mp12,xp11,fp11,pp11,mp11,xp10,fp10,pp10,mp10,xp9,fp9,pp9,mp9,xp8,fp8,pp8,mp8,xp7,fp7,pp7,mp7,xp6,fp6,pp6,mp6,xp5,fp5,pp5,mp5,xp4,fp4,pp4,mp4,xp3,fp3,pp3,mp3,xp2,fp2,pp2,mp2,xp1,fp1,pp1,mp1,xp0,fp0,pp0,mp0,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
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

theorem sourceMore (state : Arm64.State) (base : Addr) (pc : state.pc = base+304)
    (guard : decide ((state.x 9).toNat ≤ (state.x 13).toNat) = false)
    (hbyte : (byte state == 10) = false)
    : PCs base 76 sourceMorePlan state ∧ (Lower.execList (instructions sourceMorePlan) state).x 13 = state.x 13+1 := by
  let state1 := Arm64.exec s76 state
  let state2 := Arm64.exec s77 state1
  let state3 := Arm64.exec s78 state2
  let state4 := Arm64.exec s79 state3
  let state5 := Arm64.exec s80 state4
  let state6 := Arm64.exec s81 state5
  let state7 := Arm64.exec s82 state6
  let state8 := Arm64.exec s83 state7
  let state9 := Arm64.exec s84 state8
  let state10 := Arm64.exec s85 state9
  let state11 := Arm64.exec s86 state10
  let state12 := Arm64.exec s87 state11
  let state13 := Arm64.exec s88 state12
  let state14 := Arm64.exec s89 state13
  let state15 := Arm64.exec s90 state14
  exact sourceMore_aux state state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 state13 state14 state15 base rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl pc guard hbyte
#print axioms sourceMore
end SShape.Split.Values.Scan
