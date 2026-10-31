import SDscan.Split.Quote.FramePointer.Access

/-! [inferred] The nine inout-pointer homes store the exact caller frame
addresses. Their contents are asserted only when initialized.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve actual initialized pointer payloads.
-/
namespace SDscan.Split.Quote.FramePointer
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem home_after_frame (run : Run 2) (s t : FragmentV1Machine.State) (h : Home)
    (before : s.initialized (run.a.frames+BitVec.ofNat 64 h.offset) = true →
      s.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 h.offset) 8 = run.a.frames+BitVec.ofNat 64 h.target)
    (frame : ∀ byte, byte < 8 →
      t.machine.mem (run.a.frames+BitVec.ofNat 64 h.offset+BitVec.ofNat 64 byte) = s.machine.mem (run.a.frames+BitVec.ofNat 64 h.offset+BitVec.ofNat 64 byte) ∧
      t.initialized (run.a.frames+BitVec.ofNat 64 h.offset+BitVec.ofNat 64 byte) = s.initialized (run.a.frames+BitVec.ofNat 64 h.offset+BitVec.ofNat 64 byte)) :
    t.initialized (run.a.frames+BitVec.ofNat 64 h.offset) = true →
      t.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 h.offset) 8 = run.a.frames+BitVec.ofNat 64 h.target := by
  intro initialized
  have first : t.initialized (run.a.frames+BitVec.ofNat 64 h.offset) = s.initialized (run.a.frames+BitVec.ofNat 64 h.offset) := by simpa using (frame 0 (by decide)).2
  have known := before (first.symm.trans initialized)
  have equal := Lower.readLE_congr t.machine.mem s.machine.mem (run.a.frames+BitVec.ofNat 64 h.offset) 8 (fun byte small => (frame byte small).1)
  exact equal.trans known

theorem slots_bounds (offset : Nat) (member : offset ∈ slots) : offset%8 = 0 ∧ offset+8 ≤ 25904 := by
  obtain ⟨h,inHomes,rfl⟩ := List.mem_map.mp member
  exact ⟨(home_bounds h inHomes).1,(home_bounds h inHomes).2.1⟩

theorem initial_homes (run : Run 2) : HomesKnown run (sourceInitial run) := by
  intro h member initialized
  have bounds := home_bounds h member
  have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 h.offset) := by
    have nowrap := run.entry.frameNoWrap
    change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
    have address := Lower.add_toNat run.a.frames h.offset (by omega)
    change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 h.offset).toNat ∧
      (run.a.frames+BitVec.ofNat 64 h.offset).toNat < run.a.frames.toNat+25904
    rw [address]
    omega
  have absent := SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract _ inside
  change entryInitialized lexerS3 run.a _ = true at initialized
  rw [absent] at initialized
  contradiction

theorem store_known_home (run : Run 2) (state : FragmentV1Machine.State) (before : HomesKnown run state)
    (frame : state.machine.x 6 = run.a.frames) (h : Home) (member : h ∈ homes)
    (source : state.machine.x 0 = run.a.frames+BitVec.ofNat 64 h.target) :
    HomesKnown run (Word.exec (.memory false .x 0 6 (.offset (BitVec.ofNat 64 h.offset))) state) := by
  intro other otherMember
  by_cases same : h.offset = other.offset
  · have equal := home_unique h other member otherMember same
    subst other
    intro _initialized
    have spilled := SPromote.Ghost.spilled_value state.machine (0 : Fin 31) h.offset
    rw [frame] at spilled
    exact spilled.trans source
  · apply home_after_frame run state _ other (before other otherMember)
    have bounds := home_bounds h member
    have otherBounds := home_bounds other otherMember
    let slot : Fin 3238 := ⟨h.offset/8,by omega⟩
    have numeric : 8*slot.val = h.offset := by dsimp only [slot]; omega
    have outside : SPromote.Scope.Outside run.a.frames [other.offset] (run.a.frames+BitVec.ofNat 64 h.offset) 8 := by
      rw [←numeric]
      apply SPromote.Scope.direct_slot run.a.frames 3238 [other.offset] run.entry.frameNoWrap
        (by
          intro offset mem
          have eq : offset = other.offset := by simpa using mem
          subst offset
          exact otherBounds.1)
        (by
          intro offset mem
          have eq : offset = other.offset := by simpa using mem
          subst offset
          exact otherBounds.2.1) slot
      simpa only [numeric,List.mem_singleton] using same
    intro byte small
    apply home_slot_frame run.a.frames other.offset state _ ?_ byte small
    intro address bytes stored
    have pair : address = state.machine.x 6+BitVec.ofNat 64 h.offset ∧ bytes = 8 := by
      simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,Arm64.Size.bytes] using stored
    obtain ⟨rfl,rfl⟩ := pair
    rw [frame]
    exact outside

end SDscan.Split.Quote.FramePointer
