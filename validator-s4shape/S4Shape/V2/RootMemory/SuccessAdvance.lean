import S4Shape.V2.RootMemory.NewlineReplay

-- @ref LLP 0002.003#118-s4-the-route — replay the concrete final base assignment/back edge and reuse S3's successful-line ledger transfer.
namespace S4Shape.V2.RootMemory.SuccessAdvance
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def literalEnv (a : EntryInput) (s : LexState) (count next : Nat) : Symbolic.Env :=
  ("s@5117.base",u64 next)::advanceEnv a s count next

theorem literal_exec (a : EntryInput) (s : LexState) (count next : Nat) :
    Symbolic.exec shapeRoot.locals advanceKeep Symbolic.noLengths (advanceEnv a s count next) Stages.advance =
      .ok (literalEnv a s count next,none) := rfl

theorem replay (a : EntryInput) (origin c d : Config) (l : Line) (s : LexState) (count savedDepth badCol : Nat)
    (scanned : ScannedReady a origin l s count savedDepth 0 badCol)
    (current : Current a c (newlined s) count) (stack : IndentStack a c a.scratch count l.pos)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c d)
    (nextRead : Inputs c [("next@5638",u64 l.next),("consumed@5293",u64 a.n)])
    (todoF : c.todo = .stmt advance :: marker l.header.s.base a.n)
    (todoV : d.todo = .stmt Stages.advance :: Stages.marker l.header.s.base a.n) :
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧ Stages.To a Stages.HeaderOrExit t u := by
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
    rw [←pair.reads nv.1 named]
    exact sourceInputs nv member
  obtain ⟨q,⟨variant⟩,agree,tailV⟩ := ScalarLockstep.block shapeProgram a shapeRoot advanceKeep d Stages.advance
    _ _ pair.live (agrees_of_inputs inputsV) (literal_exec a (newlined s) count l.next) todoV
  have pTodo : p.todo = .loopNext RootSplit.prep condition annotation body [a.n-l.header.s.base] :: outerRest := normal_todo checked
  have qTodo : q.todo = .loopNext Stages.prep Stages.condition Stages.annotation Stages.body [a.n-l.header.s.base] :: Stages.outerRest := tailV
  let t := {p with todo := headTasks (some [a.n-l.header.s.base])}
  let u := {q with todo := Stages.headTasks (some [a.n-l.header.s.base])}
  have sourceBack : step lexerS3 p = .next t := by
    have law := step_loopNext lexerS3 {p with todo := outerRest}
      (prep := RootSplit.prep) (cond := condition) (ann := annotation) (body := body) (rank := [a.n-l.header.s.base])
    simpa only [t,headTasks,Split.restore_todo pTodo] using law
  have variantBack : step shapeProgram q = .next u := by
    have law := step_loopNext shapeProgram {q with todo := Stages.outerRest}
      (prep := Stages.prep) (cond := Stages.condition) (ann := Stages.annotation) (body := Stages.body) (rank := [a.n-l.header.s.base])
    simpa only [u,Stages.headTasks,Split.restore_todo qTodo] using law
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
  have finalPair : Stages.StatePair a (.header (some [a.n-l.header.s.base])) t u := by
    refine ⟨bytes,?_,Split.live_todo variant.live _,variant.callers.trans pair.callers,core,?_⟩
    · intro name member
      change p.frame.buffer name = q.frame.buffer name
      rw [effect.1,variant.frame]
      exact pair.buffers name member
    · change distinct (q.frame.buffers.map (·.name)) = true
      rw [variant.frame]
      exact pair.bufferDistinct
  have chunk : ByteLockstep.Chunk (rootWrites a) c d t u :=
    ⟨checked.count+1,by omega,sourcePath.trans (.single sourceBack),
      variant.variant.trans ⟨1,.single variantBack,.refl _ _⟩⟩
  rcases progressed with exited | ⟨h,inv,hc,advanced⟩
  · obtain ⟨_,_,_,_,_,_,_,_,_,_,last⟩ := exited
    have length := congrArg List.length last.2
    change 3 = 2 at length
    omega
  · have tasks : headTasks h.previous = headTasks (some [a.n-l.header.s.base]) := by
      rw [←inv.2.2.2.2.2.1,hc]
    have previous : h.previous = some [a.n-l.header.s.base] := by
      simpa only [headTasks,List.cons.injEq,Task.loopHead.injEq,and_true,true_and] using tasks
    exact ⟨t,u,⟨chunk⟩,.header _,trivial,⟨h,hc,previous,inv⟩,finalPair,rfl⟩

#print axioms replay
end S4Shape.V2.RootMemory.SuccessAdvance
