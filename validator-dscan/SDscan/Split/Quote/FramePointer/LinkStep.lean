import SDscan.Split.Quote.FramePointer.Access

/-! [inferred] LR provenance and pointer-home provenance advance together;
the current state-field pointer supplies its own store-protection proof.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — avoid assuming a whole-run callback store invariant to derive pointer types.
-/
namespace SDscan.Split.Quote.FramePointer
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem link_step_current (run : Run 2) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (safe : Word.Safe [Dead.code i] state)
    (before : LinkState run state)
    (outside : (∀ off, linkSlot (Dead.code i) ≠ some (false,off)) →
      ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
        SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes) :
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
  · have origin : ReturnOrigin run ((Word.exec (Dead.code i) state).machine.x 30) := by
      change ReturnOrigin run ((Arm64.exec (Dead.code i) state.machine).x 30)
      rw [preserves30_sound _ kept state.machine]
      exact before.link
    exact before.after_outside run state _ origin (outside (by intro off; rw [noSlot]; simp))

theorem links_step (run : Run 2) (stores : PublicStoreInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (safe : Word.Safe [Dead.code i] state)
    (before : Context run state) : LinkState run (Word.exec (Dead.code i) state) := by
  apply link_step_current run state i reached bound pc safe before.links
  intro notLink
  by_cases direct : frameStore (Dead.code i) = true
  · exact frame_store_outside run state (Dead.code i) (reached.frame run state) direct (frame_store_point i bound) notLink
  · intro address bytes stored
    have scope := nonframe_scope run stores state i reached bound pc before.reg16 (Bool.eq_false_of_ne_true direct) address bytes stored
    apply scope_mono run.a.frames protectedSlots SPromote.Context.links _ _ scope
    intro offset member
    exact List.mem_append_left _ (List.mem_append_left _ (List.mem_append_left _ member))

end SDscan.Split.Quote.FramePointer
