import SDscan.Split.Line.FrameChecks

-- @ref LLP 0002.003#34-producers — derive direct-frame read and store footprints from checked source forms.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem protected_slot_bounds (offset : Nat) (member : offset ∈ protectedSlots) : offset%8 = 0 ∧ offset+8 ≤ 25904 := by
  rcases List.mem_append.mp member with root | link
  · exact root_slot_bounds offset root
  · exact SPromote.ProtectedMemory.link_bounds offset link

theorem frame_read_domain (run : Run 3) (state : FragmentV1Machine.State) (base : state.machine.x 6 = run.a.frames)
    (size : Size) (rt : Reg) (mode : Address) (checked : frameClass (.memory true size rt 6 mode) = true) :
    ∀ byte, byte < size.bytes → SharedByte run ((Arm64.address state.machine 6 mode).1+BitVec.ofNat 64 byte) := by
  cases mode with
  | offset off =>
    have parts := Bool.and_eq_true_iff.mp checked
    have form := of_decide_eq_true parts.1
    have sizeSame := form.1
    subst size
    intro byte bound
    have readBase : state.machine.readX 6 true = run.a.frames := by simpa +decide [Arm64.State.readX] using base
    have encoded : off = BitVec.ofNat 64 off.toNat := by simp
    change SharedByte run (state.machine.readX 6 true+off+BitVec.ofNat 64 byte)
    rw [readBase,encoded,BitVec.add_assoc,←BitVec.ofNat_add]
    exact shared_frame run (off.toNat+byte) (by change byte < 8 at bound; omega)
  | reg rm ext amount | pre off | post off => contradiction

theorem frame_store_scope (run : Run 3) (state : FragmentV1Machine.State) (base : state.machine.x 6 = run.a.frames)
    (size : Size) (rt : Reg) (mode : Address) (checked : frameClass (.memory false size rt 6 mode) = true) :
    StoreScope run (.memory false size rt 6 mode) state.machine := by
  cases mode with
  | offset off =>
    have parts := Bool.and_eq_true_iff.mp checked
    have form := of_decide_eq_true parts.1
    have sizeSame := form.1
    subst size
    intro linkFalse rootFalse
    have excluded : off.toNat ∉ protectedSlots := by
      have valid := parts.2
      change isLinkSpill (.memory false .x rt (6#5) (.offset off)) = false at linkFalse
      change isRootStore (.memory false .x rt (6#5) (.offset off)) = false at rootFalse
      simp only [linkFalse,rootFalse,Bool.false_or] at valid
      exact of_decide_eq_true valid
    let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
    have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
    have encoded : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [←encoded]
    exact direct_store_scope run.a.frames state.machine rt slot base run.entry.frameNoWrap protectedSlots
      (fun offset member => (protected_slot_bounds offset member).1)
      (fun offset member => (protected_slot_bounds offset member).2)
      (by rw [numeric]; exact excluded)
  | reg rm ext amount | pre off | post off => contradiction

#print axioms frame_read_domain
#print axioms frame_store_scope
end SDscan.Split.Line
