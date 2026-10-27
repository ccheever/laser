import SInline.RootRefusalIncrement
import SInline.RootSuccessAdvance

-- @ref LLP 0002.003#118-s4-the-route — ordinary refusal advances the same cursor and returns the joint root header invariant.
namespace SInline.RootRefusal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem advance_replay (a : EntryInput) (origin c d : Config) (l : Line) (s : LexState) (count savedDepth badCol : Nat)
    (scanned : ScannedReady a origin l s old savedDepth code badCol) (nonzero : code ≠ 0) (small : s.nref+1 < 20)
    (current : Current a c (refusalState s savedDepth) count) (stack : IndentStack a c a.scratch count s.base)
    (countEq : count = l.header.count)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (nextRead : Inputs c [("next@5638",u64 l.next),("consumed@5293",u64 a.n)])
    (todoF : c.todo = .stmt advance :: marker l.header.s.base a.n)
    (todoV : d.todo = .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.To a Stages.HeaderOrExit t u := by
  have lineFacts := scanned.1
  have posNext : l.pos ≤ l.next := by have := lineFacts.2.2.2.1; have := lineFacts.2.2.2.2.1; omega
  have nextBound : l.next ≤ a.n := lineFacts.2.2.2.2.2.1
  have arithmetic := scanned_arithmetic scanned
  have paid := stack_mono_paid stack (by omega) nextBound
  obtain ⟨p,checked,effect,after,stackAfter,consumedRead⟩ := advance_checked a
    {c with todo := marker l.header.s.base a.n} (refusalState s savedDepth) count l.next
    (current_todo current _) paid nextBound nextRead
  have sourcePath : Steps lexerS3 checked.count c p := by
    simpa only [Split.restore_todo todoF] using checked.segment.path
  have sourceInputs : Inputs c (advanceEnv a (refusalState s savedDepth) count l.next) := current.2.2.2.2.1.join nextRead
  have inputsV : Inputs d (advanceEnv a (refusalState s savedDepth) count l.next) := by
    intro nv member
    have named : nv.1 ∈ Stages.readNames (.recovery l.header.s.base) := by
      simp only [advanceEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl | rfl) <;>
        simp [Stages.readNames,Stages.coreNames,Stages.lineNames]
    exact ProjectionObservations.plain_reads _ _ _ nv.1 _ ((pair.reads nv.1 named).symm.trans (sourceInputs nv member))
  have extended := ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    advanceKeep Symbolic.noLengths RootSuccessCode.advance _ _ none (RootSuccessAdvance.literal_exec a (refusalState s savedDepth) count l.next)
  obtain ⟨q,⟨variant⟩,agree,tailV⟩ := ScalarLockstep.block inlineProgram a inlineRoot advanceKeep d RootSuccessCode.advance
    _ _ liveV (agrees_of_inputs inputsV) extended todoV
  have pTodo : p.todo = .loopNext RootSplit.prep condition annotation body [a.n-l.header.s.base] :: outerRest := normal_todo checked
  have qTodo : q.todo = .loopNext RootCode.prep Stages.condition Stages.annotation RootCode.body [a.n-l.header.s.base] :: RootCode.outerRest := tailV
  let t := {p with todo := headTasks (some [a.n-l.header.s.base])}
  let u := {q with todo := RootCode.headTasks (some [a.n-l.header.s.base])}
  have sourceBack : step lexerS3 p = .next t := by
    have law := step_loopNext lexerS3 {p with todo := outerRest}
      (prep := RootSplit.prep) (cond := condition) (ann := annotation) (body := body) (rank := [a.n-l.header.s.base])
    simpa only [t,headTasks,Split.restore_todo pTodo] using law
  have variantBack : step inlineProgram q = .next u := by
    have law := step_loopNext inlineProgram {q with todo := RootCode.outerRest}
      (prep := RootCode.prep) (cond := Stages.condition) (ann := Stages.annotation) (body := RootCode.body) (rank := [a.n-l.header.s.base])
    rw [Split.restore_todo qTodo] at law
    simpa only [u,RootCode.head_shape,RootCode.outer_rest_shape] using law
  have currentT : Current a t (recovered l s savedDepth) count := by
    simpa only [recovered,refusalState,depthState,restoredDepth] using current_todo after t.todo
  have inputsF : Inputs t (Eof.inputs a (recovered l s savedDepth) count a.n) := by
    simpa [Eof.inputs,List.append_assoc] using currentT.2.2.2.2.1.join consumedRead
  have inputsU : Inputs u (Eof.inputs a (recovered l s savedDepth) count a.n) := by
    apply inputs_of_agrees agree
    simp [RootSuccessAdvance.literalEnv,advanceEnv,Eof.inputs,recovered,refusalState,depthState,restoredDepth,LexState.values,Symbolic.read,Option.toExcept]
  have bytes : PublicEqual (Public a) t u := by
    intro addr member
    obtain ⟨memory,initialized⟩ := pair.memory addr member
    obtain ⟨sourceMemory,sourceInit⟩ := effect.2.2.2.2.1 addr (by simp)
    exact ⟨sourceMemory.trans (memory.trans (congrFun variant.effect.2.1 addr).symm),
      sourceInit.trans (initialized.trans (congrFun variant.effect.2.2.1 addr).symm)⟩
  have core := EofPair.inputs_core inputsF inputsU
  have finalPair : Stages.StatePair a (.header (some [a.n-l.header.s.base])) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
    refine ⟨bytes,?_,Projection.root_live u (Split.live_todo variant.live _),variant.callers.trans pair.callers,?_,?_⟩
    · intro name member
      change p.frame.buffer name = q.frame.buffer name
      rw [effect.1,variant.frame]
      exact pair.buffers name member
    · intro name member
      exact (core name member).trans
        (Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals (Split.live_todo variant.live _).shape name
          (RootProjection.stage_names (.header (some [a.n-l.header.s.base])) name member)).symm
    · change distinct (q.frame.buffers.map (·.name)) = true
      rw [variant.frame]
      exact pair.bufferDistinct
  have chunk : RootCheckpoints.Chunk a c d t u :=
    ⟨checked.count+1,by omega,sourcePath.trans (.single sourceBack),
      (⟨variant.count,variant.path,CallLockstep.quiet variant.effect.2.1 variant.effect.2.2.1 variant.effect.2.2.2.1⟩ : RootPath.Prefix (rootWrites a) d q).trans
        ⟨1,.single variantBack,.refl _ _⟩⟩
  subst count
  obtain ⟨rootInv,reserve⟩ := recovered_root_invariant scanned nonzero small currentT stackAfter
  let head : Head := ⟨t,recovered l s savedDepth,l.header.count,some [a.n-l.header.s.base]⟩
  have constants : Inputs t [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact currentT.2.2.2.2.1 _ (by simp)
    · exact currentT.2.2.2.2.1 _ (by simp)
    · exact consumedRead _ (by simp)
  have rank : a.n-l.next < a.n-l.header.s.base := by
    have baseEq := scanned.2.2.2.2.1
    have advanced := scanned.1.2.2.2.2.2.2.1
    omega
  have inv : HeaderInv a head := ⟨rootInv,reserve,currentT.2.1,currentT.2.2.1,constants,rfl,Or.inr ⟨_,rfl,rank⟩⟩
  exact ⟨t,u,⟨chunk⟩,.header _,trivial,⟨head,rfl,rfl,inv⟩,finalPair,Split.live_todo variant.live _,rfl,trivial⟩

#print axioms advance_replay
end SInline.RootRefusal
