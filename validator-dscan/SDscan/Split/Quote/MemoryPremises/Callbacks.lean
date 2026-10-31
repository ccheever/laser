import SDscan.Split.Quote.MemoryPremises.Data

/-! [inferred] All real LexState callback stores avoid the numeric homes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge private inout stores before exposing public memory provenance.
-/
namespace SDscan.Split.Quote.MemoryPremises
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem callback_scope (run : Run 2) (state : FragmentV1Machine.State) (i : Nat) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (typed : FramePointer.Reg16Known run state)
    (yes : FramePointer.callback i = true) :
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
      SPromote.Scope.Outside run.a.frames extraHomes address bytes := by
  obtain ⟨load,size,rt,off,start,actual,known⟩ := FramePointer.callback_form i yes
  have bounds := FramePointer.callback_bounds i bound load size rt off start actual known
  have check := List.all_eq_true.mp callbacks_checked i (List.mem_range.mpr bound)
  rw [callbackCheck,actual,known] at check
  have different : (start+off).toNat ∉ extraHomes := of_decide_eq_true (by simpa only [show ((16 : Reg) == 16) = true from rfl,ite_true] using check)
  have addr := FramePointer.callback_address run state i bound pc typed off start known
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
    have outside : SPromote.Scope.Outside run.a.frames extraHomes (run.a.frames+BitVec.ofNat 64 (start+off).toNat) 8 := by
      rw [←numeric]
      apply SPromote.Scope.direct_slot run.a.frames 3238 extraHomes run.entry.frameNoWrap
        (fun offset member => (extra_bounds offset member).1)
        (fun offset member => (extra_bounds offset member).2) slot
      simpa only [numeric] using different
    intro byte small
    exact outside byte (by omega)

theorem base_stores (run : Run 2) (stores : Stores run) : RootEnd.PublicStoreInvariant run := by
  intro state i reached bound pc direct callback address bytes stored
  exact scope_mono _ protectedHomes (FramePointer.protectedSlots++[0x4aa0]) _ _
    (stores state i reached bound pc direct callback address bytes stored)
    (by intro offset member; exact List.mem_append_left _ member)

theorem extra_stores (run : Run 2) (stores : Stores run) : HomeStoreInvariant run extraHomes := by
  intro state i reached bound pc direct
  by_cases yes : FramePointer.callback i = true
  · exact callback_scope run state i bound pc
      (FramePointer.source_context run (RootEnd.base_stores run (base_stores run stores)) state reached).reg16 yes
  · intro address bytes stored
    exact scope_mono _ protectedHomes extraHomes _ _
      (stores state i reached bound pc direct (Bool.eq_false_of_ne_true yes) address bytes stored)
      (by intro offset member; exact List.mem_append_right _ member)

theorem length_stores (run : Run 2) (stores : Stores run) : SourceN.StoreInvariant run := by
  intro state i reached bound pc direct address bytes stored
  exact scope_mono _ extraHomes [0x4a00] _ _ (extra_stores run stores state i reached bound pc direct address bytes stored)
    (by intro offset member; exact List.mem_append_left _ member)

theorem trim_stores (run : Run 2) (stores : Stores run) : HomeStoreInvariant run Trim.numericHomes := by
  intro state i reached bound pc direct address bytes stored
  exact scope_mono _ extraHomes Trim.numericHomes _ _ (extra_stores run stores state i reached bound pc direct address bytes stored)
    (by intro offset member; exact List.mem_append_right _ member)

end SDscan.Split.Quote.MemoryPremises
