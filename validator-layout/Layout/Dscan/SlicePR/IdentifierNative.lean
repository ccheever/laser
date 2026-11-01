import Layout.Dscan.SlicePR.IHFootprints
import Layout.Dscan.SlicePR.IIIncoming
import Layout.Dscan.SlicePR.NativePublic
import SDscan.Split.Bridge.SliceIH.Step
import SDscan.Split.Bridge.SliceII.Step

/-! [inferred] Retain native read domains beside the unchanged identifier relation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — monitor the actual helper and inline path witnesses.
-/
namespace Layout.Dscan.SlicePR.Identifiers
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Bridge SDscan.Split.InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def ReadAdvance (c : IdentifierContext) (slots : List Nat)
    (head : List Instr) (instruction : Instr) (tail : List Instr)
    (target : FragmentV1Machine.State) : Prop :=
  ∃ consumed remaining emitted,
    instruction::tail = consumed++remaining ∧ 0 < consumed.length ∧
    EncodedPath (before 2) (ReplayPolicy c.old.a slots) emitted target ∧
    PolicyPath (ReadGuard c.old.a) emitted target ∧
    IdentifierRelated c slots (head++consumed) (Word.execute emitted target)

theorem helper_advance (c : IdentifierContext) (slots : List Nat)
    (head : List Instr) (instruction : Instr) (tail : List Instr)
    (target : FragmentV1Machine.State)
    (split : c.old.shaped = head++instruction::tail)
    (related : IdentifierRelated c slots head target)
    (sourcePC : (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+7328) :
    ReadAdvance c slots head instruction tail target := by
  have notDone : head ≠ c.old.shaped := by
    intro same
    have length := congrArg List.length split
    rw [←same] at length
    simp only [List.length_append,List.length_cons] at length
    omega
  obtain ⟨number,numberBound,boundary,live,memory⟩ : ∃ number, number < 4669 ∧
      OriginReplayBoundary c.old number (Word.execute head c.old.target) ∧
      ReplayLive (replayRow number).live (Word.execute head c.old.target).machine target.machine ∧
      ReplayMemory c.old.a (replayRow number).live (Word.execute head c.old.target) target := by
    rcases related.boundary with done | ongoing
    · exact False.elim (notDone done.1)
    · exact ongoing.2
  have node := SliceIH.helper_node c.old head number boundary sourcePC
  subst number
  obtain ⟨code,targetEq,history⟩ := related.history
  subst target
  have targetPC : (Word.execute code c.run.target).machine.pc = c.old.a.imageBase+7328 :=
    related.pc.symm.trans sourcePC
  obtain ⟨witness⟩ := helper_replay_step c.run c.old c.input head tail code instruction split
    sourcePC targetPC related.runtime live memory
  let consumed := witness.pair.sourcePath.indices.map ScalarHelper.scalarGet
  let emitted := witness.pair.targetPath.indices.map Helper.atTarget
  have positive : 0 < consumed.length := by
    apply Nat.pos_of_ne_zero
    intro zero
    have empty : consumed = [] := List.eq_nil_of_length_eq_zero zero
    have pc := witness.pair.sourcePath.pc
    change (Word.execute consumed (Word.execute head c.old.target)).machine.pc = c.old.a.imageBase+7556 at pc
    rw [empty] at pc
    change (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+7556 at pc
    bv_omega
  have emittedPolicy : EncodedPath (before 2) (ReplayPolicy c.old.a slots) emitted
      (Word.execute code c.run.target) := by
    refine ⟨witness.decoded,witness.inCode,SliceIH.replayPolicy_of_path c.old.a slots emitted _
      witness.pair.targetPath.safe witness.reserved ?_⟩
    exact SliceIH.replayed_footprints c.run c.old c.input slots head tail code instruction split sourcePC
      live memory targetPC witness
  have sourceSplit : c.old.shaped = (head++consumed)++witness.pair.tail := by
    exact split.trans ((congrArg (fun rest => head++rest) witness.pair.sourceSplit).trans
      (List.append_assoc .. |>.symm))
  have sourcePC' : (Word.execute (head++consumed) c.old.target).machine.pc = c.old.a.imageBase+7556 := by
    rw [Word.execute_append]
    exact witness.pair.sourcePath.pc
  have remainingNonempty := shaped_suffix_nonempty c.old (head++consumed) witness.pair.tail
    sourceSplit 1889 (by decide) sourcePC'
  have nextNotDone : head++consumed ≠ c.old.shaped := by
    intro same
    have length := congrArg List.length sourceSplit
    rw [←same] at length
    simp only [List.length_append] at length
    exact remainingNonempty (List.eq_nil_of_length_eq_zero (by omega))
  have sourceReserved : ∀ i ∈ consumed, ReservedInstruction i := by
    intro i member
    obtain ⟨index,indexMember,rfl⟩ := List.mem_map.mp member
    have bounds := (ScalarHelper.scalar_path_facts witness.pair.sourcePath.indices
      witness.pair.sourcePath.checked).bounds index indexMember
    exact SShape.Split.Safety.target_reserved index (by rcases bounds with h | h <;> omega)
  have sourceFrame := SClean.ReservedPath.execute consumed (Word.execute head c.old.target) sourceReserved
  have targetFrame := SClean.ReservedPath.execute emitted (Word.execute code c.run.target) witness.reserved
  refine ⟨consumed,witness.pair.tail,emitted,witness.pair.sourceSplit,positive,emittedPolicy,
    native_path c.old.a slots emitted _ (IH.replayed_footprints c.run c.old c.input slots head tail code instruction split sourcePC live memory targetPC witness),?_⟩
  refine ⟨⟨witness.pair.tail,sourceSplit⟩,?_,?_,?_,?_,?_,?_,witness.runtime,?_⟩
  · refine ⟨code++emitted,(Word.execute_append code emitted c.run.target).symm,?_⟩
    exact SliceIH.encoded_append (before 2) (ReplayPolicy c.old.a slots) code emitted c.run.target history emittedPolicy
  · rw [Word.execute_entry]
    exact related.entry
  · simp only [Word.execute_entry]
    simpa only [Word.execute_entry] using related.regions
  · rw [Word.execute_append]
    exact witness.pair.sourcePath.pc.trans witness.pair.targetPath.pc.symm
  · rw [Word.execute_append]
    exact sourceFrame.1.trans (related.stack.trans targetFrame.1.symm)
  · intro r lower upper
    rw [Word.execute_append]
    exact (sourceFrame.2.2.2.2 r lower upper).trans
      ((related.vectors r lower upper).trans (targetFrame.2.2.2.2 r lower upper).symm)
  · apply Or.inr
    refine ⟨nextNotDone,4421,by decide,?_,?_,?_⟩
    · simpa only [Word.execute_append] using witness.continuation
    · simpa only [Word.execute_append] using witness.live
    · simpa only [Word.execute_append] using witness.memory


theorem inline_advance (c : IdentifierContext) (slots : List Nat)
    (head : List Instr) (instruction : Instr) (tail : List Instr) (target : FragmentV1Machine.State)
    (split : c.old.shaped = head++instruction::tail) (related : IdentifierRelated c slots head target)
    (sourcePC : (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+13440) :
    ReadAdvance c slots head instruction tail target := by
  have headNe : head ≠ c.old.shaped := by
    intro equal
    have lengths := congrArg List.length split
    rw [←equal] at lengths
    simp only [List.length_append,List.length_cons] at lengths
    omega
  obtain ⟨code,rfl,history⟩ := related.history
  rcases related.boundary with ⟨done,_exit⟩ | ⟨_nonterminal,number,_bound,boundary,live,memory⟩
  · exact False.elim (headNe done)
  · have numberEq := SliceII.boundary_inline_number c.old head number boundary sourcePC
    subst number
    obtain ⟨replayed,footprints⟩ := II.inline_replay_with_policy c.run c.old c.input slots head tail code instruction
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
      ⟨replayed.decoded,replayed.inCode,SliceII.replay_policy c.old.a slots emitted _
        replayed.pair.targetPath.safe replayed.reserved (native_public_path c.old slots emitted _ footprints)⟩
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
    refine ⟨consumed,replayed.pair.tail,emitted,replayed.pair.sourceSplit,positive,encoded,native_path c.old.a slots emitted _ footprints,?_⟩
    refine ⟨⟨replayed.pair.tail,sourceSplit⟩,
      ⟨code++emitted,(Word.execute_append code emitted c.run.target).symm,SliceII.encoded_append _ _ _ _ _ history encoded⟩,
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


end Layout.Dscan.SlicePR.Identifiers
