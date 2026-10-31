import SDscan.Split.Quote.SavedChecks
import SDscan.Split.Quote.ReachableInduction

/-! [inferred] Derive the exact LR at scan-line entry from its unique
incoming call. This concerns actual source prefixes, not a callee contract.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the return address later saved at 0x49f0.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem callee_lr_step (run : Run 2) (flow : SourceFlowInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i))
    (nextPC : (Word.exec (Dead.code i) state).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3200)) :
    (Word.exec (Dead.code i) state).machine.x 30 = run.a.imageBase+BitVec.ofNat 64 (4*738) := by
  rcases flow state i reached bound pc with returned | ⟨j,edge,afterPC⟩
  · have outside := source_point_outside run state (reached.entry run state) 3200 (by change 3200 < 4359; decide)
    have input : state.entry.input = run.a := by rw [reached.entry run state]; rfl
    rw [input] at outside
    exact False.elim (outside (nextPC.symm.trans returned))
  · have checked := dead_point_checked i bound
    simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
    have jb := (of_decide_eq_true (List.all_eq_true.mp checked.2 j edge)).1
    have same : j = 3200 := source_pc_injective _ j 3200 jb (by decide) (afterPC.symm.trans nextPC)
    subst j
    have predecessor := callee_predecessor i bound edge
    subst i
    rw [callee_call]
    change state.machine.pc+4 = _
    rw [pc]
    bv_omega

theorem source_callee_lr (run : Run 2) (flow : SourceFlowInvariant run)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3200)) :
    state.machine.x 30 = run.a.imageBase+BitVec.ofNat 64 (4*738) := by
  apply source_reachable_induction run
    (fun state => state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3200) →
      state.machine.x 30 = run.a.imageBase+BitVec.ofNat 64 (4*738)) ?_ ?_ state reached pc
  · intro current
    have same : 0 = 3200 := source_pc_injective _ 0 3200 (by decide) (by decide)
      ((initial_context run).sourcePC.symm.trans current)
    contradiction
  · intro current i history bound currentPC _safe _before afterPC
    exact callee_lr_step run flow current i history bound currentPC afterPC

#print axioms source_callee_lr
end SDscan.Split.Quote
