import SDscan.Split.Quote.RootEnd.Theorem

/-! [inferred] Private LexState callbacks also avoid the live root-end home;
only public-buffer writes remain in the combined memory premise.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — separate genuine inout writes from protected saved state.
-/
namespace SDscan.Split.Quote.RootEnd
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def callbackCheck (i : Nat) : Bool := match Dead.code i,FramePointer.frame16 i with
  | .memory _ _ _ base (.offset off),some start => if base == 16 then decide ((start+off).toNat ≠ 0x4aa0) else true
  | _,_ => true

theorem callbacks_checked : (List.range 4359).all callbackCheck = true := by decide +kernel

theorem callback_scope (run : Run 2) (state : FragmentV1Machine.State) (i : Nat) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (typed : FramePointer.Reg16Known run state)
    (yes : FramePointer.callback i = true) :
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
      SPromote.Scope.Outside run.a.frames [0x4aa0] address bytes := by
  obtain ⟨load,size,rt,off,start,actual,known⟩ := FramePointer.callback_form i yes
  have bounds := FramePointer.callback_bounds i bound load size rt off start actual known
  have check := List.all_eq_true.mp callbacks_checked i (List.mem_range.mpr bound)
  rw [callbackCheck,actual,known] at check
  have different : (start+off).toNat ≠ 0x4aa0 := of_decide_eq_true (by simpa only [show ((16 : Reg) == 16) = true from rfl,ite_true] using check)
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
    have outside : SPromote.Scope.Outside run.a.frames [0x4aa0] (run.a.frames+BitVec.ofNat 64 (start+off).toNat) 8 := by
      rw [←numeric]
      apply SPromote.Scope.direct_slot run.a.frames 3238 [0x4aa0] run.entry.frameNoWrap
        (by
          intro offset mem
          have same : offset = 0x4aa0 := by simpa using mem
          omega)
        (by
          intro offset mem
          have same : offset = 0x4aa0 := by simpa using mem
          omega) slot
      simpa only [numeric,List.mem_singleton] using different
    intro byte small
    exact outside byte (by omega)

def PublicStoreInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  frameStore (Dead.code i) = false → FramePointer.callback i = false →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames (FramePointer.protectedSlots++[0x4aa0]) address bytes

theorem base_stores (run : Run 2) (stores : PublicStoreInvariant run) : FramePointer.PublicStoreInvariant run := by
  intro state i reached bound pc direct callback address bytes stored
  exact scope_mono _ (FramePointer.protectedSlots++[0x4aa0]) FramePointer.protectedSlots _ _
    (stores state i reached bound pc direct callback address bytes stored)
    (by intro offset member; exact List.mem_append_left _ member)

theorem root_stores (run : Run 2) (stores : PublicStoreInvariant run) : StoreInvariant run := by
  intro state i reached bound pc direct
  by_cases yes : FramePointer.callback i = true
  · exact callback_scope run state i bound pc (FramePointer.source_context run (base_stores run stores) state reached).reg16 yes
  · intro address bytes stored
    exact scope_mono _ (FramePointer.protectedSlots++[0x4aa0]) [0x4aa0] _ _
      (stores state i reached bound pc direct (Bool.eq_false_of_ne_true yes) address bytes stored)
      (by intro offset member; exact List.mem_append_right _ member)

theorem quoteRow_of_public_and_trim (reads : ∀ run : Run 2, FramePointer.PublicReadInvariant run)
    (stores : ∀ run : Run 2, PublicStoreInvariant run) (trimmed : ∀ run : Run 2, TrimResultInvariant run) : QuoteRow :=
  quoteRow_of_trim_result reads (fun run => base_stores run (stores run)) (fun run => root_stores run (stores run)) trimmed

#print axioms quoteRow_of_public_and_trim
end SDscan.Split.Quote.RootEnd
