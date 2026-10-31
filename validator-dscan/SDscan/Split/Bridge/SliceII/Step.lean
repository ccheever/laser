import SDscan.Split.Bridge.SliceII.Incoming
import SDscan.Split.Bridge.Slices

/-! [inferred] Consume the actual scalar wrapper and restore the frozen
identifier invariant at its contextual join, retaining every emitted policy.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — one macro step must restore the shared relation and positive source progress.
-/
namespace SDscan.Split.Bridge.SliceII
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem replay_policy (a : EntryInput) (slots : List Nat) (code : List Instr)
    (s : FragmentV1Machine.State) (safe : Word.Safe code s)
    (reserved : ∀ instruction ∈ code, ReservedInstruction instruction)
    (footprints : PolicyPath (Footprint a slots) code s) :
    PolicyPath (ReplayPolicy a slots) code s := by
  induction code generalizing s with
  | nil => trivial
  | cons instruction rest ih =>
    exact ⟨⟨safe.1,reserved instruction (List.mem_cons_self ..),footprints.1⟩,
      ih (Word.exec instruction s) safe.2
        (fun next member => reserved next (List.mem_cons_of_mem instruction member)) footprints.2⟩

theorem encoded_append (image : Image) (policy : Instr → FragmentV1Machine.State → Prop)
    (left right : List Instr) (s : FragmentV1Machine.State)
    (first : EncodedPath image policy left s)
    (last : EncodedPath image policy right (Word.execute left s)) :
    EncodedPath image policy (left++right) s := by
  exact ⟨(Word.decodes_append ..).mpr ⟨first.decoded,last.decoded⟩,
    (Word.inCode_append ..).mpr ⟨first.inCode,last.inCode⟩,
    (policyPath_append ..).mpr ⟨first.holds,last.holds⟩⟩

theorem boundary_inline_number (old : SShape.Run) (head : List Instr) (number : Nat)
    (boundary : OriginReplayBoundary old number (Word.execute head old.target))
    (pc : (Word.execute head old.target).machine.pc = old.a.imageBase+13440) : number = 1988 := by
  obtain ⟨origin,facts,originBound,atNode,_holds,mapped,position,_context⟩ := boundary
  have index := origin_prefix_index old origin originBound facts atNode _ position 3360 (by decide) pc
  have unique := (origin_macro_unique origin originBound).2.2.1 index
  subst origin
  have checked : originReplay 1988 = some 1988 := by decide +kernel
  rw [checked] at mapped
  exact (Option.some.inj mapped).symm

