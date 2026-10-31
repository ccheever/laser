import SDscan.Split.Line.Empty.BaselineFrame

-- @ref LLP 0002.003#34-producers — track the exact external return through the corridor, where no call creates an internal LR.
namespace SDscan.Split.Line.Empty
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def HostWords (run : Run 3) (source : FragmentV1Machine.State) : Prop :=
  STune.Split.Control.LinkWords run.a.frames (fun left _ => left = run.target.entry.machine.x 30) source source
structure Host (run : Run 3) (source : FragmentV1Machine.State) : Prop where
  register : source.machine.x 30 = run.target.entry.machine.x 30
  words : HostWords run source

theorem initial_host (run : Run 3) : Host run (Reference.state 3 run.a run.target) := by
  refine ⟨?_,?_⟩
  · rw [run.entry.canonical]; rfl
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

theorem words_frame (run : Run 3) (instruction : Instr) (source : FragmentV1Machine.State)
    (words : HostWords run source) (outside : LinkOutside run instruction source.machine) :
    HostWords run (Word.exec instruction source) := by
  apply STune.Split.Control.link_words_frame run.a.frames
    (fun left _ => left = run.target.entry.machine.x 30)
    source source (Word.exec instruction source) (Word.exec instruction source) words
  · exact STune.Split.Control.link_slot_frame run.a.frames source instruction outside
  · intro offset member byte bound
    exact (STune.Split.Control.link_slot_frame run.a.frames source instruction outside offset member byte bound).1

theorem host_step (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (inside : corridor (sourceIndex run source)) (held : Host run source)
    (outside : isLinkSpill instruction = false → LinkOutside run instruction source.machine) :
    Host run (Word.exec instruction source) := by
  have current := history.position
  have eligible := (source_context _ current.1 instruction current.2.1).1
  have noCall := (corridor_facts _ inside instruction current.2.1).2.1
  have form := link_form instruction (source_link_class _ current.1 instruction current.2.1)
  cases form with
  | call off => contradiction
  | slot load slot member =>
    cases load with
    | false =>
      exact ⟨held.register,STune.Split.Control.link_words_store run.a.frames
        (fun left _ => left = run.target.entry.machine.x 30) source source slot
        history.facts.base history.facts.base run.entry.frameNoWrap held.words held.register⟩
    | true =>
      refine ⟨?_,words_frame run _ source held.words (link_no_stores run _ source.machine rfl)⟩
      let event : Lower.Access := ⟨true,source.machine.x 6+BitVec.ofNat 64 (8*slot.val),8⟩
      have permission := history.safe.1 event (by change event ∈ [event]; simp)
      obtain ⟨_nowrap,region,_member,_regionWrap,_lower,_upper,initialized⟩ := permission
      change ∀ byte, byte < 8 → source.initialized
        (source.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true at initialized
      have first : source.initialized (run.a.frames+BitVec.ofNat 64 (8*slot.val)) = true := by
        simpa [history.facts.base] using initialized 0 (by decide)
      have origin := held.words (8*slot.val) member first
      change (Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine).x 30 = _
      rw [link_reload_value,history.facts.base]
      exact origin
  | frame _ absent ordinary =>
    refine ⟨?_,words_frame run instruction source held.words (outside ordinary)⟩
    change (Arm64.exec instruction source.machine).x 30 = _
    rw [effects_frame instruction eligible source.machine 30 absent]
    exact held.register

theorem Host.returns {run trace instruction rest source} (held : Host run source)
    (history : History run trace (instruction::rest) source) : ReturnsAt run instruction source.machine := by
  intro rn returned actual
  have current := history.position
  have register := source_return_register _ current.1 instruction current.2.1
  rw [actual] at register
  have same : rn = 30 := of_decide_eq_true register
  subst rn
  exact Or.inl (by simpa +decide [State.readX] using held.register)

#print axioms host_step
end SDscan.Split.Line.Empty
