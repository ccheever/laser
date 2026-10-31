import SDscan.Split.Line.LinkProtocol
import SDscan.Split.Line.SourceFlow
import SDscan.Split.Line.ContextEffects

/-! [inferred] Initialized saved LR words carry call-site or external
return origins. Caller-private bytes are initially uninitialized.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — justify actual return loads using initialized saved-link words.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def LinkWords (run : Run 3) (state : FragmentV1Machine.State) : Prop :=
  STune.Split.Control.LinkWords run.a.frames
    (fun left _ => ReturnOrigin run.a.imageBase (run.target.entry.machine.x 30) left) state state

structure Links (run : Run 3) (state : FragmentV1Machine.State) : Prop where
  register : ReturnOrigin run.a.imageBase (run.target.entry.machine.x 30) (state.machine.x 30)
  words : LinkWords run state

theorem initial_links (run : Run 3) : Links run (Reference.state 3 run.a run.target) := by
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
      rw [Lower.add_toNat run.a.frames offset (by omega)]
      omega
    have absent := SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract _ inside
    change entryInitialized lexerS3 run.a _ = true at initialized
    rw [absent] at initialized
    contradiction

def LinkOutside (run : Run 3) (instruction : Instr) (state : Arm64.State) : Prop :=
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state →
    SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes

theorem link_words_frame (run : Run 3) (instruction : Instr) (state : FragmentV1Machine.State)
    (words : LinkWords run state) (outside : LinkOutside run instruction state.machine) :
    LinkWords run (Word.exec instruction state) := by
  apply STune.Split.Control.link_words_frame run.a.frames
    (fun left _ => ReturnOrigin run.a.imageBase (run.target.entry.machine.x 30) left)
    state state (Word.exec instruction state) (Word.exec instruction state) words
  · exact STune.Split.Control.link_slot_frame run.a.frames state instruction outside
  · intro offset member byte bound
    exact (STune.Split.Control.link_slot_frame run.a.frames state instruction outside offset member byte bound).1

theorem link_no_stores (run : Run 3) (instruction : Instr) (state : Arm64.State)
    (none : Arm64.Conformance.stores instruction state = []) : LinkOutside run instruction state := by
  intro address bytes member
  rw [none] at member
  contradiction

theorem link_reload_value (state : Arm64.State) (slot : Fin 3238) :
    (Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state).x 30 =
      state.mem.readLE (state.x 6+BitVec.ofNat 64 (8*slot.val)) 8 := by
  rw [show (6 : Reg) = Recipe.reg 6 from rfl,show (30 : Reg) = Recipe.reg 30 from rfl,
    Recipe.load_offset state .x 30 6 _ (by decide)]
  simp only [Arm64.Size.bytes,BitVec.setWidth_eq,Recipe.write_reg_same]

#print axioms initial_links
#print axioms link_words_frame
end SDscan.Split.Line
