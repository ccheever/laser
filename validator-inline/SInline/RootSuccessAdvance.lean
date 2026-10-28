import SInline.RootNewlineReplay
import SInline.RootSuccessCode
import SInline.RootCheckpoints

-- @ref LLP 0002.003#118-s4-the-route — replay the concrete final base assignment/back edge and reuse S3's successful-line ledger transfer.
namespace SInline.RootSuccessAdvance
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def literalEnv (a : EntryInput) (s : LexState) (count next : Nat) : Symbolic.Env :=
  ("s@5117.base",u64 next)::advanceEnv a s count next

theorem literal_exec (a : EntryInput) (s : LexState) (count next : Nat) :
    Symbolic.exec S4Shape.V2.shapeRoot.locals advanceKeep Symbolic.noLengths (advanceEnv a s count next) RootSuccessCode.advance =
      .ok (literalEnv a s count next,none) := rfl

theorem replay (a : EntryInput) (origin c d : Config) (l : Line) (s : LexState) (count savedDepth badCol : Nat)
    (scanned : ScannedReady a origin l s count savedDepth 0 badCol)
    (current : Current a c (newlined s) count) (stack : IndentStack a c a.scratch count l.pos)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (nextRead : Inputs c [("next@5638",u64 l.next),("consumed@5293",u64 a.n)])
    (todoF : c.todo = .stmt advance :: marker l.header.s.base a.n)
    (todoV : d.todo = .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.To a Stages.HeaderOrExit t u := by
  have lineFacts := scanned.1
  have posNext : l.pos ≤ l.next := by have := lineFacts.2.2.2.1; have := lineFacts.2.2.2.2.1; omega
  have nextBound : l.next ≤ a.n := lineFacts.2.2.2.2.2.1
  have paid := stack_mono_paid stack posNext nextBound
  obtain ⟨p,checked,effect,after,stackAfter,consumedRead⟩ := advance_checked a
    {c with todo := marker l.header.s.base a.n} (newlined s) count l.next
    (current_todo current _) paid nextBound nextRead
  have sourcePath : Steps lexerS3 checked.count c p := by
    simpa only [Split.restore_todo todoF] using checked.segment.path
  have sourceInputs : Inputs c (advanceEnv a (newlined s) count l.next) := current.2.2.2.2.1.join nextRead
  have inputsV : Inputs d (advanceEnv a (newlined s) count l.next) := by
    intro nv member
    have named : nv.1 ∈ Stages.readNames (.recovery l.header.s.base) := by
      simp only [advanceEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl | rfl) <;>
        simp [Stages.readNames,Stages.coreNames,Stages.lineNames]
    exact ProjectionObservations.plain_reads _ _ _ nv.1 _ ((pair.reads nv.1 named).symm.trans (sourceInputs nv member))
  have extended := ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    advanceKeep Symbolic.noLengths RootSuccessCode.advance _ _ none (literal_exec a (newlined s) count l.next)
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
  have currentT : Current a t (succeeded l s) count := by
    simpa only [succeeded,newlined] using current_todo after t.todo
  have progressed := progressed_of_success a origin t l s count savedDepth badCol scanned currentT stackAfter consumedRead rfl
  have inputsF : Inputs t (Eof.inputs a (succeeded l s) count a.n) := by
    simpa [Eof.inputs,List.append_assoc] using currentT.2.2.2.2.1.join consumedRead
  have inputsU : Inputs u (Eof.inputs a (succeeded l s) count a.n) := by
    apply inputs_of_agrees agree
    simp [literalEnv,advanceEnv,Eof.inputs,succeeded,newlined,LexState.values,Symbolic.read,Option.toExcept]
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
  rcases progressed with exited | ⟨h,inv,hc,advanced⟩
  · obtain ⟨_,_,_,_,_,_,_,_,_,_,last⟩ := exited
    have length := congrArg List.length last.2
    change 3 = 2 at length
    omega
  · have tasks : headTasks h.previous = headTasks (some [a.n-l.header.s.base]) := by
      rw [←inv.2.2.2.2.2.1,hc]
    have previous : h.previous = some [a.n-l.header.s.base] := by
      simpa only [headTasks,List.cons.injEq,Task.loopHead.injEq,and_true,true_and] using tasks
    exact ⟨t,u,⟨chunk⟩,.header _,trivial,⟨h,hc,previous,inv⟩,finalPair,Split.live_todo variant.live _,rfl,trivial⟩

#print axioms replay
end SInline.RootSuccessAdvance
