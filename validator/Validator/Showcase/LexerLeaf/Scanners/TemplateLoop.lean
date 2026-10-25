import Validator.Showcase.LexerLeaf.Scanners.TemplateLoopFacts

/-!
[inferred] Rank induction composes actual normal, continue and pending-return paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — total scope-local template execution.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before : Config} {start limit committed scratch slots : Nat}

private theorem loop_todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) : {c with todo := todo} = c := by cases c; simp_all

theorem template_header_progress (source : Source a before) (tokens : Tokens a before) (live : Live before)
    (tailRoom : TemplateTail a committed scratch slots) (prefixTokens : TokenPrefix a before committed)
    (room : limit-start ≤ slots) (hl : limit ≤ a.n) (tail : List Task)
    (c : Config) (header : TemplateHeader a before start limit scratch slots tail c) :
    (∃ t, SafePath lexerS3 a c t ∧ TemplateDone a before start limit scratch slots tail t) ∨
    ∃ t, SafePath lexerS3 a c t ∧ TemplateHeader a before start limit scratch slots tail t ∧
      limit+1-quoteCurrent t < limit+1-quoteCurrent c := by
  obtain ⟨cursor,frames,model,previous,facts,htodo,hprevious⟩ := header
  have inv := facts.inv
  have hs := inv.1
  have hc := inv.2.1
  have hp := inv.2.2.1
  have hf := inv.2.2.2.1
  have hstart : start ≤ limit := by omega
  have sourceC := template_relation_source source facts.rel
  have tokensC := template_relation_tokens tokens facts.rel
  let prepBase := {c with todo := .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail}
  have headStep := step_loopHead (prep := templatePrepCode) (cond := templateCondCode) (body := templateBodyCode)
    (previous := previous) lexerS3 {c with todo := tail} (template_invariants sourceC tokensC facts.inputs hc hl hstart hp hf)
  change step lexerS3 {c with todo := .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail} =
    .next {prepBase with todo := .stmt templatePrepCode :: prepBase.todo} at headStep
  rw [loop_todo_eta htodo] at headStep
  have headPath := SafePath.todoStep lexerS3 a c headStep
  obtain ⟨middle,prep,hframe,relMiddle,agreeMiddle,_⟩ := template_exec_sound (c := prepBase) (env := (quoteEnv start limit scratch frames cursor,model))
    source tokens live tailRoom prefixTokens hl facts.shape facts.distinct facts.rel facts.scope (agrees_of_inputs facts.inputs)
    (template_prep_exec a before.state.mem start limit scratch slots frames cursor model)
  have middleFacts : TemplateState a before start limit scratch slots middle cursor frames model :=
    ⟨by simpa only [hframe] using facts.shape,by simpa only [CellDistinct,hframe] using facts.distinct,
      relMiddle,(checked_callers (c := prepBase) prep).trans facts.scope,
      template_known_inputs agreeMiddle (template_prep_known start limit scratch frames cursor),inv⟩
  have prefix_ := headPath.trans (prep.safePath hframe)
  have hmiddle : middle.todo = .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail := by
    cases prep.segment with | normal path rest scope => exact rest
  have test := template_test middleFacts agreeMiddle source tokens hl
  by_cases more : cursor < limit
  · have htest : evalBool middle.frame middle.state templateCondCode = .ok true := by simpa [more] using test
    let measure := limit+1-cursor
    let bodyBase := {middle with todo := .loopNext templatePrepCode templateCondCode templateAnnCode templateBodyCode [measure] :: tail}
    have testStep := step_loopTest_true (prep := templatePrepCode) (cond := templateCondCode) (body := templateBodyCode)
      (previous := previous) lexerS3 {middle with todo := tail} measure htest (by rfl)
      (template_rankchecks (template_relation_source source relMiddle) (template_relation_tokens tokens relMiddle)
        middleFacts.inputs hc hl hstart hp hf) (by rfl) (by rfl)
      (template_rank_value (template_relation_source source relMiddle) (template_relation_tokens tokens relMiddle) middleFacts.inputs hc hl)
      (by dsimp [measure]; have hn : a.n ≤ 16777214 := source.1.1.1; omega) hprevious
    change step lexerS3 {middle with todo := .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail} =
      .next {bodyBase with todo := .stmt templateBodyCode :: bodyBase.todo} at testStep
    rw [loop_todo_eta hmiddle] at testStep
    have testPath := SafePath.todoStep lexerS3 a middle testStep
    obtain ⟨out,flow,exec,post⟩ := template_body_progress
      (template_path_bounds source inv tailRoom room more hl)
      inv (snapshot := before.state.mem)
    obtain ⟨last,body,lastFrame,lastRel,lastAgree,stack⟩ := template_exec_sound (c := bodyBase) (env := (quoteEnv start limit scratch frames cursor,model))
      source tokens live tailRoom prefixTokens hl middleFacts.shape middleFacts.distinct middleFacts.rel middleFacts.scope
      (agrees_of_inputs middleFacts.inputs) exec
    have prefixBody := prefix_.trans (testPath.trans (body.safePath lastFrame))
    rcases post with ⟨finish,hflow,hlo,hhi⟩ | hflow | ⟨next,count,hflow,known,nextInv,advanced⟩
    · subst flow
      exact Or.inl ⟨last,prefixBody,Or.inr ⟨[.bool true,u64 finish],Or.inr ⟨finish,rfl,hlo,hhi⟩,
        body.pending_return,out.2,lastRel⟩⟩
    · subst flow
      exact Or.inl ⟨last,prefixBody,Or.inr ⟨[.bool false,u64 0],Or.inl rfl,body.pending_return,out.2,lastRel⟩⟩
    · have lastFacts : TemplateState a before start limit scratch slots last next count out.2 :=
        ⟨by simpa only [lastFrame] using middleFacts.shape,
          by simpa only [CellDistinct,lastFrame] using middleFacts.distinct,lastRel,
          (checked_callers (c := bodyBase) body).trans middleFacts.scope,
          template_known_inputs lastAgree known,nextInv⟩
      let nextConfig := {last with todo := .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode (some [measure]) :: tail}
      have transfer : SafePath lexerS3 a last nextConfig := by
        rcases hflow with hnormal | hcontinue
        · subst flow
          have pending : last.todo = .loopNext templatePrepCode templateCondCode templateAnnCode templateBodyCode [measure] :: tail := by
            cases body.segment with | normal path rest scope => exact rest
          have stepNext := step_loopNext (prep := templatePrepCode) (cond := templateCondCode) (ann := templateAnnCode)
            (body := templateBodyCode) (rank := [measure]) lexerS3 {last with todo := tail}
          change step lexerS3 {last with todo := .loopNext templatePrepCode templateCondCode templateAnnCode templateBodyCode [measure] :: tail} =
            .next nextConfig at stepNext
          rw [loop_todo_eta pending] at stepNext
          exact SafePath.todoStep lexerS3 a last stepNext
        · subst flow
          obtain ⟨rest,pending⟩ : ∃ rest, last.todo = .stmt .continueLoop :: rest := by
            cases body.segment with | continueLoop path pending scope => exact ⟨_,pending⟩
          have exit_ : loopExit true rest = .ok (.loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode (some [measure]) :: tail) := by
            simpa [bodyBase,pending,loopExit,Pure.pure,Except.pure] using stack true
          have stepContinue := step_continueLoop lexerS3 last exit_
          rw [loop_todo_eta pending] at stepContinue
          exact SafePath.todoStep lexerS3 a last stepContinue
      refine Or.inr ⟨nextConfig,prefixBody.trans transfer,?_,?_⟩
      · exact ⟨next,count,out.2,some [measure],lastFacts,rfl,Or.inr ⟨measure,rfl,by dsimp [measure]; have hn := nextInv.2.1; omega⟩⟩
      · change limit+1-quoteCurrent last < limit+1-quoteCurrent c
        rw [template_current lastFacts source hl,template_current facts source hl]
        have hn := nextInv.2.1
        omega
  · have htest : evalBool middle.frame middle.state templateCondCode = .ok false := by simpa [more] using test
    have stepFalse := step_loopTest_false (prep := templatePrepCode) (ann := templateAnnCode) (body := templateBodyCode)
      (previous := previous) lexerS3 {middle with todo := tail} htest
    change step lexerS3 {middle with todo := .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail} =
      .next {middle with todo := tail} at stepFalse
    rw [loop_todo_eta hmiddle] at stepFalse
    exact Or.inl ⟨{middle with todo := tail},prefix_.trans (SafePath.todoStep lexerS3 a middle stepFalse),Or.inl ⟨rfl,model,relMiddle⟩⟩

