import SDscan.Split.Quote.Exhaustion
import SDscan.Split.Quote.ReadOnly

/-! [inferred] Before refusal, quote scanning may change precisely the
listed temporary registers. This semantic checker proves the frame on every
accepted instruction; it does not require equal dead values.
-- @ref LLP 0002.003#34-producers — check the temporary-register frame against execution.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def scratch (r : Arm64.Reg) : Bool := decide (r.toNat ∈ [0,1,4,8,11,22] ∨ r.toNat = 31)

def scratchCheck : Arm64.Instr → Bool
  | .addSub _ _ flags d .. => scratch d && decide (d.toNat < 31 ∨ flags = true)
  | .logical _ _ _ d .. => scratch d && decide (d.toNat < 31)
  | .bit _ _ d _ => scratch d
  | .memory true size d _ (.offset _) | .memory true size d _ (.reg ..) =>
    if size == .q then decide (d.toNat < 6) else scratch d
  | .vecMovi d .. | .vecCompare _ d .. | .vecLogical _ d .. | .vecShrn d .. => decide (d.toNat < 6)
  | .vecToGP _ _ d .. => scratch d
  | .branch false _ | .branchCond .. | .compareBranch .. => true
  | _ => false

theorem scratch_different (r : Fin 31) (d : Arm64.Reg)
    (absent : r.val ∉ [0,1,4,8,11,22]) (yes : scratch d = true) : r.val ≠ d.toNat := by
  have values := of_decide_eq_true yes
  change d.toNat ∈ [0,1,4,8,11,22] ∨ d.toNat = 31 at values
  intro eq
  rcases values with member | zr
  · exact absent (eq ▸ member)
  · have := r.isLt
    omega

theorem scratch_write (s : Arm64.State) (d : Arm64.Reg) (value : Addr)
    (sp : Bool) (r : Fin 31) (different : r.val ≠ d.toNat) :
    (s.writeX d value sp).x r = s.x r := by
  unfold Arm64.State.writeX
  split <;> simp_all
  split <;> rfl

@[simp] theorem scratch_write_v (s : Arm64.State) (d : Arm64.Reg) (value : Addr) (sp : Bool) :
    (s.writeX d value sp).v = s.v := by
  unfold Arm64.State.writeX
  split <;> first | rfl | (split <;> rfl)

@[simp] theorem scratch_write_sp (s : Arm64.State) (d : Arm64.Reg) (value : Addr) :
    (s.writeX d value false).sp = s.sp := by
  unfold Arm64.State.writeX
  split <;> rfl

