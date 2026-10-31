import SDscan.Split.Quote.SourceHomeFrame

/-! [inferred] Source descriptor homes have their canonical payload whenever
initialized. The defining stores write real x0 values, and other words frame
both bytes and initialization.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prove canonical source descriptor contents.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def SourceWord (run : Run 2) (state : FragmentV1Machine.State) (home : Nat) : Prop :=
  state.initialized (run.a.frames+BitVec.ofNat 64 home) = true →
    state.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 home) 8 = run.a.source

def TypedSourceHomes (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ home ∈ sourceHomes, SourceWord run state home

theorem SourceWord.after_frame (run : Run 2) (s t : FragmentV1Machine.State) (home : Nat)
    (before : SourceWord run s home)
    (frame : ∀ byte, byte < 8 →
      t.machine.mem (run.a.frames+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) = s.machine.mem (run.a.frames+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) ∧
      t.initialized (run.a.frames+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) = s.initialized (run.a.frames+BitVec.ofNat 64 home+BitVec.ofNat 64 byte)) :
    SourceWord run t home := by
  intro initialized
  have first : t.initialized (run.a.frames+BitVec.ofNat 64 home) = s.initialized (run.a.frames+BitVec.ofNat 64 home) := by simpa using (frame 0 (by decide)).2
  have known := before (first.symm.trans initialized)
  have equal := Lower.readLE_congr t.machine.mem s.machine.mem (run.a.frames+BitVec.ofNat 64 home) 8 (fun byte small => (frame byte small).1)
  exact equal.trans known

theorem initial_source_homes (run : Run 2) : TypedSourceHomes run (sourceInitial run) := by
  intro home member initialized
  have bounds := source_home_bounds home member
  have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 home) := by
    have nowrap := run.entry.frameNoWrap
    change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
    have address := Lower.add_toNat run.a.frames home (by omega)
    change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 home).toNat ∧
      (run.a.frames+BitVec.ofNat 64 home).toNat < run.a.frames.toNat+25904
    rw [address]
    omega
  have absent := SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract _ inside
  change entryInitialized lexerS3 run.a _ = true at initialized
  rw [absent] at initialized
  contradiction

theorem source_homes_store (run : Run 2) (state : FragmentV1Machine.State) (before : TypedSourceHomes run state)
    (frame : state.machine.x 6 = run.a.frames) (source : state.machine.x 0 = run.a.source)
    (home : Nat) (member : home ∈ sourceHomes) :
    TypedSourceHomes run (Word.exec (.memory false .x 0 6 (.offset (BitVec.ofNat 64 home))) state) := by
  intro other otherMember
  by_cases same : other = home
  · subst other
    intro _initialized
    have spilled := SPromote.Ghost.spilled_value state.machine (0 : Fin 31) home
    rw [frame] at spilled
    exact spilled.trans source
  · apply (before other otherMember).after_frame run state _ other
    have bounds := source_home_bounds home member
    have otherBounds := source_home_bounds other otherMember
    let slot : Fin 3238 := ⟨home/8,by omega⟩
    have numeric : 8*slot.val = home := by dsimp only [slot]; omega
    have outside : SPromote.Scope.Outside run.a.frames [other] (run.a.frames+BitVec.ofNat 64 home) 8 := by
      rw [←numeric]
      apply SPromote.Scope.direct_slot run.a.frames 3238 [other] run.entry.frameNoWrap
        (by
          intro offset mem
          have eq : offset = other := by simpa using mem
          subst offset
          exact otherBounds.1)
        (by
          intro offset mem
          have eq : offset = other := by simpa using mem
          subst offset
          exact otherBounds.2) slot
      simpa only [numeric,List.mem_singleton] using Ne.symm same
    intro byte small
    apply home_slot_frame run.a.frames other state _ ?_ byte small
    intro address bytes stored
    have pair : address = state.machine.x 6+BitVec.ofNat 64 home ∧ bytes = 8 := by
      simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,Arm64.Size.bytes] using stored
    obtain ⟨rfl,rfl⟩ := pair
    rw [frame]
    exact outside

end SDscan.Split.Quote
