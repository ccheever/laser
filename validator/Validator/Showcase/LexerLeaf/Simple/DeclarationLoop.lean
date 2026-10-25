import Validator.Showcase.LexerLeaf.Simple.DeclarationHeaderFacts

/-!
[inferred] Finite, checked scanning of the maximal alphanumeric prefix.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact prefix and read-only execution.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
variable {a : EntryInput} {start limit : Nat}
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

private theorem declaration_todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) :
    {c with todo := todo} = c := by cases c; simp_all

def DeclarationHeader (a : EntryInput) (start limit : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor previous, DeclarationFrame a start limit c cursor ∧ start ≤ cursor ∧ cursor ≤ limit ∧
    (∀ j, start ≤ j → j < cursor → Alpha a c.state.mem j) ∧
    c.todo = .loopHead declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ limit-cursor < old)

def DeclarationDone (a : EntryInput) (start limit : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor, c.todo = tail ∧ DeclarationFrame a start limit c cursor ∧ MaximalAlpha a c.state.mem start limit cursor

theorem declaration_header_progress (a : EntryInput) (start limit : Nat) (tail : List Task)
    (hlimit : limit ≤ a.n) (c : Config) (header : DeclarationHeader a start limit tail c) :
    (∃ t, ReadPath lexerS3 a ["start@2849","limit@2862"] c t ∧ DeclarationDone a start limit tail t) ∨
    ∃ t, ReadPath lexerS3 a ["start@2849","limit@2862"] c t ∧
      DeclarationHeader a start limit tail t ∧ limit-declarationCurrent t < limit-declarationCurrent c := by
  obtain ⟨cursor,previous,facts,hstart,hcursor,hprefix,htodo,hprevious⟩ := header
  have hn : a.n ≤ 16777214 := facts.1.1.1.1
  let prepBase := {c with todo := .loopTest declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode previous :: tail}
  have hhead := step_loopHead (prep := declarationPrepCode) (cond := declarationCondCode)
    (body := declarationBodyCode) (previous := previous) lexerS3 {c with todo := tail}
    (declaration_invariants facts hcursor hlimit)
  change step lexerS3 {c with todo := .loopHead declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode previous :: tail} =
    .next {prepBase with todo := .stmt declarationPrepCode :: prepBase.todo} at hhead
  rw [declaration_todo_eta htodo] at hhead
  have headPath := ReadPath.todoStep lexerS3 a ["start@2849","limit@2862"] c hhead
  obtain ⟨env,hprepExec,hcondRead,hcursorRead⟩ := declaration_prep a c.state.mem start limit cursor hn hcursor hlimit
  obtain ⟨middle,hprep,hframe,heffect,hagree,_⟩ := declaration_exec_sound prepBase facts.2.1 facts.2.2.1 facts.1
    (agrees_of_inputs facts.2.2.2) hprepExec
  have prefix_ := headPath.trans (hprep.readPath hframe heffect)
  have middleFacts := declaration_frame_of_read facts hframe heffect (hagree _ _ hcursorRead)
  have hm : middle.state.mem = c.state.mem := heffect.1.2.1
  have middlePrefix : ∀ j, start ≤ j → j < cursor → Alpha a middle.state.mem j := by simpa only [hm] using hprefix
  have hmiddle : middle.todo = .loopTest declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode previous :: tail := by
    cases hprep.segment with
    | normal path rest scope => exact rest
  have test : evalBool middle.frame middle.state declarationCondCode =
      .ok (decide (cursor < limit ∧ Alpha a middle.state.mem cursor)) := by
    change (middle.frame.read middle.state "$shortCircuitResult4" >>= Value.asBool) = _
    rw [hagree _ _ hcondRead]
    simp only [Bind.bind,Except.bind,Value.asBool,hm]
    rfl
  by_cases positive : cursor < limit ∧ Alpha a middle.state.mem cursor
  · have htest : evalBool middle.frame middle.state declarationCondCode = .ok true := by simpa [positive] using test
    let measure := limit-cursor
    let bodyBase := {middle with todo := .loopNext declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode [measure] :: tail}
    have htestStep := step_loopTest_true (prep := declarationPrepCode) (cond := declarationCondCode)
      (body := declarationBodyCode) (previous := previous) lexerS3 {middle with todo := tail} measure htest
      (by rfl) (declaration_rankchecks middleFacts hcursor hlimit) (by rfl)
      (declaration_rank_sign middle.frame) (declaration_rank_value middleFacts hcursor hlimit)
      (by dsimp [measure]; omega) hprevious
    change step lexerS3 {middle with todo := .loopTest declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode previous :: tail} =
      .next {bodyBase with todo := .stmt declarationBodyCode :: bodyBase.todo} at htestStep
    rw [declaration_todo_eta hmiddle] at htestStep
    have testPath := ReadPath.todoStep lexerS3 a ["start@2849","limit@2862"] middle htestStep
    obtain ⟨last,hbody,hlastFrame,hlastEffect,hlastAgree,_⟩ := declaration_exec_sound bodyBase
      middleFacts.2.1 middleFacts.2.2.1 middleFacts.1 (agrees_of_inputs middleFacts.2.2.2)
      (declaration_body_exec a middle.state.mem start limit cursor hn positive.1 hlimit)
    have bodyPath := hbody.readPath hlastFrame hlastEffect
    have lastFacts := declaration_frame_of_read middleFacts hlastFrame hlastEffect
      (hlastAgree _ _ (declaration_body_cursor start limit cursor))
    have lastPrefix : ∀ j, start ≤ j → j < cursor+1 → Alpha a last.state.mem j := by
      have hm' : last.state.mem = middle.state.mem := hlastEffect.1.2.1
      intro j hj hj'
      rw [hm']
      by_cases he : j = cursor
      · subst j; exact positive.2
      · exact middlePrefix j hj (by omega)
    have hlast : last.todo = .loopNext declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode [measure] :: tail := by
      cases hbody.segment with
      | normal path rest scope => exact rest
    have hnext := step_loopNext (prep := declarationPrepCode) (cond := declarationCondCode) (ann := declarationAnnCode)
      (body := declarationBodyCode) (rank := [measure]) lexerS3 {last with todo := tail}
    change step lexerS3 {last with todo := .loopNext declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode [measure] :: tail} =
      .next {last with todo := .loopHead declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode (some [measure]) :: tail} at hnext
    rw [declaration_todo_eta hlast] at hnext
    have nextPath := ReadPath.todoStep lexerS3 a ["start@2849","limit@2862"] last hnext
    let nextConfig := {last with todo := .loopHead declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode (some [measure]) :: tail}
    refine Or.inr ⟨nextConfig,prefix_.trans (testPath.trans (bodyPath.trans nextPath)),?_,?_⟩
    · exact ⟨cursor+1,some [measure],lastFacts,by omega,by omega,lastPrefix,rfl,
        Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩⟩
    · change limit-declarationCurrent last < limit-declarationCurrent c
      rw [declaration_current lastFacts (by omega) hlimit,declaration_current facts hcursor hlimit]
      omega
  · have htest : evalBool middle.frame middle.state declarationCondCode = .ok false := by simpa [positive] using test
    have hfalse := step_loopTest_false (prep := declarationPrepCode) (ann := declarationAnnCode)
      (body := declarationBodyCode) (previous := previous) lexerS3 {middle with todo := tail} htest
    change step lexerS3 {middle with todo := .loopTest declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode previous :: tail} =
      .next {middle with todo := tail} at hfalse
    rw [declaration_todo_eta hmiddle] at hfalse
    have falsePath := ReadPath.todoStep lexerS3 a ["start@2849","limit@2862"] middle hfalse
    refine Or.inl ⟨{middle with todo := tail},prefix_.trans falsePath,cursor,rfl,middleFacts,hstart,hcursor,middlePrefix,?_⟩
    intro hlt halpha
    exact positive ⟨hlt,halpha⟩

theorem declaration_loop (c : Config) (facts : DeclarationFrame a start limit c start)
    (hstart : start ≤ limit) (hlimit : limit ≤ a.n) :
    ∃ t result, Checked lexerS3 a declarationLoopCode c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect ["start@2849","limit@2862"] c.frame c.state t.state ∧
      DeclarationFrame a start limit t result ∧ MaximalAlpha a c.state.mem start limit result := by
  let initial := {c with todo := .loopHead declarationPrepCode declarationCondCode declarationAnnCode declarationBodyCode none :: c.todo}
  have hinv : DeclarationHeader a start limit c.todo initial :=
    ⟨start,none,facts,Nat.le_refl _,hstart,(by intro j hlo hhi; omega),rfl,Or.inl rfl⟩
  obtain ⟨t,path,result,rest,facts',maximal⟩ := ReadPath.by_rank lexerS3 a ["start@2849","limit@2862"]
    (DeclarationHeader a start limit c.todo) (fun t => limit-declarationCurrent t)
    (DeclarationDone a start limit c.todo) (declaration_header_progress a start limit c.todo hlimit) initial hinv
  obtain ⟨n,hp,hs,hm,hf,hc,he⟩ := path
  have hmem : t.state.mem = c.state.mem := he.1.2.1
  exact ⟨t,result,checked_while_from_path lexerS3 a c declarationCondCode ⟨n,hp,hs,hm,hf,hc,he⟩ rest,
    hf,he,facts',by simpa only [hmem] using maximal⟩

#print axioms declaration_loop
end Validator.Showcase.FragmentV1.Lexer.Simple