theorem template_loop_and_after (source : Source a before) (tokens : Tokens a before) (live : Live before)
    (tailRoom : TemplateTail a committed scratch slots) (prefixTokens : TokenPrefix a before committed)
    (room : limit-start ≤ slots) (hl : limit ≤ a.n) (c : Config)
    (facts : TemplateState a before start limit scratch slots c cursor frames model) :
    ∃ vs t, Checked lexerS3 a (.seq templateLoopCode templateAfterCode) c .returned vs t ∧
      TemplateReturn start limit vs ∧ ∃ model, TemplateRelation a before scratch slots t.frame t.state model := by
  let whileBase := {c with todo := .stmt templateAfterCode :: c.todo}
  let initial := {c with todo := .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode none :: whileBase.todo}
  have header : TemplateHeader a before start limit scratch slots whileBase.todo initial :=
    ⟨cursor,frames,model,none,facts,rfl,Or.inl rfl⟩
  obtain ⟨t,path,post⟩ := SafePath.by_rank lexerS3 a
    (TemplateHeader a before start limit scratch slots whileBase.todo) (fun c => limit+1-quoteCurrent c)
    (TemplateDone a before start limit scratch slots whileBase.todo)
    (template_header_progress source tokens live tailRoom prefixTokens room hl whileBase.todo) initial header
  obtain ⟨n,hp,hs,hm,hf,hcall⟩ := path
  have pathWhile : Steps lexerS3 (n+1) {whileBase with todo := .stmt templateLoopCode :: whileBase.todo} t :=
    .cons (step_while lexerS3 whileBase templatePrepCode templateBodyCode templateCondCode templateAnnCode) hp
  have safeWhile : AccessSafe lexerS3 a (n+1) {whileBase with todo := .stmt templateLoopCode :: whileBase.todo} := by
    unfold templateLoopCode
    rw [AccessSafe,step_while]
    exact ⟨Or.inl rfl,hs⟩
  rcases post with normal | returned
  · obtain ⟨rest,hrel⟩ := normal
    obtain ⟨model,rel⟩ := hrel
    have loop : Checked lexerS3 a templateLoopCode whileBase .normal [] t :=
      ⟨n+1,.normal pathWhile rest hcall,safeWhile,hm⟩
    let final := {t with todo := .stmt templateAfterCode :: c.todo}
    have after : Checked lexerS3 a templateAfterCode {t with todo := c.todo} .returned [.bool false,u64 0] final :=
      checked_return lexerS3 a _ (by rfl)
    exact ⟨[.bool false,u64 0],final,checked_seq loop after,Or.inl rfl,model,rel⟩
  · obtain ⟨vs,ret,pendingReturn,hrel⟩ := returned
    obtain ⟨es,rest,pending,values⟩ := pendingReturn
    obtain ⟨model,rel⟩ := hrel
    have loop : Checked lexerS3 a templateLoopCode whileBase .returned vs t :=
      ⟨n+1,.returned pathWhile pending hcall values,safeWhile,hm⟩
    exact ⟨vs,t,checked_seq_exit loop (by intro h; cases h),ret,model,rel⟩

#print axioms template_loop_and_after
end Validator.Showcase.FragmentV1.Lexer.Scanners