theorem advance (c : IdentifierContext) (slots : List Nat)
    (head : List Instr) (instruction : Instr) (tail : List Instr) (target : FragmentV1Machine.State)
    (split : c.old.shaped = head++instruction::tail) (related : IdentifierRelated c slots head target)
    (sourcePC : (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+13440) :
    IdentifierAdvance c slots head instruction tail target := by
  have headNe : head ≠ c.old.shaped := by
    intro equal
    have lengths := congrArg List.length split
    rw [←equal] at lengths
    simp only [List.length_append,List.length_cons] at lengths
    omega
  obtain ⟨code,rfl,history⟩ := related.history
  rcases related.boundary with ⟨done,_exit⟩ | ⟨_nonterminal,number,_bound,boundary,live,memory⟩
  · exact False.elim (headNe done)
  · have numberEq := boundary_inline_number c.old head number boundary sourcePC
    subst number
    obtain ⟨replayed,footprints⟩ := inline_replay_with_policy c.run c.old c.input slots head tail code instruction
      split sourcePC (related.pc.symm.trans sourcePC) related.runtime live memory
    let consumed := replayed.pair.sourcePath.indices.map scalarGet
    let emitted := replayed.pair.targetPath.indices.map atTarget
    have sourceSplit : c.old.shaped = (head++consumed)++replayed.pair.tail := by
      calc
        c.old.shaped = head++instruction::tail := split
        _ = head++(consumed++replayed.pair.tail) := congrArg (fun rest => head++rest) replayed.pair.sourceSplit
        _ = (head++consumed)++replayed.pair.tail := (List.append_assoc ..).symm
    have positive : 0 < consumed.length := by
      apply Nat.pos_of_ne_zero
      intro zeroLength
      have empty : consumed = [] := List.eq_nil_of_length_eq_zero zeroLength
      have endpoint := replayed.pair.sourcePath.pc
      change (Word.execute consumed (Word.execute head c.old.target)).machine.pc = c.old.a.imageBase+13784 at endpoint
      rw [empty] at endpoint
      change (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+13784 at endpoint
      rw [sourcePC] at endpoint
      bv_omega
    have encoded : EncodedPath (before 2) (ReplayPolicy c.old.a slots) emitted (Word.execute code c.run.target) :=
      ⟨replayed.decoded,replayed.inCode,replay_policy c.old.a slots emitted _
        replayed.pair.targetPath.safe replayed.reserved footprints⟩
    have sourceJoin : (Word.execute (head++consumed) c.old.target).machine.pc = c.old.a.imageBase+13784 := by
      rw [Word.execute_append]
      exact replayed.pair.sourcePath.pc
    have remainingNonempty := shaped_suffix_nonempty c.old (head++consumed) replayed.pair.tail sourceSplit
      3446 (by decide) sourceJoin
    have nonterminal : head++consumed ≠ c.old.shaped := by
      intro equal
      have lengths := congrArg List.length sourceSplit
      rw [←equal] at lengths
      simp only [List.length_append] at lengths
      exact remainingNonempty (List.eq_nil_of_length_eq_zero (by omega))
    have located := (SShape.Split.Control.proof c.old).1
    rw [split,Word.located_append,replayed.pair.sourceSplit,Word.located_append] at located
    have sourceReserved : ∀ i ∈ consumed, ReservedInstruction i := by
      intro i member
      exact SShape.shaped_placement.2.2.2.2.2.2.2.2.2.2.1 i
        (Word.located_member SShape.shapedImage consumed (Word.execute head c.old.target) located.2.1 i member)
    have sourceFrame := Word.reserved_execute consumed (Word.execute head c.old.target) sourceReserved
    have targetFrame := Word.reserved_execute emitted (Word.execute code c.run.target) replayed.reserved
    refine ⟨consumed,replayed.pair.tail,emitted,replayed.pair.sourceSplit,positive,encoded,?_⟩
    refine ⟨⟨replayed.pair.tail,sourceSplit⟩,
      ⟨code++emitted,(Word.execute_append code emitted c.run.target).symm,encoded_append _ _ _ _ _ history encoded⟩,
      ?_,?_,?_,?_,?_,replayed.runtime,?_⟩
    · rw [Word.execute_entry]
      exact related.entry
    · simp only [Word.execute_append,Word.execute_entry]
      simpa only [Word.execute_entry] using related.regions
    · rw [Word.execute_append]
      exact replayed.pair.sourcePath.pc.trans replayed.pair.targetPath.pc.symm
    · rw [Word.execute_append]
      exact sourceFrame.1.trans (related.stack.trans targetFrame.1.symm)
    · intro r lower upper
      rw [Word.execute_append]
      exact (sourceFrame.2.2.2.2 r lower upper).trans
        ((related.vectors r lower upper).trans (targetFrame.2.2.2.2 r lower upper).symm)
    · apply Or.inr
      refine ⟨nonterminal,1989,by decide,?_,?_,?_⟩
      · simpa only [Word.execute_append] using replayed.continuation
      · simpa only [Word.execute_append] using replayed.live
      · simpa only [Word.execute_append] using replayed.memory

end SDscan.Split.Bridge.SliceII

namespace SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false

theorem i_inline_slice : IInlineSlice := by
  intro c slots _good _sourcePolicy head instruction tail target split related sourcePC
  exact SliceII.advance c slots head instruction tail target split related sourcePC

end SDscan.Split.Bridge
