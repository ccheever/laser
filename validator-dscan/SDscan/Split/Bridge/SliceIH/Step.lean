import SDscan.Split.Bridge.SliceIH.Footprints

/-! [inferred] The helper consumes and re-establishes the frozen identifier
relation. Its join keeps the actual node-4421 mask, including demanded homes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve one actual execution, its history and every shared field.
-/
namespace SDscan.Split.Bridge.SliceIH
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem replayPolicy_of_path (a : EntryInput) (slots : List Nat) (code : List Instr)
    (s : FragmentV1Machine.State) (safe : Word.Safe code s)
    (reserved : ∀ instruction ∈ code, ReservedInstruction instruction)
    (footprints : PolicyPath (Footprint a slots) code s) :
    PolicyPath (ReplayPolicy a slots) code s := by
  induction code generalizing s with
  | nil => trivial
  | cons instruction rest ih =>
    exact ⟨⟨safe.1,reserved instruction (by simp),footprints.1⟩,
      ih (Word.exec instruction s) safe.2
        (fun i member => reserved i (List.mem_cons_of_mem instruction member)) footprints.2⟩

theorem encoded_append (image : Image) (policy : Instr → FragmentV1Machine.State → Prop)
    (left right : List Instr) (s : FragmentV1Machine.State)
    (first : EncodedPath image policy left s)
    (last : EncodedPath image policy right (Word.execute left s)) :
    EncodedPath image policy (left++right) s := by
  exact ⟨(Word.decodes_append left right s).mpr ⟨first.decoded,last.decoded⟩,
    (Word.inCode_append image.toArtifact left right s).mpr ⟨first.inCode,last.inCode⟩,
    (policyPath_append policy left right s).mpr ⟨first.holds,last.holds⟩⟩

theorem helper_node (old : SShape.Run) (head : List Instr) (number : Nat)
    (boundary : OriginReplayBoundary old number (Word.execute head old.target))
    (pc : (Word.execute head old.target).machine.pc = old.a.imageBase+7328) : number = 4420 := by
  obtain ⟨origin,facts,bound,atNode,holds,mapped,position,context⟩ := boundary
  have site := origin_prefix_index old origin bound facts atNode _ position 1832 (by decide) pc
  have unique := (origin_macro_unique origin bound).1 site
  rw [unique] at mapped
  have checked : originReplay 4568 = some 4420 := by decide +kernel
  rw [checked] at mapped
  exact (Option.some.inj mapped).symm

theorem helper_advance (c : IdentifierContext) (slots : List Nat)
    (head : List Instr) (instruction : Instr) (tail : List Instr)
    (target : FragmentV1Machine.State)
    (split : c.old.shaped = head++instruction::tail)
    (related : IdentifierRelated c slots head target)
    (sourcePC : (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+7328) :
    IdentifierAdvance c slots head instruction tail target := by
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
  have node := helper_node c.old head number boundary sourcePC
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
    refine ⟨witness.decoded,witness.inCode,replayPolicy_of_path c.old.a slots emitted _
      witness.pair.targetPath.safe witness.reserved ?_⟩
    exact replayed_footprints c.run c.old c.input slots head tail code instruction split sourcePC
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
  refine ⟨consumed,witness.pair.tail,emitted,witness.pair.sourceSplit,positive,emittedPolicy,?_⟩
  refine ⟨⟨witness.pair.tail,sourceSplit⟩,?_,?_,?_,?_,?_,?_,witness.runtime,?_⟩
  · refine ⟨code++emitted,(Word.execute_append code emitted c.run.target).symm,?_⟩
    exact encoded_append (before 2) (ReplayPolicy c.old.a slots) code emitted c.run.target history emittedPolicy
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

end SDscan.Split.Bridge.SliceIH
