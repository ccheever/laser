import SDscan.Split.InlineIdent.Replay.Continue
import SDscan.Split.InlineIdent.Origins.ChildMember

/-! [inferred] One actual predecessor prefix advances the checked origin interpreter.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — store provenance is recovered from this same prefix.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_replay_next (old : SShape.Run) (head : List Instr) (instruction next : Instr) (rest : List Instr)
    (split : old.shaped = head++instruction::next::rest)
    (replay : Nat) (helper : (replayRow replay).index ≠ 1832) (inlineSite : (replayRow replay).index ≠ 3360)
    (before : OriginReplayBoundary old replay (Word.execute head old.target)) :
    ∃ nextReplay, nextReplay ∈ (replayRow replay).next ∧
      OriginReplayBoundary old nextReplay (Word.execute (head++[instruction]) old.target) := by
  obtain ⟨number,facts,bound,atNode,holds,mapped,pc,contextBound⟩ := before
  have correspondence := origin_replay_facts number replay bound mapped
  let current := Word.execute head old.target
  have node := origin_node_facts number bound facts atNode
  have located := (SShape.Split.Control.proof old).1
  rw [split,Word.located_append] at located
  have entryBase : current.entry.input.imageBase = old.a.imageBase := by
    dsimp only [current]
    rw [Word.execute_entry,old.entry.canonical]
    rfl
  have actual := origin_shaped_current old.a current instruction entryBase (originRow number).index node.indexBound pc located.2.1
  subst instruction
  have base := origin_prefix_base old head (SShape.Certificate.target (originRow number).index::next::rest) split
  have nowrap : old.a.frames.toNat+25904 ≤ 2^64 := old.entry.frameNoWrap
  have small : old.a.n+64 < 2^64 := by
    have maximum : old.a.n ≤ 16777214 := old.contract.1
    omega
  have classified : ∀ size rt rn mode,
      SShape.Certificate.target (originRow number).index = .memory false size rt rn mode → rn ≠ 6 →
      FrameClass old.a.frames (Arm64.address current.machine rn mode).1 size.bytes := by
    intro size rt rn mode actual nonframe
    have form := origin_memory_form (originRow number).index node.indexBound
    rw [actual] at form
    have other : rn ≠ 6#5 := nonframe
    have ordinary : rt.toNat ≠ 30 := by
      have first := (Bool.and_eq_true_iff.mp form).1
      simpa only [beq_eq_false_iff_ne.mpr nonframe,↓reduceIte,Bool.false_eq_true,ite_false,decide_eq_true_eq] using first
    have nonframeNat : rn.toNat ≠ 6 := by
      intro same
      apply nonframe
      apply BitVec.eq_of_toNat_eq
      exact same
    exact shaped_store_class old head (next::rest) size rt rn mode ordinary nonframeNat
      (by simpa only [actual] using split)
  have afterHolds := origin_step_holds old.a (old.target.machine.x 30) number facts atNode bound current holds
    base nowrap small pc classified
  obtain ⟨nextIndex,nextBound,_nextWord,nextPC⟩ := located.2.2.1
  rw [SShape.DecodeFacts.instruction_count] at nextBound
  have nextPosition : (Word.exec (SShape.Certificate.target (originRow number).index) current).machine.pc =
      old.a.imageBase+BitVec.ofNat 64 (4*nextIndex) := by
    change (Word.exec (SShape.Certificate.target (originRow number).index) current).machine.pc =
      current.entry.input.imageBase+BitVec.ofNat 64 (4*nextIndex) at nextPC
    rw [entryBase] at nextPC
    exact nextPC
  obtain ⟨nextContext,choice⟩ := origin_actual_choice old.a (old.target.machine.x 30) number facts node current holds pc contextBound
    nextIndex nextBound nextPosition (origin_shaped_outside old nextIndex nextBound)
  obtain ⟨child,nextFacts,childMember,childBound,atChild,childHolds,childContext,childIndex⟩ :=
    origin_child_member_holds old.a (old.target.machine.x 30) number facts node current afterHolds nextContext nextIndex choice
  have nextContextBound := origin_context_bound (originRow number).context (originRow number).index
    (SShape.Certificate.target (originRow number).index) nextContext nextIndex contextBound node.indexBound
    (List.mem_of_getElem? choice)
  obtain ⟨nextReplay,nextMapped,replayMember⟩ := correspondence.children
    (by rw [←correspondence.index]; exact helper) (by rw [←correspondence.index]; exact inlineSite) child childMember
  have result : OriginReplayBoundary old nextReplay
      (Word.exec (SShape.Certificate.target (originRow number).index) current) := by
    refine ⟨child,nextFacts,childBound,atChild,childHolds,nextMapped,?_,?_⟩
    · rw [childIndex]
      exact nextPosition
    · rw [childContext]
      exact nextContextBound
  refine ⟨nextReplay,replayMember,?_⟩
  simpa only [Word.execute_append,Word.execute,current] using result

#print axioms origin_replay_next
end SDscan.Split.InlineIdent
