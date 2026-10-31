import SDscan.Split.Quote.CallGraph.Saved

/-! [inferred] Exact LR-origin facts advance through every actual source
instruction, with only the already exposed store-protection premise.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — interpret the finite call-context certificate.
-/
namespace SDscan.Split.Quote.CallGraph
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem transfer_sound (run : Run 2) (stores : LinkStoreInvariant run) (facts : Abs)
    (state : FragmentV1Machine.State) (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i))
    (safe : Word.Safe [Dead.code i] state) (bounded : Bounded facts) (before : Meaning run facts state) :
    Meaning run (transfer i facts) (Word.exec (Dead.code i) state) := by
  rcases link_actions i bound with ⟨off,actual,_member⟩ | ⟨load,off,actual,alignment,extent,_member⟩ | ⟨kept,noSlot⟩
  · have after : transfer i facts = {facts with lr := some (.point (i+1))} := by simp [transfer,actual]
    rw [after,actual]
    refine ⟨?_,homes_frame run facts state _ bounded before.homes (by intro address bytes impossible; simp [Arm64.Conformance.stores] at impossible)⟩
    intro tag known
    have same : Tag.point (i+1) = tag := Option.some.inj known
    subst tag
    change state.machine.pc+4 = run.a.imageBase+BitVec.ofNat 64 (4*(i+1))
    rw [pc]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · cases load with
    | false =>
      have after : transfer i facts = store facts off.toNat := by simp [transfer,actual,linkSlot]
      rw [after,actual]
      exact ⟨before.lr,store_homes run facts state (reached.frame run state) bounded before off alignment extent⟩
    | true =>
      have after : transfer i facts = {facts with lr := home facts off.toNat} := by simp [transfer,actual,linkSlot]
      rw [after,actual]
      rw [actual] at safe
      exact ⟨load_lr run facts state (reached.frame run state) before off safe,
        homes_frame run facts state _ bounded before.homes (by intro address bytes impossible; simp [Arm64.Conformance.stores] at impossible)⟩
  · have notCall : ∀ off, Dead.code i ≠ .branch true off := by
      intro off equal
      have impossible := kept
      rw [equal] at impossible
      change false = true at impossible
      contradiction
    have after : transfer i facts = facts := by
      unfold transfer
      generalize actual : Dead.code i = instruction at noSlot notCall ⊢
      cases instruction
      all_goals first | (simpa only [noSlot]) | skip
    rw [after]
    refine ⟨?_,homes_frame run facts state _ bounded before.homes (stores state i reached bound pc (by intro off; rw [noSlot]; simp))⟩
    intro tag known
    change (Arm64.exec (Dead.code i) state.machine).x 30 = _
    rw [preserves30_sound _ kept state.machine]
    exact before.lr tag known

#print axioms transfer_sound
end SDscan.Split.Quote.CallGraph
