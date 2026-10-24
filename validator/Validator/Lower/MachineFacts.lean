import Validator.Lower.Fetch

/-!
[observed] The fixed image never reads or writes SP; it does not use a stack.
[inferred] SP and LR invariance is checked instruction by instruction, without
any assumption about the initial scratch state or SP alignment.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — architectural boundary.
-/
namespace Validator.Lower
set_option maxRecDepth 32768
set_option maxHeartbeats 500000
set_option backward.isDefEq.respectTransparency false

@[simp] theorem reg30_val : (30 : Fin 31).val = 30 := rfl

def usesSP : Arm64.Instr → Bool
  | .memory _ _ _ rn _ => rn == 31
  | .addSub _ _ flags rd rn (.imm _) => rn == 31 || (!flags && rd == 31)
  | .logical _ op _ rd _ (.imm _) => op != .ands && rd == 31
  | .pair .. => true
  | _ => false

theorem image_no_sp : IdentImage.intended.all (fun i => !usesSP i) = true := by decide

def Stable : Arm64.Instr → Bool
  | .addSub _ _ flags d _ _ => decide (d.toNat < 30 ∨ flags = true ∧ d.toNat = 31)
  | .logical _ _ _ d _ _ | .moveWide _ _ d _ _ | .bitfield _ _ d _ _ _ |
    .bit _ _ d _ | .vecToGP _ _ d _ _ => decide (d.toNat < 30)
  | .memory load size d _ (.offset _) => !load || size == .q || decide (d.toNat < 30)
  | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. |
    .branch false _ | .branchCond .. | .branchReg .. => true
  | _ => false

theorem stable_keeps (i : Arm64.Instr) (hi : Stable i = true) (s : Arm64.State) :
    (Arm64.exec i s).sp = s.sp ∧ (Arm64.exec i s).x ⟨30,by decide⟩ = s.x ⟨30,by decide⟩ := by
  cases i with
  | addSub w sub flags d r rhs =>
    simp only [Stable,decide_eq_true_eq] at hi
    rcases hi with hd | ⟨hf,hd⟩
    · have hlt : d.toNat < 31 := by omega
      have hne : 30 ≠ d.toNat := by omega
      cases flags <;> simp [Arm64.execAdd,Arm64.State.write,Arm64.State.writeX,hlt,hne]
    · subst flags
      simp [Arm64.execAdd,Arm64.State.write,Arm64.State.writeX,hd]
  | logical w op inv d r rhs =>
    have hd : d.toNat < 30 := by simpa [Stable] using hi
    have hlt : d.toNat < 31 := by omega
    have hne : 30 ≠ d.toNat := by omega
    cases op <;> simp [Arm64.execLogical,Arm64.State.write,Arm64.State.writeX,hlt,hne]
  | branch link off => cases link <;> simp_all [Stable]
  | memory load size d r mode =>
    cases mode <;> cases load <;> cases size <;> simp_all [Stable,Arm64.execMemory,Arm64.address,Arm64.writeback,
      Arm64.State.writeX,Arm64.State.writeV]
    all_goals have hlt : d.toNat < 31 := by omega
    all_goals have hne : 30 ≠ d.toNat := by omega
    all_goals simp_all
  | _ =>
    simp only [Stable] at hi
    all_goals try contradiction
    all_goals simp_all [Arm64.execLogical,Arm64.execMoveWide,Arm64.execBitfield,Arm64.execBit,
      Arm64.execVecMovi,Arm64.execVecCompare,Arm64.execVecLogical,Arm64.execVecShrn,
      Arm64.State.write,Arm64.State.writeX,Arm64.State.writeV]
    all_goals repeat' split <;> simp_all
    all_goals intros
    all_goals omega

theorem image_stable : IdentImage.intended.all Stable = true := by decide

theorem image_keeps (j : Fin IdentImage.words.length) (s : Arm64.State) :
    (Arm64.exec (IdentImage.intended[j.val]'(by have := j.isLt; simpa [IdentImage.words, IdentImage.intended] using this)) s).sp = s.sp ∧
    (Arm64.exec (IdentImage.intended[j.val]'(by have := j.isLt; simpa [IdentImage.words, IdentImage.intended] using this)) s).x 30 = s.x 30 := by
  apply stable_keeps
  exact List.all_eq_true.mp image_stable _ (List.getElem_mem _)

theorem path_keeps (base : Addr) (out : Region) (is : List Arm64.Instr) (s : Arm64.State)
    (h : FramedPath base out is s) :
    (execList is s).sp = s.sp ∧ (execList is s).x 30 = s.x 30 := by
  induction is generalizing s with
  | nil => exact ⟨rfl,rfl⟩
  | cons i is ih =>
    rcases h with ⟨⟨j,_,hi⟩,_,ht⟩
    have hk := image_keeps j s
    rw [hi] at hk
    obtain ⟨hs,hr⟩ := ih _ ht
    exact ⟨hs.trans hk.1,hr.trans hk.2⟩

#print axioms image_no_sp
#print axioms image_keeps
#print axioms path_keeps
end Validator.Lower
