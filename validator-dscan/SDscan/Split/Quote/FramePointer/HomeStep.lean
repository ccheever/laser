import SDscan.Split.Quote.FramePointer.Homes

/-! [inferred] Update real pointer-home contents at their checked setup
stores; direct private words and indirect public/state-field writes frame
every other pointer home.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve descriptor payloads through all actual source instructions.
-/
namespace SDscan.Split.Quote.FramePointer
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem homes_step (run : Run 2) (stores : PublicStoreInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : Context run state) :
    HomesKnown run (Word.exec (Dead.code i) state) := by
  by_cases direct : frameStore (Dead.code i) = true
  · obtain ⟨size,rt,off,actual⟩ := frame_store_form (Dead.code i) direct
    have check := (point_checked i bound).2.1
    rw [storeCheck,actual] at check
    simp only [show ((6 : Reg) == 6) = true from rfl,ite_true] at check
    have parts := Bool.and_eq_true_iff.mp check
    obtain ⟨rfl,alignment,extent⟩ := of_decide_eq_true parts.1
    cases found : findHome off.toNat with
    | some h =>
      have details := find_home_sound off.toNat h found
      have conditions : i = h.store ∧ rt = 0 ∧ setup i = some (true,h.target) :=
        of_decide_eq_true (by simpa only [found] using parts.2)
      have value := before.setup i bound pc (true,h.target) conditions.2.2
      have encoding : BitVec.ofNat 64 h.offset = off := by rw [details.2,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      rw [actual,conditions.2.1,←encoding]
      exact store_known_home run state before.homes (reached.frame run state) h details.1 value
    | none =>
      have absent := no_home off.toNat found
      let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
      have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
      have encoding : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      have outside : SPromote.Scope.Outside run.a.frames slots (run.a.frames+off) 8 := by
        rw [←encoding]
        apply SPromote.Scope.direct_slot run.a.frames 3238 slots run.entry.frameNoWrap
          (fun offset member => (slots_bounds offset member).1) (fun offset member => (slots_bounds offset member).2) slot
        simpa only [numeric] using absent
      intro h member
      apply home_after_frame run state _ h (before.homes h member)
      intro byte small
      apply home_slot_frame run.a.frames h.offset state (Dead.code i) ?_ byte small
      intro address bytes stored
      rw [actual] at stored
      have pair : address = state.machine.x 6+off ∧ bytes = 8 := by
        simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,Arm64.Size.bytes] using stored
      obtain ⟨rfl,rfl⟩ := pair
      rw [reached.frame run state]
      apply scope_mono run.a.frames slots [h.offset] _ _ outside
      intro offset mem
      have same : offset = h.offset := by simpa using mem
      subst offset
      exact List.mem_map.mpr ⟨h,member,rfl⟩
  · have outside := nonframe_scope run stores state i reached bound pc before.reg16 (Bool.eq_false_of_ne_true direct)
    intro h member
    apply home_after_frame run state _ h (before.homes h member)
    intro byte small
    apply home_slot_frame run.a.frames h.offset state (Dead.code i) ?_ byte small
    intro address bytes stored
    apply scope_mono run.a.frames protectedSlots [h.offset] _ _ (outside address bytes stored)
    intro offset mem
    have same : offset = h.offset := by simpa using mem
    subst offset
    exact List.mem_append_right _ (List.mem_map.mpr ⟨h,member,rfl⟩)

end SDscan.Split.Quote.FramePointer
