import SDscan.Split.Line.LinkState
import SDscan.Split.Line.LinkChecks

-- @ref LLP 0002.003#34-producers — track real saved-return origins through BL, spill, reload and framed instructions.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem call_member (index : Nat) (bound : index < 4423) (off : Addr)
    (actual : codeAt index = some (.branch true off)) : index ∈ demandData.calls := by
  have checked := demand_checked index bound
  simp only [demandCheck,actual,Bool.and_eq_true] at checked
  exact List.contains_iff_mem.mp checked.2.2

theorem links_step (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (state : FragmentV1Machine.State) (history : History run trace (instruction::rest) state)
    (held : Links run state)
    (outside : isLinkSpill instruction = false → LinkOutside run instruction state.machine) :
    Links run (Word.exec instruction state) := by
  have current := history.position
  have eligible := (source_context _ current.1 instruction current.2.1).1
  have form := link_form instruction (source_link_class _ current.1 instruction current.2.1)
  cases form with
  | call off =>
    refine ⟨?_,link_words_frame run _ state held.words (link_no_stores run _ state.machine rfl)⟩
    have register : (Word.exec (.branch true off) state).machine.x 30 = state.machine.pc+4 := by
      simp +decide [Word.exec,Arm64.exec,Arm64.State.writeX]
    rw [register]
    exact Or.inr ⟨sourceIndex run state,call_member _ current.1 off current.2.1,next_pc _ run.a.imageBase state.machine current.2.2⟩
  | slot load slot member =>
    cases load with
    | false =>
      refine ⟨held.register,?_⟩
      exact STune.Split.Control.link_words_store run.a.frames
        (fun left _ => ReturnOrigin run.a.imageBase (run.target.entry.machine.x 30) left)
        state state slot history.facts.base history.facts.base run.entry.frameNoWrap held.words held.register
    | true =>
      refine ⟨?_,link_words_frame run _ state held.words (link_no_stores run _ state.machine rfl)⟩
      let event : Lower.Access := ⟨true,state.machine.x 6+BitVec.ofNat 64 (8*slot.val),8⟩
      have permission := history.safe.1 event (by change event ∈ [event]; simp)
      obtain ⟨_nowrap,region,_member,_regionWrap,_lower,_upper,initialized⟩ := permission
      change ∀ byte, byte < 8 → state.initialized
        (state.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true at initialized
      have first : state.initialized (run.a.frames+BitVec.ofNat 64 (8*slot.val)) = true := by
        simpa [history.facts.base] using initialized 0 (by decide)
      have origin := held.words (8*slot.val) member first
      change ReturnOrigin run.a.imageBase (run.target.entry.machine.x 30)
        ((Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state.machine).x 30)
      rw [link_reload_value,history.facts.base]
      exact origin
  | frame _ absent ordinary =>
    refine ⟨?_,link_words_frame run instruction state held.words (outside ordinary)⟩
    change ReturnOrigin run.a.imageBase (run.target.entry.machine.x 30) ((Arm64.exec instruction state.machine).x 30)
    rw [effects_frame instruction eligible state.machine 30 absent]
    exact held.register

#print axioms links_step
end SDscan.Split.Line
