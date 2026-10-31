import SDscan.Split.Quote.LiveFacts

/-! [inferred] Control instructions consult only their checked inputs. Calls
write the same physical return address in both executions; other scratch
registers are carried according to the validated demand masks.
-- @ref LLP 0002.003#34-producers — semantic control replay through unchanged continuations.
-/
namespace SDscan.Split.Quote
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def control : Instr → Bool
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => true
  | _ => false

theorem branch_live (instruction : Instr) (eligible : control instruction = true)
    (before after : Nat) (s t : State) (same : RegisterAgree before s t)
    (inputs : LiveBits.Included (Dead.effects instruction).1 before)
    (carryGP : after.testBit 0 = true → before.testBit 0 = true)
    (carryVector : ∀ i, i < 6 → after.testBit (i+1) = true → before.testBit (i+1) = true) :
    RegisterAgree after (Arm64.exec instruction s) (Arm64.exec instruction t) := by
  have carried : LiveBits.Agree after s t := by
    constructor
    · intro r wanted
      apply same.registers.1 r
      rcases wanted with different | needed
      · exact Or.inl different
      · exact Or.inr (carryGP needed)
    · intro r wanted
      apply same.registers.2 r
      rcases wanted with high | needed
      · exact Or.inl high
      · by_cases high : 6 ≤ r.val
        · exact Or.inl high
        · exact Or.inr (carryVector r.val (by omega) needed)
  refine ⟨?_,?_,?_,?_,?_⟩
  · cases instruction <;> simp only [control] at eligible <;> try contradiction
    case branch link off => cases link <;> simp [Arm64.exec,same.pc]
    case branchCond cond off => simp [Arm64.exec,same.pc,same.flags]
    case compareBranch width nonzero r off =>
      have read := LiveBits.gp_input before s t same.registers r inputs
      simp [exec_cb,State.read,read,same.pc]
    case testBranch nonzero r bit off =>
      have read := LiveBits.gp_input before s t same.registers r inputs
      simp [Arm64.exec,read,same.pc]
    case branchReg r ret =>
      have read := LiveBits.gp_input before s t same.registers r inputs
      simpa only [Lower.exec_ret] using read
  · cases instruction <;> simp only [control] at eligible <;> try contradiction
    case branch link off => cases link <;> exact same.stack
    all_goals exact same.stack
  · cases instruction <;> simp only [control] at eligible <;> try contradiction
    case branch link off => cases link <;> exact same.flags
    all_goals exact same.flags
  · intro r wanted
    cases instruction <;> simp only [control] at eligible <;> try contradiction
    case branch link off =>
      cases link with
      | false => exact carried.1 r wanted
      | true =>
        change (if r.val = 30 then s.pc+4 else s.x r) = (if r.val = 30 then t.pc+4 else t.x r)
        by_cases lr : r.val = 30
        · simp only [lr,ite_true,same.pc]
        · simp only [lr,ite_false]
          exact carried.1 r wanted
    all_goals exact carried.1 r wanted
  · intro r wanted
    cases instruction <;> simp only [control] at eligible <;> try contradiction
    case branch link off => cases link <;> exact carried.2 r wanted
    all_goals exact carried.2 r wanted

theorem branch_actual (i j : Nat) (bound : i < 4359) (next : j ∈ Dead.next i)
    (eligible : control (Dead.code i) = true)
    (s t : State) (same : RegisterAgree (Dead.live i) s t) :
    RegisterAgree (Dead.live j) (Arm64.exec (Dead.code i) s) (Arm64.exec (Dead.code i) t) := by
  have noDefs : (Dead.effects (Dead.code i)).2 = 0 := by
    generalize actual : Dead.code i = instruction at eligible ⊢
    cases instruction <;> simp_all [control,Dead.effects]
  apply branch_live (Dead.code i) eligible (Dead.live i) (Dead.live j) s t same (live_inputs i bound)
  · intro wanted
    apply live_carried i j bound next 0 (by decide) wanted
    rw [noDefs]
    rfl
  · intro bit hi wanted
    apply live_carried i j bound next (bit+1) (by omega) wanted
    rw [noDefs]
    simp

#print axioms branch_actual
end SDscan.Split.Quote
