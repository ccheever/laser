import Validator.Showcase.LexerLeaf.Simple.TrimmedHeaderFacts
import Validator.Showcase.LexerLeaf.Simple.TrimmedIteration

/-!+[inferred] Well-founded composition of actual loop transitions. Previous ranks
are retained at headers, including the continue path; break checks the written
invariants before the enclosing continuation resumes.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked loop progress and nearest exits.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

private theorem todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) : { c with todo := todo } = c := by
  cases c; simp_all

def TrimmedHeader (a : EntryInput) (begin finish : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor previous, TrimmedFrame a begin finish c cursor ∧ begin ≤ cursor ∧ cursor ≤ finish ∧
    c.todo = .loopHead trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ cursor-begin < old)

def TrimmedDone (a : EntryInput) (begin finish : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor, c.todo = tail ∧ TrimmedFrame a begin finish c cursor ∧ begin ≤ cursor ∧ cursor ≤ finish

theorem trimmed_header_progress (a : EntryInput) (begin finish : Nat) (tail : List Task)
    (hlimit : finish ≤ a.n) (c : Config) (header : TrimmedHeader a begin finish tail c) :
    (∃ t, ReadPath lexerS3 a ["begin@4967","finish@4980"] c t ∧ TrimmedDone a begin finish tail t) ∨
    ∃ t, ReadPath lexerS3 a ["begin@4967","finish@4980"] c t ∧
      TrimmedHeader a begin finish tail t ∧ trimmedCurrent t < trimmedCurrent c := by
  obtain ⟨cursor,previous,facts,hbegin,hfinish,htodo,hprevious⟩ := header
  have hn : a.n ≤ 16777214 := facts.1.1.1.1
  let prepBase := { c with todo := .loopTest trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail }
  have hhead := step_loopHead (prep := trimmedParts.prep) (cond := trimmedParts.cond)
    (body := trimmedParts.body) (previous := previous) lexerS3 { c with todo := tail }
    (trimmed_invariants facts hbegin hfinish hlimit)
  change step lexerS3 { c with todo := .loopHead trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail } =
    .next { prepBase with todo := .stmt trimmedParts.prep :: prepBase.todo } at hhead
  rw [todo_eta htodo] at hhead
  have headPath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"] c hhead
  obtain ⟨middle,hprep,hframe,heffect,hagree,_⟩ := trimmed_exec_sound prepBase facts.2.1 facts.2.2.1 facts.1
    (agrees_of_inputs facts.2.2.2) (trimmed_prep_exec a c.state.mem begin finish cursor)
  have prefix_ := headPath.trans (hprep.readPath hframe heffect)
  have middleFacts := trimmed_frame_of_read facts hframe heffect
    (hagree "end@5014" (u64 cursor) (trimmed_prep_cursor begin finish cursor))
  have hmiddle : middle.todo = .loopTest trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail := by
    cases hprep.segment with
    | normal path rest scope => exact rest
  have test : evalBool middle.frame middle.state trimmedParts.cond = .ok (decide (begin < cursor)) := by
    unfold evalBool
    rw [eval_sound hagree (source_lengths middleFacts.1) _ _
      (trimmed_test_symbolic a begin finish cursor hn hbegin hfinish hlimit)]
    rfl
  by_cases positive : begin < cursor
  · have htest : evalBool middle.frame middle.state trimmedParts.cond = .ok true := by simpa [positive] using test
    let measure := cursor-begin
    let bodyBase := { middle with todo := .loopNext trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body [measure] :: tail }
    have htestStep := step_loopTest_true (prep := trimmedParts.prep) (cond := trimmedParts.cond)
      (body := trimmedParts.body) (previous := previous) lexerS3 { middle with todo := tail } measure htest
      (by rfl) (trimmed_rankchecks middleFacts hbegin hfinish hlimit) (by rfl)
      (trimmed_rank_sign middle.frame) (trimmed_rank_value middleFacts hbegin hfinish hlimit)
      (by dsimp [measure]; omega) hprevious
    change step lexerS3 { middle with todo := .loopTest trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail } =
      .next { bodyBase with todo := .stmt trimmedParts.body :: bodyBase.todo } at htestStep
    rw [todo_eta hmiddle] at htestStep
    have testPath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"] middle htestStep
    obtain ⟨flow,last,next,hbody,hlastFrame,hlastEffect,lastFacts,hlo,hhi,hflow,hstack⟩ :=
      trimmed_iteration bodyBase middleFacts positive hfinish hlimit
    have bodyPath := hbody.readPath hlastFrame hlastEffect
    have prefixBody := prefix_.trans (testPath.trans bodyPath)
    rcases hflow with ⟨rfl,hnext⟩ | ⟨rfl,hlt⟩
    · subst next
      obtain ⟨rest,pending⟩ : ∃ rest, last.todo = .stmt .breakLoop :: rest := by
        cases hbody.segment with
        | breakLoop path pending scope => exact ⟨_,pending⟩
      have exit_ : loopExit false rest = .ok (.loopBreak trimmedParts.ann :: tail) := by
        simpa [bodyBase,pending,loopExit,Pure.pure,Except.pure] using hstack false
      have htransfer := step_breakLoop lexerS3 last exit_
      rw [todo_eta pending] at htransfer
      have transferPath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"] last htransfer
      let done_ := { last with todo := tail }
      have hbreak := step_loopBreak lexerS3 done_ (trimmed_invariants lastFacts hlo (by omega) hlimit)
      have breakPath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"]
        { last with todo := .loopBreak trimmedParts.ann :: tail } hbreak
      exact Or.inl ⟨done_,prefixBody.trans (transferPath.trans breakPath),cursor,rfl,lastFacts,hbegin,hfinish⟩
    · obtain ⟨rest,pending⟩ : ∃ rest, last.todo = .stmt .continueLoop :: rest := by
        cases hbody.segment with
        | continueLoop path pending scope => exact ⟨_,pending⟩
      have exit_ : loopExit true rest = .ok
          (.loopHead trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body (some [measure]) :: tail) := by
        simpa [bodyBase,pending,loopExit,Pure.pure,Except.pure] using hstack true
      have htransfer := step_continueLoop lexerS3 last exit_
      rw [todo_eta pending] at htransfer
      have transferPath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"] last htransfer
      let nextConfig := { last with todo := .loopHead trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body (some [measure]) :: tail }
      refine Or.inr ⟨nextConfig,prefixBody.trans transferPath,?_,?_⟩
      · exact ⟨next,some [measure],lastFacts,hlo,by omega,rfl,
          Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩⟩
      · change trimmedCurrent last < trimmedCurrent c
        rw [trimmed_current lastFacts (by omega) hlimit,trimmed_current facts hfinish hlimit]
        exact hlt
  · have htest : evalBool middle.frame middle.state trimmedParts.cond = .ok false := by simpa [positive] using test
    have hfalse := step_loopTest_false (prep := trimmedParts.prep) (ann := trimmedParts.ann)
      (body := trimmedParts.body) (previous := previous) lexerS3 { middle with todo := tail } htest
    change step lexerS3 { middle with todo := .loopTest trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body previous :: tail } =
      .next { middle with todo := tail } at hfalse
    rw [todo_eta hmiddle] at hfalse
    have falsePath := ReadPath.todoStep lexerS3 a ["begin@4967","finish@4980"] middle hfalse
    exact Or.inl ⟨{middle with todo := tail},prefix_.trans falsePath,cursor,rfl,middleFacts,hbegin,hfinish⟩

theorem trimmed_loop (c : Config) (facts : TrimmedFrame a begin finish c cursor)
    (hbegin : begin ≤ cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    ∃ t result, Checked lexerS3 a (.while trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body)
      c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect ["begin@4967","finish@4980"] c.frame c.state t.state ∧
      TrimmedFrame a begin finish t result ∧ begin ≤ result ∧ result ≤ finish := by
  let start := { c with todo := .loopHead trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body none :: c.todo }
  have hinv : TrimmedHeader a begin finish c.todo start :=
    ⟨cursor,none,facts,hbegin,hfinish,rfl,Or.inl rfl⟩
  obtain ⟨t,path,result,rest,facts',hlo,hhi⟩ := ReadPath.by_rank lexerS3 a ["begin@4967","finish@4980"]
    (TrimmedHeader a begin finish c.todo) trimmedCurrent (TrimmedDone a begin finish c.todo)
    (trimmed_header_progress a begin finish c.todo hlimit) start hinv
  obtain ⟨n,hp,hs,hm,hf,hc,he⟩ := path
  exact ⟨t,result,checked_while_from_path lexerS3 a c trimmedParts.cond ⟨n,hp,hs,hm,hf,hc,he⟩ rest,
    hf,he,facts',hlo,hhi⟩

#print axioms trimmed_loop
end Validator.Showcase.FragmentV1.Lexer.Simple
