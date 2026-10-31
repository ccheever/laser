import SDscan.Split.Quote.ReadyChecks
import SDscan.Split.Quote.LinkSaved

/-! [inferred] Saved return pointers carry the initialization required at
their own continuations. Initialization is monotone through every actual
instruction, including nested calls.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain continuation-specific initialization in real saved links.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def ReturnCap (run : Run 2) (initialized : Addr → Bool) (value : Addr) : Prop :=
  value = run.target.entry.machine.x 30 ∨ ∃ next ∈ Dead.model.calls,
    value = run.a.imageBase+BitVec.ofNat 64 (4*next) ∧
      (readyAt next = true → initialized (run.a.frames+0x49f0) = true)

structure ReadyLinks (run : Run 2) (state : FragmentV1Machine.State) : Prop where
  link : ReturnCap run state.initialized (state.machine.x 30)
  words : STune.Split.Control.LinkWords run.a.frames (fun value _ => ReturnCap run state.initialized value) state state

theorem initialized_step (instruction : Instr) (state : FragmentV1Machine.State) (address : Addr)
    (before : state.initialized address = true) : (Word.exec instruction state).initialized address = true :=
  initialized_mono [instruction] state address before

theorem ReturnCap.mono (run : Run 2) (left right : Addr → Bool) (value : Addr)
    (before : ReturnCap run left value) (monotone : ∀ address, left address = true → right address = true) : ReturnCap run right value := by
  rcases before with host | ⟨next,member,atPC,ready⟩
  · exact Or.inl host
  · exact Or.inr ⟨next,member,atPC,fun needed => monotone _ (ready needed)⟩

theorem words_mono (run : Run 2) (left right : Addr → Bool) (s t : FragmentV1Machine.State)
    (before : STune.Split.Control.LinkWords run.a.frames (fun value _ => ReturnCap run left value) s t)
    (monotone : ∀ address, left address = true → right address = true) :
    STune.Split.Control.LinkWords run.a.frames (fun value _ => ReturnCap run right value) s t := by
  intro offset member initialized
  exact (before offset member initialized).mono run left right _ monotone

theorem initial_ready_links (run : Run 2) : ReadyLinks run (sourceInitial run) := by
  refine ⟨Or.inl ?_,?_⟩
  · rw [run.entry.canonical]; rfl
  · intro offset member initialized
    have bounds := SPromote.ProtectedMemory.link_bounds offset member
    have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 offset) := by
      have nowrap := run.entry.frameNoWrap
      change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
      have address := Lower.add_toNat run.a.frames offset (by omega)
      change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
        (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.frames.toNat+25904
      rw [address]
      omega
    have absent := SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract _ inside
    change entryInitialized lexerS3 run.a _ = true at initialized
    rw [absent] at initialized
    contradiction

theorem ReadyLinks.after_outside (run : Run 2) (state : FragmentV1Machine.State) (before : ReadyLinks run state)
    (instruction : Instr) (link : ReturnCap run (Word.exec instruction state).initialized ((Word.exec instruction state).machine.x 30))
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes) : ReadyLinks run (Word.exec instruction state) := by
  have words : STune.Split.Control.LinkWords run.a.frames (fun value _ => ReturnCap run state.initialized value)
      (Word.exec instruction state) (Word.exec instruction state) := by
    apply STune.Split.Control.link_words_frame _ _ state state _ _ before.words
    · intro offset member byte bound
      exact STune.Split.Control.link_slot_frame _ state instruction outside offset member byte bound
    · intro offset member byte bound
      exact (STune.Split.Control.link_slot_frame _ state instruction outside offset member byte bound).1
  exact ⟨link,words_mono run _ _ _ _ words (initialized_step instruction state)⟩

theorem ReadyLinks.saved_store (run : Run 2) (state : FragmentV1Machine.State) (before : ReadyLinks run state)
    (frame : state.machine.x 6 = run.a.frames) (off : Addr) (alignment : off.toNat%8 = 0) (bound : off.toNat+8 ≤ 25904) :
    ReadyLinks run (Word.exec (.memory false .x 30 6 (.offset off)) state) := by
  let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
  have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
  have encoding : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have words := STune.Split.Control.link_words_store run.a.frames (fun value _ => ReturnCap run state.initialized value)
    state state slot frame frame run.entry.frameNoWrap before.words before.link
  rw [encoding] at words
  exact ⟨before.link.mono run _ _ _ (initialized_step _ state),words_mono run _ _ _ _ words (initialized_step _ state)⟩

theorem ReadyLinks.saved_load (run : Run 2) (state : FragmentV1Machine.State) (before : ReadyLinks run state)
    (frame : state.machine.x 6 = run.a.frames) (off : Addr) (member : off.toNat ∈ SPromote.Context.links)
    (safe : Word.Safe [.memory true .x 30 6 (.offset off)] state) :
    ReturnCap run state.initialized ((Word.exec (.memory true .x 30 6 (.offset off)) state).machine.x 30) := by
  have permission := safe.1 ⟨true,state.machine.x 6+off,8⟩ (by simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
  obtain ⟨_nowrap,_region,_found,_regionNoWrap,_start,_end,initialized⟩ := permission
  have first : state.initialized (state.machine.x 6+off) = true := by
    simpa only [BitVec.add_zero] using initialized 0 (by change (0 : Nat) < 8; decide)
  rw [frame] at first
  have encoded : BitVec.ofNat 64 off.toNat = off := by rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have known := before.words off.toNat member (by rw [encoded]; exact first)
  change ReturnCap run state.initialized ((Arm64.exec (.memory true .x 30 6 (.offset off)) state.machine).x 30)
  rw [SShape.Split.Control.saved_load_value state.machine run.a.frames frame off]
  simpa only [encoded] using known

end SDscan.Split.Quote
