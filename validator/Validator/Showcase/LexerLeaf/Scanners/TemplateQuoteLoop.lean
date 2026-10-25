import Validator.Showcase.LexerLeaf.Scanners.TemplateQuoteFacts

/-!
[inferred] The nested quote loop has a deterministic stopping cursor and checked escapes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite nested template loops.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {snapshot : Mem} {start limit scratch frames cursor : Nat} {c : Config}

private theorem quote_todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) : {c with todo := todo} = c := by cases c; simp_all

def quoteCurrent (c : Config) : Nat :=
  match c.frame.read c.state "i@1597" with
  | .ok (.bits .w64 value) => value.toNat
  | _ => 0

theorem quote_current (facts : QuoteFrame a snapshot start limit scratch frames c cursor)
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) : quoteCurrent c = cursor := by
  have hn : a.n ≤ 16777214 := facts.source.1.1.1
  simp only [quoteCurrent,quote_cursor facts,u64,BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (by omega)

def QuoteHeader (a : EntryInput) (snapshot : Mem) (start limit scratch frames first target : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor previous, QuoteFrame a snapshot start limit scratch frames c cursor ∧ first ≤ cursor ∧ cursor ≤ limit+1 ∧
    quoteEnd a snapshot limit cursor = target ∧
    c.todo = .loopHead templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ limit+1-cursor < old)

def QuoteDone (a : EntryInput) (snapshot : Mem) (start limit scratch frames first target : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor, c.todo = tail ∧ QuoteFrame a snapshot start limit scratch frames c cursor ∧
    first ≤ cursor ∧ cursor ≤ limit+1 ∧ cursor = target

theorem quote_header_progress (a : EntryInput) (snapshot : Mem) (start limit scratch frames first target : Nat) (tail : List Task)
    (hl : limit ≤ a.n) (c : Config) (header : QuoteHeader a snapshot start limit scratch frames first target tail c) :
    (∃ t, ReadPath lexerS3 a quoteProtected c t ∧ QuoteDone a snapshot start limit scratch frames first target tail t) ∨
    ∃ t, ReadPath lexerS3 a quoteProtected c t ∧ QuoteHeader a snapshot start limit scratch frames first target tail t ∧
      limit+1-quoteCurrent t < limit+1-quoteCurrent c := by
  obtain ⟨cursor,previous,facts,hfirst,hcursor,htarget,htodo,hprevious⟩ := header
  have hn : a.n ≤ 16777214 := facts.source.1.1.1
  let prepBase := {c with todo := .loopTest templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode previous :: tail}
  have hhead := step_loopHead (prep := templateQuotePrepCode) (cond := templateQuoteCondCode)
    (body := templateQuoteBodyCode) (previous := previous) lexerS3 {c with todo := tail} (quote_invariants facts hcursor hl)
  change step lexerS3 {c with todo := .loopHead templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode previous :: tail} =
    .next {prepBase with todo := .stmt templateQuotePrepCode :: prepBase.todo} at hhead
  rw [quote_todo_eta htodo] at hhead
  have headPath := ReadPath.todoStep lexerS3 a quoteProtected c hhead
  obtain ⟨env,hprepExec,hcondRead,hcursorRead⟩ := quote_prep a snapshot start limit scratch frames cursor hn hcursor hl
  obtain ⟨middle,hprep,hframe,heffect,hagree,_⟩ := quote_exec_sound (c := prepBase) facts (agrees_of_inputs facts.inputs) hprepExec
  have prefix_ := headPath.trans (hprep.readPath hframe heffect)
  have middleFacts := quote_frame_of_read facts hframe (checked_callers (c := prepBase) hprep) heffect (hagree _ _ hcursorRead)
  have hmiddle : middle.todo = .loopTest templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode previous :: tail := by
    cases hprep.segment with
    | normal path rest scope => exact rest
  have test : evalBool middle.frame middle.state templateQuoteCondCode =
      .ok (decide (cursor < limit ∧ byteAt a snapshot cursor ≠ 34)) := by
    change (middle.frame.read middle.state "$shortCircuitResult89" >>= Value.asBool) = _
    rw [hagree _ _ hcondRead]
    rfl
  by_cases positive : cursor < limit ∧ byteAt a snapshot cursor ≠ 34
  · have htest : evalBool middle.frame middle.state templateQuoteCondCode = .ok true := by simpa [positive] using test
    let measure := limit+1-cursor
    let bodyBase := {middle with todo := .loopNext templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode [measure] :: tail}
    have htestStep := step_loopTest_true (prep := templateQuotePrepCode) (cond := templateQuoteCondCode)
      (body := templateQuoteBodyCode) (previous := previous) lexerS3 {middle with todo := tail} measure htest
      (by rfl) (quote_rankchecks middleFacts hcursor hl) (by rfl) (quote_rank_sign middle.frame)
      (quote_rank_value middleFacts hcursor hl) (by dsimp [measure]; omega) hprevious
    change step lexerS3 {middle with todo := .loopTest templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode previous :: tail} =
      .next {bodyBase with todo := .stmt templateQuoteBodyCode :: bodyBase.todo} at htestStep
    rw [quote_todo_eta hmiddle] at htestStep
    have testPath := ReadPath.todoStep lexerS3 a quoteProtected middle htestStep
    obtain ⟨bodyEnv,hbodyExec,hbodyCursor⟩ := quote_body_exec a snapshot start limit scratch frames cursor hn positive.1 hl
    obtain ⟨last,hbody,hlastFrame,hlastEffect,hlastAgree,_⟩ := quote_exec_sound (c := bodyBase) middleFacts
      (agrees_of_inputs middleFacts.inputs) hbodyExec
    have bodyPath := hbody.readPath hlastFrame hlastEffect
    have lastFacts := quote_frame_of_read middleFacts hlastFrame (checked_callers (c := bodyBase) hbody) hlastEffect
      (hlastAgree _ _ hbodyCursor)
    have hdelta : 1 ≤ quoteJump a snapshot cursor ∧ quoteJump a snapshot cursor ≤ 2 := by unfold quoteJump; split <;> omega
    have hlast : last.todo = .loopNext templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode [measure] :: tail := by
      cases hbody.segment with
      | normal path rest scope => exact rest
    have hnext := step_loopNext (prep := templateQuotePrepCode) (cond := templateQuoteCondCode) (ann := templateQuoteAnnCode)
      (body := templateQuoteBodyCode) (rank := [measure]) lexerS3 {last with todo := tail}
    change step lexerS3 {last with todo := .loopNext templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode [measure] :: tail} =
      .next {last with todo := .loopHead templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode (some [measure]) :: tail} at hnext
    rw [quote_todo_eta hlast] at hnext
    have nextPath := ReadPath.todoStep lexerS3 a quoteProtected last hnext
    let nextConfig := {last with todo := .loopHead templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode (some [measure]) :: tail}
    refine Or.inr ⟨nextConfig,prefix_.trans (testPath.trans (bodyPath.trans nextPath)),?_,?_⟩
    · exact ⟨cursor+quoteJump a snapshot cursor,some [measure],lastFacts,by omega,by omega,
        (quoteEnd_more positive).symm.trans htarget,rfl,Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩⟩
    · change limit+1-quoteCurrent last < limit+1-quoteCurrent c
      rw [quote_current lastFacts (by omega) hl,quote_current facts hcursor hl]
      omega
  · have htest : evalBool middle.frame middle.state templateQuoteCondCode = .ok false := by simpa [positive] using test
    have hfalse := step_loopTest_false (prep := templateQuotePrepCode) (ann := templateQuoteAnnCode)
      (body := templateQuoteBodyCode) (previous := previous) lexerS3 {middle with todo := tail} htest
    change step lexerS3 {middle with todo := .loopTest templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode previous :: tail} =
      .next {middle with todo := tail} at hfalse
    rw [quote_todo_eta hmiddle] at hfalse
    have falsePath := ReadPath.todoStep lexerS3 a quoteProtected middle hfalse
    exact Or.inl ⟨{middle with todo := tail},prefix_.trans falsePath,cursor,rfl,middleFacts,hfirst,hcursor,(quoteEnd_stop positive).symm.trans htarget⟩

theorem quote_loop (c : Config) (facts : QuoteFrame a snapshot start limit scratch frames c cursor)
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    ∃ t, Checked lexerS3 a templateQuoteLoopCode c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect quoteProtected c.frame c.state t.state ∧
      QuoteFrame a snapshot start limit scratch frames t (quoteEnd a snapshot limit cursor) ∧
      cursor ≤ quoteEnd a snapshot limit cursor ∧ quoteEnd a snapshot limit cursor ≤ limit+1 := by
  let initial := {c with todo := .loopHead templateQuotePrepCode templateQuoteCondCode templateQuoteAnnCode templateQuoteBodyCode none :: c.todo}
  have hinv : QuoteHeader a snapshot start limit scratch frames cursor (quoteEnd a snapshot limit cursor) c.todo initial :=
    ⟨cursor,none,facts,Nat.le_refl _,hc,rfl,rfl,Or.inl rfl⟩
  obtain ⟨t,path,result,rest,facts',hlo,hhi,he⟩ := ReadPath.by_rank lexerS3 a quoteProtected
    (QuoteHeader a snapshot start limit scratch frames cursor (quoteEnd a snapshot limit cursor) c.todo)
    (fun t => limit+1-quoteCurrent t)
    (QuoteDone a snapshot start limit scratch frames cursor (quoteEnd a snapshot limit cursor) c.todo)
    (quote_header_progress a snapshot start limit scratch frames cursor (quoteEnd a snapshot limit cursor) c.todo hl) initial hinv
  subst result
  obtain ⟨n,hp,hsafe,hm,hf,hcall,heffect⟩ := path
  exact ⟨t,checked_while_from_path lexerS3 a c templateQuoteCondCode ⟨n,hp,hsafe,hm,hf,hcall,heffect⟩ rest,
    hf,heffect,facts',hlo,hhi⟩

#print axioms quote_loop
end Validator.Showcase.FragmentV1.Lexer.Scanners
