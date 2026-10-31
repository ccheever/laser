import SDscan.Split.Quote.LinkChecks

/-! [inferred] Interpret the checked LR action for every physical word.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — enumerate semantic link actions without postulating a call summary.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def SavedAction (instruction : Instr) : Prop := ∃ load off,
  instruction = .memory load .x 30 6 (.offset off) ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧
    off.toNat ∈ SPromote.Context.links

theorem link_rest (instruction : Instr)
    (checked : (match linkSlot instruction with
      | some (_,off) => decide (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∈ SPromote.Context.links)
      | none => preserves30 instruction) = true) :
    SavedAction instruction ∨ (preserves30 instruction = true ∧ linkSlot instruction = none) := by
  cases slot : linkSlot instruction with
  | none => exact Or.inr ⟨by simpa only [slot] using checked,rfl⟩
  | some value =>
    obtain ⟨load,off⟩ := value
    have bounds : off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∈ SPromote.Context.links :=
      of_decide_eq_true (by simpa only [slot] using checked)
    exact Or.inl ⟨load,off,linkSlot_form instruction load off slot,bounds⟩

theorem link_actions (i : Nat) (bound : i < 4359) :
    (∃ off, Dead.code i = .branch true off ∧ i+1 ∈ Dead.model.calls) ∨
      SavedAction (Dead.code i) ∨ (preserves30 (Dead.code i) = true ∧ linkSlot (Dead.code i) = none) := by
  have checked := link_point i bound
  unfold linkPointCheck at checked
  generalize actual : Dead.code i = instruction at checked ⊢
  cases instruction
  all_goals first | exact Or.inr (link_rest _ checked) | skip
  case branch link off =>
    cases link with
    | false => exact Or.inr (link_rest _ checked)
    | true => exact Or.inl ⟨off,rfl,List.contains_iff_mem.mp checked⟩

theorem initial_link_state (run : Run 2) : LinkState run (sourceInitial run) := by
  refine ⟨Or.inl ?_,?_⟩
  · rw [run.entry.canonical]
    rfl
  · intro offset member initialized
    have bounds := SPromote.ProtectedMemory.link_bounds offset member
    have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 offset) := by
      have nowrap := run.entry.frameNoWrap
      change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
      change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
        (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.frames.toNat+25904
      rw [Lower.add_toNat _ offset (by omega)]
      omega
    have absent := SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract _ inside
    change entryInitialized lexerS3 run.a _ = true at initialized
    rw [absent] at initialized
    contradiction

theorem LinkState.after_outside (run : Run 2) (state : FragmentV1Machine.State)
    (before : LinkState run state) (instruction : Instr)
    (link : ReturnOrigin run ((Word.exec instruction state).machine.x 30))
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes) :
    LinkState run (Word.exec instruction state) := by
  refine ⟨link,?_⟩
  apply STune.Split.Control.link_words_frame _ _ state state _ _ before.words
  · intro offset member byte bound
    exact STune.Split.Control.link_slot_frame _ state instruction outside offset member byte bound
  · intro offset member byte bound
    exact (STune.Split.Control.link_slot_frame _ state instruction outside offset member byte bound).1

end SDscan.Split.Quote
