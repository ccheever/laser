import Validator.Lower.Utf8LayerPaths

/-!
[inferred] Preserve Apple-reserved x18, all of x19–x30 and all 128 bits of v8–v15, stronger than
the required low halves. The static predicate excludes SP destinations and stores.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — explicit calling convention frame.
-/
namespace Validator.Lower.Utf8Layer
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def ABIFrame (s t : Arm64.State) : Prop :=
  t.sp = s.sp ∧ (∀ r : Fin 31, 18 ≤ r.val → t.x r = s.x r) ∧
    (∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.v r = s.v r)

def vectorScratch (r : Arm64.Reg) : Bool := decide (r.toNat < 8 ∨ 16 ≤ r.toNat)

def ABISafe : Arm64.Instr → Bool
  | .addSub _ _ flags d _ _ => decide (d.toNat < 18 ∨ flags = true ∧ d.toNat = 31)
  | .logical _ _ _ d _ _ | .vecToGP _ _ d _ _ | .select _ _ d _ _ _ => decide (d.toNat < 18)
  | .memory true .q d _ (.offset _) | .literal true d _ => vectorScratch d
  | .vecMovi d .. | .vecDup d .. | .vecTbl d .. | .vecCompare _ d .. |
    .vecLogical _ d .. | .vecShift _ _ d .. | .vecExt d .. | .vecReduce _ d .. => vectorScratch d
  | .branch false _ | .branchCond .. | .testBranch .. | .branchReg .. => true
  | _ => false

/-- [observed] ADD X18,X18,#1 is excluded by the reserved-register policy. -/
theorem x18_add_not_abiSafe :
    ABISafe (.addSub .x64 false false 18 18 (.imm 1)) = false := by decide

@[simp] theorem exec_reduce (s : Arm64.State) (op : Arm64.Reduction) (d a : Arm64.Reg) :
    Arm64.exec (.vecReduce op d a) s = {Arm64.execVecReduce s op d a with pc := s.pc+4} := rfl
@[simp] theorem exec_select_any (s : Arm64.State) (w : Arm64.Width) (op : Arm64.Select)
    (d a b : Arm64.Reg) (c : BitVec 4) :
    Arm64.exec (.select w op d a b c) s =
      {s.write w d (if Arm64.condition s.flags c then s.read w a else
        (match op with
        | .csel => s.read w b
        | .csinc => s.read w b + 1
        | .csinv => ~~~(s.read w b)
        | .csneg => -(s.read w b))) with pc := s.pc+4} := rfl

theorem abiSafe_readOnly (i : Arm64.Instr) (hi : ABISafe i = true) : ReadOnly i = true := by
  cases i <;> simp_all [ABISafe, ReadOnly]
  all_goals repeat' split at hi <;> try simp_all

theorem abiSafe_keeps (i : Arm64.Instr) (hi : ABISafe i = true) (s : Arm64.State) :
    ABIFrame s (Arm64.exec i s) := by
  cases i with
  | addSub w sub flags d r rhs =>
    simp only [ABISafe, decide_eq_true_eq] at hi
    rcases hi with hd | ⟨hf,hd⟩
    · have hlt : d.toNat < 31 := by omega
      cases flags <;> simp [ABIFrame, Arm64.execAdd, Arm64.State.write, Arm64.State.writeX, hlt]
      all_goals intro r hr; intros <;> omega
    · subst flags
      simp [ABIFrame, Arm64.execAdd, Arm64.State.write, Arm64.State.writeX, hd]
  | logical w op inv d r rhs =>
    have hd : d.toNat < 18 := by simpa [ABISafe] using hi
    have hlt : d.toNat < 31 := by omega
    cases op <;> simp [ABIFrame, Arm64.execLogical, Arm64.State.write, Arm64.State.writeX, hlt]
    all_goals intro r hr; intros <;> omega
  | memory load size d r mode =>
    cases load <;> cases size <;> cases mode <;> simp_all [ABISafe, vectorScratch]
    simp [ABIFrame, Arm64.execMemory, Arm64.address, Arm64.writeback, Arm64.State.writeV]
    intro r hr hlo
    intros <;> omega
  | select w op d a b c =>
    have hd : d.toNat < 18 := by simpa [ABISafe] using hi
    have hlt : d.toNat < 31 := by omega
    cases w <;> cases op <;> simp [ABIFrame, Arm64.State.write, Arm64.State.writeX, hlt]
    all_goals intro r hr; intros <;> omega
  | branch link off => cases link <;> simp_all [ABISafe, ABIFrame]
  | testBranch nz r bit off => simp [ABIFrame, Arm64.exec]
  | literal vec d off =>
    cases vec <;> simp_all [ABISafe, vectorScratch]
    simp [ABIFrame, Arm64.execLiteral, Arm64.State.writeV]
    intro r hr hlo
    intros <;> omega
  | vecToGP w bits d a index =>
    have hd : d.toNat < 18 := by simpa [ABISafe] using hi
    have hlt : d.toNat < 31 := by omega
    simp [ABIFrame, Arm64.State.write, Arm64.State.writeX, hlt]
    intro r hr; intros <;> omega
  | _ =>
    simp only [ABISafe] at hi
    all_goals try contradiction
    all_goals simp_all [ABIFrame, vectorScratch, Arm64.execVecMovi, Arm64.execVecDup,
      Arm64.execVecTbl, Arm64.execVecCompare, Arm64.execVecLogical, Arm64.execVecShift,
      Arm64.execVecReduce, Arm64.State.writeV]
    all_goals intros
    all_goals intros <;> omega

theorem abiFrame_trans (s t u : Arm64.State) (h : ABIFrame s t) (g : ABIFrame t u) : ABIFrame s u :=
  ⟨g.1.trans h.1, fun r hr => (g.2.1 r hr).trans (h.2.1 r hr),
    fun r hr hl => (g.2.2 r hr hl).trans (h.2.2 r hr hl)⟩

theorem certified_keeps (xs : List Arm64.Instr) (s : Arm64.State)
    (h : Certified (fun i _ => ABISafe i = true) xs s) :
    ABIFrame s (execList xs s) ∧ (execList xs s).mem = s.mem := by
  induction xs generalizing s with
  | nil => exact ⟨⟨rfl,by intros; rfl,by intros; rfl⟩,rfl⟩
  | cons i xs ih =>
    obtain ⟨ha,hm⟩ := ih _ h.2
    exact ⟨abiFrame_trans _ _ _ (abiSafe_keeps i h.1 s) ha,
      hm.trans (readOnly_mem i (abiSafe_readOnly i h.1) s)⟩

#print axioms abiSafe_keeps
end Validator.Lower.Utf8Layer