theorem scratchCheck_sound (instruction : Arm64.Instr) (yes : scratchCheck instruction = true)
    (s : Arm64.State) : ExhaustAgree s (Arm64.exec instruction s) := by
  have memory : (Arm64.exec instruction s).mem = s.mem := by
    apply readOnly_memory
    cases instruction <;> simp_all [scratchCheck,readOnly]
    case memory load size d n mode => cases load <;> cases mode <;> simp_all [scratchCheck,readOnly]
  refine ⟨memory.symm,?_,?_,?_⟩
  · cases instruction <;> try rfl
    case addSub width sub flags d n rhs =>
      have form := of_decide_eq_true (Bool.and_eq_true_iff.mp yes).2
      cases flags <;> simp_all [scratchCheck,Lower.exec_add,Arm64.execAdd,Arm64.State.write,Arm64.State.writeX]
      split <;> rfl
    case logical width op inv d n rhs =>
      have valid : d.toNat < 31 := of_decide_eq_true (Bool.and_eq_true_iff.mp yes).2
      cases op <;> simp [Arm64.execLogical,Arm64.State.write,Arm64.State.writeX,valid]
    case bit => simp [Arm64.execBit,Arm64.State.write]
    case vecToGP => simp [Lower.exec_toGP,Arm64.State.write]
    case branch link off => cases link <;> rfl
    case memory load size d n mode =>
      cases load <;> cases mode <;> simp_all [scratchCheck,Arm64.execMemory,Arm64.writeback,
        Arm64.address,Arm64.State.write,Arm64.State.writeX,Arm64.State.writeV]
      all_goals split <;> first | rfl | (split <;> rfl)
    all_goals simp_all [scratchCheck]
  · intro r absent
    cases instruction <;> simp only [scratchCheck] at yes
    all_goals try contradiction
    case addSub width sub flags d n rhs =>
      have diff := scratch_different r d absent (Bool.and_eq_true_iff.mp yes).1
      cases flags <;> simp [Lower.exec_add,Arm64.execAdd,Arm64.State.write,scratch_write,diff]
    case logical width op inv d n rhs =>
      have diff := scratch_different r d absent (Bool.and_eq_true_iff.mp yes).1
      cases op <;> simp [Lower.exec_logical,Arm64.execLogical,Arm64.State.write,scratch_write,diff]
    case bit width op d n =>
      have diff := scratch_different r d absent yes
      simp [Lower.exec_bit,Arm64.execBit,Arm64.State.write,scratch_write,diff]
    case branch link off => cases link <;> simp_all [Arm64.exec]
    case branchCond cond off => rfl
    case compareBranch width nz d off => rfl
    case memory load size d n mode =>
      cases load <;> cases mode <;> simp only [scratchCheck] at yes
      all_goals try contradiction
      all_goals
        by_cases q : size = .q
        · subst size
          simp [Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.State.writeV]
        · have diff := scratch_different r d absent (by simpa [q] using yes)
          simp [Arm64.execMemory,Arm64.address,Arm64.writeback,q,Arm64.State.write,scratch_write,diff]
    case vecMovi => rfl
    case vecCompare => rfl
    case vecLogical => rfl
    case vecShrn => rfl
    case vecToGP width bits d n index =>
      have diff := scratch_different r d absent yes
      simp [Lower.exec_toGP,Arm64.State.write,scratch_write,diff]
  · intro r high
    cases instruction <;> simp only [scratchCheck] at yes
    all_goals try contradiction
    case addSub width sub flags d n rhs => cases flags <;> simp [Arm64.execAdd,Arm64.State.write]
    case logical width op inv d n rhs => cases op <;> simp [Arm64.execLogical,Arm64.State.write]
    case bit => simp [Arm64.execBit,Arm64.State.write]
    case branch link off => cases link <;> rfl
    case branchCond => rfl
    case compareBranch => rfl
    case memory load size d n mode =>
      cases load <;> cases mode <;> simp only [scratchCheck] at yes
      all_goals try contradiction
      all_goals
        by_cases q : size = .q
        · subst size
          have bound : d.toNat < 6 := by simpa using yes
          have different : r.val ≠ d.toNat := by omega
          simp [Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.State.writeV,different]
        · simp [Arm64.execMemory,Arm64.address,Arm64.writeback,q]
    case vecMovi d imm only =>
      have bound := of_decide_eq_true yes
      have different : r.val ≠ d.toNat := by omega
      simp [Lower.exec_movi,Arm64.execVecMovi,Arm64.State.writeV,different]
    case vecCompare op d n m =>
      have bound := of_decide_eq_true yes
      have different : r.val ≠ d.toNat := by omega
      simp [Lower.exec_compare,Arm64.execVecCompare,Arm64.State.writeV,different]
    case vecLogical op d n m =>
      have bound := of_decide_eq_true yes
      have different : r.val ≠ d.toNat := by omega
      simp [Lower.exec_vecLogical,Arm64.execVecLogical,Arm64.State.writeV,different]
    case vecShrn d n amount =>
      have bound := of_decide_eq_true yes
      have different : r.val ≠ d.toNat := by omega
      simp [Lower.exec_shrn,Arm64.execVecShrn,Arm64.State.writeV,different]
    case vecToGP => simp [Lower.exec_toGP,Arm64.State.write]

theorem ExhaustAgree.refl (s : Arm64.State) : ExhaustAgree s s :=
  ⟨rfl,rfl,fun _ _ => rfl,fun _ _ => rfl⟩

theorem ExhaustAgree.symm {s t : Arm64.State} (h : ExhaustAgree s t) : ExhaustAgree t s :=
  ⟨h.memory.symm,h.stack.symm,fun r hr => (h.gp r hr).symm,fun r hr => (h.vectors r hr).symm⟩

theorem ExhaustAgree.trans {s t u : Arm64.State} (h : ExhaustAgree s t) (j : ExhaustAgree t u) : ExhaustAgree s u :=
  ⟨h.memory.trans j.memory,h.stack.trans j.stack,fun r hr => (h.gp r hr).trans (j.gp r hr),
    fun r hr => (h.vectors r hr).trans (j.vectors r hr)⟩

theorem scratch_execute (code : List Arm64.Instr) (yes : code.all scratchCheck = true) (s : Arm64.State) :
    ExhaustAgree s (execList code s) := by
  induction code generalizing s with
  | nil => exact ExhaustAgree.refl s
  | cons instruction rest ih =>
    obtain ⟨one,tail⟩ := Bool.and_eq_true_iff.mp yes
    exact (scratchCheck_sound instruction one s).trans (ih tail (Arm64.exec instruction s))

#print axioms scratch_execute
end SDscan.Split.Quote
