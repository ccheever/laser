import S6.Helpers.TrimmedBody

-- @ref LLP 0002.003.001#8-the-s6-pilot — a single rank induction joins the real backward-loop transitions to exact source replay.
namespace S6.Pilot.TrimmedScope
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Hoare Hoare.Symbolic
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {begin finish cursor : Nat} {loans : List String} [ClearLoans loans]

theorem Header.read_transfer (h : Header a c ctx begin finish cursor) (frame : t.frame = c.frame)
    (effect : ReadEffect readonlyNames c.frame c.state t.state) : Header a t ctx begin finish cursor :=
  ⟨source_of_read h.source frame effect,h.bindings,h.memory.trans effect.1.2.1.symm,
    h.initialized.trans effect.1.2.2.1.symm,h.bounds⟩

theorem Header.todo_transfer (h : Header a c ctx begin finish cursor) (todo : List Task) :
    Header a {c with todo := todo} ctx begin finish cursor :=
  ⟨h.source,h.bindings,h.memory,h.initialized,h.bounds⟩

private theorem todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) : {c with todo := todo} = c := by
  cases c; simp_all

theorem loop_header_joint (tail : List Task) (c : Config) (ctx : Surface.Context)
    (facts : TrimmedFrame a begin finish c cursor) (header : Header a c ctx begin finish cursor)
    (htodo : c.todo = .loopHead trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail)
    (hprevious : previous = none ∨ ∃ old, previous = some [old] ∧ cursor-begin < old) :
    ∃ t result final, ReadPath lexerS3 a ["begin@4967","finish@4980"] c t ∧ t.todo = tail ∧
      TrimmedFrame a begin finish t result ∧ Header a t final begin finish result ∧
      LoopReplay (writes := ["end"]) (loans := loans) fullLayouts fullProgram condition [invariant] rank body []
        (sourceTemplatePrevious previous) ctx .normal final := by
  generalize rankEq : cursor-begin = measure
  induction measure using Nat.strongRecOn generalizing c ctx cursor previous with
  | ind measure ih =>
    obtain ⟨hbegin,hfinish,hlimit⟩ := header.bounds
    have hn : a.n ≤ 16777214 := facts.1.1.1.1
    let prepBase := {c with todo := .loopTest trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail}
    have headStep := step_loopHead (prep := trimmedParts.prep) (cond := trimmedParts.cond) (body := trimmedParts.body)
      (previous := previous) lexerS3 {c with todo := tail} (trimmed_invariants facts hbegin hfinish hlimit)
    change step lexerS3 {c with todo := .loopHead trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail} =
      .next {prepBase with todo := .stmt trimmedParts.prep :: prepBase.todo} at headStep
    rw [todo_eta htodo] at headStep
    have headPath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"] c headStep
    obtain ⟨middle,prep,frame,effect,agree,_⟩ := trimmed_exec_sound prepBase facts.2.1 facts.2.2.1 facts.1
      (agrees_of_inputs facts.2.2.2) (trimmed_prep_exec a c.state.mem begin finish cursor)
    have prefix_ := headPath.trans (prep.readPath frame effect)
    have middleFacts := trimmed_frame_of_read facts frame effect (agree _ _ (trimmed_prep_cursor begin finish cursor))
    have middleHeader : Header a middle ctx begin finish cursor := header.read_transfer frame effect
    have middleTodo : middle.todo = .loopTest trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail := by
      cases prep.segment with | normal _ rest _ => exact rest
    have test : evalBool middle.frame middle.state trimmedParts.cond = .ok (decide (begin < cursor)) := by
      unfold evalBool
      rw [eval_sound agree (source_lengths middleFacts.1) _ _ (trimmed_test_symbolic a begin finish cursor hn hbegin hfinish hlimit)]
      rfl
    by_cases more : begin < cursor
    · have positive : evalBool middle.frame middle.state trimmedParts.cond = .ok true := by simpa [more] using test
      let current := cursor-begin
      let bodyBase := {middle with todo := .loopNext trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body [current] :: tail}
      have testStep := step_loopTest_true (prep := trimmedParts.prep) (cond := trimmedParts.cond) (body := trimmedParts.body)
        (previous := previous) lexerS3 {middle with todo := tail} current positive (by rfl)
        (trimmed_rankchecks middleFacts hbegin hfinish hlimit) (by rfl) (trimmed_rank_sign middle.frame)
        (trimmed_rank_value middleFacts hbegin hfinish hlimit) (by dsimp [current]; omega) hprevious
      change step lexerS3 {middle with todo := .loopTest trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail} =
        .next {bodyBase with todo := .stmt trimmedParts.body :: bodyBase.todo} at testStep
      rw [todo_eta middleTodo] at testStep
      have testPath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"] middle testStep
      let delta := trimDelta a middle.state.mem begin cursor
      let next := cursor-delta
      let nextSource := stepContext ctx a middle.state.mem begin cursor
      obtain ⟨last,checked,lastFrame,lastEffect,lastFacts,stack⟩ := trimmed_iteration_exact bodyBase middleFacts more hfinish hlimit
      have bodyPath := checked.readPath lastFrame lastEffect
      have beforeBody : Header a bodyBase ctx begin finish cursor := middleHeader.todo_transfer _
      have bodySource := step_path (loans := loans) beforeBody more
      have sourceAfter : Header a last nextSource begin finish next :=
        (step_header beforeBody more).read_transfer lastFrame lastEffect
      have bounds := trim_delta_bounds (a := a) (mem := middle.state.mem) more
      have total := prefix_.trans (testPath.trans bodyPath)
      by_cases zero : delta = 0
      · have bodyBreak : Checked lexerS3 a trimmedParts.body bodyBase .breakLoop [] last := by
          simpa only [← show delta = trimDelta a bodyBase.state.mem begin cursor from rfl,trimIRFlow,zero,ite_true,Symbolic.Flow.exit] using checked
        obtain ⟨rest,pending⟩ : ∃ rest, last.todo = .stmt .breakLoop :: rest := by
          cases bodyBreak.segment with | breakLoop _ pending _ => exact ⟨_,pending⟩
        have exit_ : loopExit false rest = .ok (.loopBreak trimmedParts.ann :: tail) := by
          have relation := stack
          simp only [← show delta = trimDelta a bodyBase.state.mem begin cursor from rfl,trimIRFlow,zero,ite_true,ExitStack] at relation
          specialize relation false
          simpa only [← show delta = trimDelta a bodyBase.state.mem begin cursor from rfl,trimIRFlow,zero,ite_true,
            ExitStack,bodyBase,pending,loopExit,Pure.pure,Except.pure,Bool.false_eq_true,decide_true,ite_true,ite_false] using relation
        have transfer := step_breakLoop lexerS3 last exit_
        rw [todo_eta pending] at transfer
        have transferPath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"] last transfer
        let done_ := {last with todo := tail}
        have sameCursor : next = cursor := by simp [next,zero]
        change TrimmedFrame a begin finish last next at lastFacts
        rw [sameCursor] at lastFacts sourceAfter
        have breakStep := step_loopBreak lexerS3 done_ (trimmed_invariants lastFacts hbegin hfinish hlimit)
        have breakPath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"]
          {last with todo := .loopBreak trimmedParts.ann :: tail} breakStep
        refine ⟨done_,cursor,nextSource,total.trans (transferPath.trans breakPath),rfl,lastFacts,sourceAfter.todo_transfer _,?_⟩
        apply LoopReplay.break_ (writes := ["end"]) (loans := loans)
          ((condition_path (loans := loans) header).trans (by simp [more])) (rank_path (loans := loans) header)
          (size_asInt _ (by omega)) (source_template_previous_valid hprevious)
          (by simpa only [← show delta = trimDelta a bodyBase.state.mem begin cursor from rfl,sourceFlow,zero,ite_true] using bodySource)
          (invariant_path (loans := loans) sourceAfter) (TemplateReplay.nil (writes := ["end"]) (loans := loans))
      · have smaller : next < cursor := by
          rcases bounds.2.2 with equal | less
          · exact False.elim (zero equal)
          · exact less
        have bodyContinue : Checked lexerS3 a trimmedParts.body bodyBase .continueLoop [] last := by
          simpa only [← show delta = trimDelta a bodyBase.state.mem begin cursor from rfl,trimIRFlow,zero,ite_false,Symbolic.Flow.exit] using checked
        obtain ⟨rest,pending⟩ : ∃ rest, last.todo = .stmt .continueLoop :: rest := by
          cases bodyContinue.segment with | continueLoop _ pending _ => exact ⟨_,pending⟩
        have exit_ : loopExit true rest = .ok
            (.loopHead trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body (some [current]) :: tail) := by
          have relation := stack
          simp only [← show delta = trimDelta a bodyBase.state.mem begin cursor from rfl,trimIRFlow,zero,ite_false,ExitStack] at relation
          specialize relation true
          simpa only [← show delta = trimDelta a bodyBase.state.mem begin cursor from rfl,trimIRFlow,zero,ite_false,
            ExitStack,bodyBase,pending,loopExit,Pure.pure,Except.pure,Bool.false_eq_true,decide_true,ite_true,ite_false] using relation
        have transfer := step_continueLoop lexerS3 last exit_
        rw [todo_eta pending] at transfer
        have transferPath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"] last transfer
        let nextConfig := {last with todo := .loopHead trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body (some [current]) :: tail}
        obtain ⟨done_,result,final,path,rest,factsFinal,headerFinal,sourceLoop⟩ := ih (next-begin)
          (by have loNext := bounds.1; omega) (cursor := next) (previous := some [current]) nextConfig nextSource lastFacts (sourceAfter.todo_transfer _) rfl
          (Or.inr ⟨current,rfl,by dsimp [current]; have loNext := bounds.1; omega⟩) rfl
        refine ⟨done_,result,final,total.trans (transferPath.trans path),rest,factsFinal,headerFinal,?_⟩
        apply LoopReplay.next (writes := ["end"]) (loans := loans)
          ((condition_path (loans := loans) header).trans (by simp [more])) (rank_path (loans := loans) header)
          (size_asInt _ (by omega)) (source_template_previous_valid hprevious)
          (by simpa only [← show delta = trimDelta a bodyBase.state.mem begin cursor from rfl,sourceFlow,zero,ite_false] using bodySource)
          (Or.inr rfl) (invariant_path (loans := loans) sourceAfter)
        exact sourceLoop
    · have negative : evalBool middle.frame middle.state trimmedParts.cond = .ok false := by simpa [more] using test
      have falseStep := step_loopTest_false (prep := trimmedParts.prep) (ann := trimmedParts.ann) (body := trimmedParts.body)
        (previous := previous) lexerS3 {middle with todo := tail} negative
      change step lexerS3 {middle with todo := .loopTest trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail} =
        .next {middle with todo := tail} at falseStep
      rw [todo_eta middleTodo] at falseStep
      have falsePath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"] middle falseStep
      refine ⟨{middle with todo := tail},cursor,ctx,prefix_.trans falsePath,rfl,middleFacts,middleHeader.todo_transfer _,?_⟩
      exact LoopReplay.stop (writes := ["end"]) (loans := loans)
        ((condition_path (loans := loans) header).trans (by simp [more])) (TemplateReplay.nil (writes := ["end"]) (loans := loans))

#print axioms Header.read_transfer
#print axioms loop_header_joint
end S6.Pilot.TrimmedScope

#print axioms S6.Pilot.TrimmedScope.todo_eta
