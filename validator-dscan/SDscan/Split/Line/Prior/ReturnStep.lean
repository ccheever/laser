import SDscan.Split.Line.Prior.ReturnMeaning

-- @ref LLP 0002.003#34-producers — prove each LR spill/reload/BL step in the actual pinned ISA.
namespace SDscan.Split.Line.Prior.Returns
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem words_store (run : Run 3) (source : FragmentV1Machine.State) (slot : Fin 3238)
    (base : source.machine.x 6 = run.a.frames) (words : Words run source)
    (value : Known run (home (8*slot.val)) (source.machine.x 30)) :
    Words run (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source) := by
  intro offset member initialized
  by_cases hit : offset = 8*slot.val
  · rw [hit]
    change Known run (home (8*slot.val))
      ((Arm64.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine).mem.readLE _ 8)
    rw [root_home_store run.a source.machine 30 (BitVec.ofNat 64 (8*slot.val)) base]
    exact value
  · have frame := STune.Split.Control.link_store_other run.a.frames source slot base run.entry.frameNoWrap offset member hit
    have first : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized
        (run.a.frames+BitVec.ofNat 64 offset) = source.initialized (run.a.frames+BitVec.ofNat 64 offset) := by
      simpa only [BitVec.add_zero] using (frame 0 (by decide)).2
    have before := words offset member (first.symm.trans initialized)
    have memory : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem.readLE
        (run.a.frames+BitVec.ofNat 64 offset) 8 = source.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 := by
      apply read_equal
      intro byte small
      exact (frame byte small).1
    rw [memory]
    exact before

theorem step (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (j : Nat) (edge : j ∈ outgoing (sourceIndex run source) instruction)
    (held : At run (sourceIndex run source) source)
    (outside : isLinkSpill instruction = false → LinkOutside run instruction source.machine) :
    At run j (Word.exec instruction source) := by
  have position := history.position
  have eligible := (source_context _ position.1 instruction position.2.1).1
  have form := link_form instruction (source_link_class _ position.1 instruction position.2.1)
  have carry := carried _ j position.1 instruction position.2.1 edge held.register.nonzero
  cases form with
  | call off =>
    refine ⟨?_,words_frame run _ source held.words (link_no_stores run _ source.machine rfl)⟩
    have register : (Word.exec (.branch true off) source).machine.x 30 = source.machine.pc+4 := by
      simp +decide [Word.exec,Arm64.exec,State.writeX]
    rw [register,next_pc _ run.a.imageBase source.machine position.2.2]
    exact known_subset run _ _ _ (known_call run _ (call_member _ position.1 off position.2.1)) carry
  | slot load slot member =>
    cases load with
    | false =>
      refine ⟨known_subset run _ _ _ held.register carry,?_⟩
      apply words_store run source slot history.facts.base held.words
      apply known_subset run _ _ _ held.register
      have inclusion := stored _ position.1 (BitVec.ofNat 64 (8*slot.val)) position.2.1 held.register.nonzero
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by have := slot.isLt; omega : 8*slot.val < 2^64)] using inclusion
    | true =>
      refine ⟨?_,words_frame run _ source held.words (link_no_stores run _ source.machine rfl)⟩
      let event : Lower.Access := ⟨true,source.machine.x 6+BitVec.ofNat 64 (8*slot.val),8⟩
      have permission := history.safe.1 event (by change event ∈ [event]; simp)
      obtain ⟨_nowrap,region,_member,_regionWrap,_lower,_upper,initialized⟩ := permission
      change ∀ byte, byte < 8 → source.initialized
        (source.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true at initialized
      have first : source.initialized (run.a.frames+BitVec.ofNat 64 (8*slot.val)) = true := by
        simpa [history.facts.base] using initialized 0 (by decide)
      have known := held.words (8*slot.val) member first
      change Known run (row j) ((Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine).x 30)
      rw [link_reload_value,history.facts.base]
      apply known_subset run _ _ _ known
      simpa +decide [post,home,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by have := slot.isLt; omega : 8*slot.val < 2^64)] using carry
  | frame _ absent ordinary =>
    refine ⟨?_,words_frame run instruction source held.words (outside ordinary)⟩
    change Known run (row j) ((Arm64.exec instruction source.machine).x 30)
    rw [effects_frame instruction eligible source.machine 30 absent]
    apply known_subset run _ _ _ held.register
    have postSame : post data.homes (row (sourceIndex run source)) (sourceIndex run source) instruction = row (sourceIndex run source) := by
      unfold post
      split <;> simp_all +decide [effects,gpKey]
    simpa only [postSame] using carry

#print axioms step
end SDscan.Split.Line.Prior.Returns
