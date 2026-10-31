import SDscan.Split.Quote.LinkSaved
import SDscan.Split.Quote.ReachableInduction

/-! [inferred] Derive return-origin control from actual LR stores/loads,
conditional only on protection of saved-link bytes by other stores.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — reduce return provenance to the precise remaining store-domain obligation.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem link_step (run : Run 2) (stores : LinkStoreInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i))
    (safe : Word.Safe [Dead.code i] state) (before : LinkState run state) :
    LinkState run (Word.exec (Dead.code i) state) := by
  rcases link_actions i bound with ⟨off,actual,member⟩ | saved | ⟨kept,noSlot⟩
  · rw [actual]
    have value : (Word.exec (.branch true off) state).machine.x 30 = state.machine.pc+4 := rfl
    have origin : ReturnOrigin run ((Word.exec (.branch true off) state).machine.x 30) := by
      apply Or.inr
      refine ⟨i+1,member,?_⟩
      rw [value,pc]
      simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
    exact before.after_outside run state _ origin (by intro address bytes impossible; simp [Arm64.Conformance.stores] at impossible)
  · obtain ⟨load,off,actual,alignment,extent,member⟩ := saved
    rw [actual] at safe ⊢
    cases load with
    | false => exact before.saved_store run state (reached.frame run state) off alignment extent
    | true =>
      have origin := before.saved_load run state (reached.frame run state) off member safe
      exact before.after_outside run state _ origin (by intro address bytes impossible; simp [Arm64.Conformance.stores] at impossible)
  · have outside := stores state i reached bound pc (by intro off; rw [noSlot]; simp)
    have origin : ReturnOrigin run ((Word.exec (Dead.code i) state).machine.x 30) := by
      change ReturnOrigin run ((Arm64.exec (Dead.code i) state.machine).x 30)
      rw [preserves30_sound _ kept state.machine]
      exact before.link
    exact before.after_outside run state _ origin outside

theorem link_state_of_stores (run : Run 2) (stores : LinkStoreInvariant run)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state) : LinkState run state :=
  source_reachable_induction run (LinkState run) (initial_link_state run)
    (fun state i reached bound pc safe before => link_step run stores state i reached bound pc safe before) state reached

theorem source_returns_of_stores (run : Run 2) (stores : LinkStoreInvariant run) : ReturnOriginInvariant run := by
  intro state _i reached _bound _pc _ret
  exact (link_state_of_stores run stores state reached).link

#print axioms source_returns_of_stores
end SDscan.Split.Quote
