import SDscan.Split.Quote.FramePointer.State

/-! [inferred] An indirect state-field access has a real private-frame
address; its bytes are common and its writes avoid the protected homes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — interpret the 24 actual state-field accesses.
-/
namespace SDscan.Split.Quote.FramePointer
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem callback_bounds (i : Nat) (bound : i < 4359) (load : Bool) (size : Size) (rt : Reg) (off start : Addr)
    (actual : Dead.code i = .memory load size rt 16 (.offset off)) (known : frame16 i = some start) :
    (start+off).toNat%8 = 0 ∧ (start+off).toNat+8 ≤ 25904 ∧ size.bytes ≤ 8 ∧ (start+off).toNat ∉ protectedSlots := by
  have check := (point_checked i bound).2.2
  rw [callbackCheck,actual,known] at check
  exact of_decide_eq_true (by simpa only [show ((16 : Reg) == 16) = true from rfl,ite_true] using check)

theorem callback_address (run : Run 2) (state : FragmentV1Machine.State) (i : Nat) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (typed : Reg16Known run state)
    (off start : Addr) (known : frame16 i = some start) :
    (Arm64.address state.machine 16 (.offset off)).1 = run.a.frames+BitVec.ofNat 64 (start+off).toNat := by
  have register := typed i bound pc start known
  change state.machine.x 16+off = _
  rw [BitVec.ofNat_toNat,BitVec.setWidth_eq,register,BitVec.add_assoc]

theorem callback_scope (run : Run 2) (state : FragmentV1Machine.State) (i : Nat) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (typed : Reg16Known run state) (yes : callback i = true) :
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
      SPromote.Scope.Outside run.a.frames protectedSlots address bytes := by
  obtain ⟨load,size,rt,off,start,actual,known⟩ := callback_form i yes
  have bounds := callback_bounds i bound load size rt off start actual known
  have addr := callback_address run state i bound pc typed off start known
  intro address bytes stored
  rw [actual] at stored
  cases load with
  | true => simp [Arm64.Conformance.stores] at stored
  | false =>
    have pair : address = (Arm64.address state.machine 16 (.offset off)).1 ∧ bytes = size.bytes := by
      simpa [Arm64.Conformance.stores] using stored
    obtain ⟨rfl,rfl⟩ := pair
    rw [addr]
    let slot : Fin 3238 := ⟨(start+off).toNat/8,by omega⟩
    have numeric : 8*slot.val = (start+off).toNat := by dsimp only [slot]; omega
    have outside : SPromote.Scope.Outside run.a.frames protectedSlots (run.a.frames+BitVec.ofNat 64 (start+off).toNat) 8 := by
      rw [←numeric]
      apply SPromote.Scope.direct_slot run.a.frames 3238 protectedSlots run.entry.frameNoWrap
        (fun offset member => (protected_bounds offset member).1) (fun offset member => (protected_bounds offset member).2) slot
      simpa only [numeric] using bounds.2.2.2
    intro byte small
    exact outside byte (by omega)

theorem callback_read_common (run : Run 2) (state : FragmentV1Machine.State) (i : Nat) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (typed : Reg16Known run state) (yes : callback i = true) :
    ∀ event ∈ Lower.accesses (Dead.code i) state.machine, event.load = true →
      ∀ byte, byte < event.bytes → commonByte run.a (event.addr+BitVec.ofNat 64 byte) := by
  obtain ⟨load,size,rt,off,start,actual,known⟩ := callback_form i yes
  have bounds := callback_bounds i bound load size rt off start actual known
  have addr := callback_address run state i bound pc typed off start known
  intro event member _loaded byte small
  rw [actual] at member
  have eventEq : event = ⟨load,(Arm64.address state.machine 16 (.offset off)).1,size.bytes⟩ := by
    simpa [Lower.accesses] using member
  subst event
  change byte < size.bytes at small
  rw [addr,BitVec.add_assoc,←BitVec.ofNat_add]
  exact frame_common run ((start+off).toNat+byte) (by omega)

theorem nonframe_scope (run : Run 2) (stores : PublicStoreInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (typed : Reg16Known run state)
    (notFrame : frameStore (Dead.code i) = false) :
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
      SPromote.Scope.Outside run.a.frames protectedSlots address bytes := by
  by_cases yes : callback i = true
  · exact callback_scope run state i bound pc typed yes
  · exact stores state i reached bound pc notFrame (Bool.eq_false_of_ne_true yes)

#print axioms callback_scope
#print axioms callback_read_common
end SDscan.Split.Quote.FramePointer
