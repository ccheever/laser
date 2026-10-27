import S6.TemplateFullExec

/-!
[observed] The S3 outer-loop proof with one stronger invariant. Its existing
abstract branch certificates and nested-quote summary are reused unchanged;
there is one rank induction, not a history for each branch or exit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — carry full effects through all normal/continue/return branches.
-/
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before c t : Config} {start limit committed scratch slots frames cursor : Nat} {model : Depths}

def FullTemplateState (a : EntryInput) (before : Config) (start limit scratch slots : Nat) (c : Config)
    (cursor frames : Nat) (model : Depths) : Prop :=
  c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals ∧ CellDistinct c.frame ∧
    FullTemplateRelation a before scratch slots c.frame c.state model ∧ c.callers = before.callers ∧
    Inputs c (quoteEnv start limit scratch frames cursor) ∧ TemplateModel start limit cursor frames model

theorem FullTemplateState.shape (h : FullTemplateState a before start limit scratch slots c cursor frames model) : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals := h.1
theorem FullTemplateState.distinct (h : FullTemplateState a before start limit scratch slots c cursor frames model) : CellDistinct c.frame := h.2.1
theorem FullTemplateState.rel (h : FullTemplateState a before start limit scratch slots c cursor frames model) : FullTemplateRelation a before scratch slots c.frame c.state model := h.2.2.1
theorem FullTemplateState.scope (h : FullTemplateState a before start limit scratch slots c cursor frames model) : c.callers = before.callers := h.2.2.2.1
theorem FullTemplateState.inputs (h : FullTemplateState a before start limit scratch slots c cursor frames model) : Inputs c (quoteEnv start limit scratch frames cursor) := h.2.2.2.2.1
theorem FullTemplateState.inv (h : FullTemplateState a before start limit scratch slots c cursor frames model) : TemplateModel start limit cursor frames model := h.2.2.2.2.2

theorem template_test_full (facts : FullTemplateState a before start limit scratch slots c cursor frames model)
    (agree : Agrees c.frame c.state (templateTestEnv start limit scratch frames cursor))
    (source : Source a before) (tokens : Tokens a before) (hl : limit ≤ a.n) :
    evalBool c.frame c.state templateCondCode = .ok (decide (cursor < limit)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have hc := facts.inv.2.1
  have hr : Symbolic.eval (templateTestEnv start limit scratch frames cursor) (templateLengths a) templateCondCode = .ok (.bool (decide (cursor < limit))) := by
    simp (disch := omega) [templateCondCode,templateTestEnv,Symbolic.eval,Symbolic.read,List.find?,unsigned_lt,
      u64,Width.bits,Nat.mod_eq_of_lt,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  unfold evalBool
  rw [eval_sound agree (template_lengths (template_relation_source source facts.rel.1) (template_relation_tokens tokens facts.rel.1)) _ _ hr]
  rfl

theorem template_current_full (facts : FullTemplateState a before start limit scratch slots c cursor frames model)
    (source : Source a before) (hl : limit ≤ a.n) : quoteCurrent c = cursor := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have hc := facts.inv.2.1
  have input := facts.inputs ("i@1597",u64 cursor) (by simp [quoteEnv])
  simp only [quoteCurrent,input,u64,BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (by omega)

def FullTemplateHeader (a : EntryInput) (before : Config) (start limit scratch slots : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor frames model previous, FullTemplateState a before start limit scratch slots c cursor frames model ∧
    c.todo = .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ limit+1-cursor < old)

def FullTemplateDone (a : EntryInput) (before : Config) (start limit scratch slots : Nat) (tail : List Task) (c : Config) : Prop :=
  (c.todo = tail ∧ ∃ model, FullTemplateRelation a before scratch slots c.frame c.state model) ∨
    ∃ vs, TemplateReturn start limit vs ∧ PendingReturn vs c ∧ ∃ model, FullTemplateRelation a before scratch slots c.frame c.state model

private theorem loop_todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) : {c with todo := todo} = c := by cases c; simp_all

theorem template_header_progress_full (source : Source a before) (tokens : Tokens a before) (live : Live before)
    (tailRoom : TemplateTail a committed scratch slots) (prefixTokens : TokenPrefix a before committed)
    (room : limit-start ≤ slots) (hl : limit ≤ a.n) (tail : List Task)
    (c : Config) (header : FullTemplateHeader a before start limit scratch slots tail c) :
    (∃ t, SafePath lexerS3 a c t ∧ FullTemplateDone a before start limit scratch slots tail t) ∨
    ∃ t, SafePath lexerS3 a c t ∧ FullTemplateHeader a before start limit scratch slots tail t ∧
      limit+1-quoteCurrent t < limit+1-quoteCurrent c := by
  obtain ⟨cursor,frames,model,previous,facts,htodo,hprevious⟩ := header
  have inv := facts.inv
  have hs := inv.1
  have hc := inv.2.1
  have hp := inv.2.2.1
  have hf := inv.2.2.2.1
  have hstart : start ≤ limit := by omega
  have sourceC := template_relation_source source facts.rel.1
  have tokensC := template_relation_tokens tokens facts.rel.1
  let prepBase := {c with todo := .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail}
  have headStep := step_loopHead (prep := templatePrepCode) (cond := templateCondCode) (body := templateBodyCode)
    (previous := previous) lexerS3 {c with todo := tail} (template_invariants sourceC tokensC facts.inputs hc hl hstart hp hf)
  change step lexerS3 {c with todo := .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail} =
    .next {prepBase with todo := .stmt templatePrepCode :: prepBase.todo} at headStep
  rw [loop_todo_eta htodo] at headStep
  have headPath := SafePath.todoStep lexerS3 a c headStep
  obtain ⟨middle,prep,hframe,relMiddle,agreeMiddle,_⟩ := template_exec_sound_full (c := prepBase) (env := (quoteEnv start limit scratch frames cursor,model))
    source tokens live tailRoom prefixTokens hl facts.shape facts.distinct facts.rel facts.scope (agrees_of_inputs facts.inputs)
    (template_prep_exec a before.state.mem start limit scratch slots frames cursor model)
  have middleFacts : FullTemplateState a before start limit scratch slots middle cursor frames model :=
    ⟨by simpa only [hframe] using facts.shape,by simpa only [CellDistinct,hframe] using facts.distinct,
      relMiddle,(checked_callers (c := prepBase) prep).trans facts.scope,
      template_known_inputs agreeMiddle (template_prep_known start limit scratch frames cursor),inv⟩
  have prefix_ := headPath.trans (prep.safePath hframe)
  have hmiddle : middle.todo = .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail := by
    cases prep.segment with | normal path rest scope => exact rest
  have test := template_test_full middleFacts agreeMiddle source tokens hl
  by_cases more : cursor < limit
  · have htest : evalBool middle.frame middle.state templateCondCode = .ok true := by simpa [more] using test
    let measure := limit+1-cursor
    let bodyBase := {middle with todo := .loopNext templatePrepCode templateCondCode templateAnnCode templateBodyCode [measure] :: tail}
    have testStep := step_loopTest_true (prep := templatePrepCode) (cond := templateCondCode) (body := templateBodyCode)
      (previous := previous) lexerS3 {middle with todo := tail} measure htest (by rfl)
      (template_rankchecks (template_relation_source source relMiddle.1) (template_relation_tokens tokens relMiddle.1)
        middleFacts.inputs hc hl hstart hp hf) (by rfl) (by rfl)
      (template_rank_value (template_relation_source source relMiddle.1) (template_relation_tokens tokens relMiddle.1) middleFacts.inputs hc hl)
      (by dsimp [measure]; have hn : a.n ≤ 16777214 := source.1.1.1; omega) hprevious
    change step lexerS3 {middle with todo := .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail} =
      .next {bodyBase with todo := .stmt templateBodyCode :: bodyBase.todo} at testStep
    rw [loop_todo_eta hmiddle] at testStep
    have testPath := SafePath.todoStep lexerS3 a middle testStep
    obtain ⟨out,flow,exec,post⟩ := template_body_progress
      (template_path_bounds source inv tailRoom room more hl)
      inv (snapshot := before.state.mem)
    obtain ⟨last,body,lastFrame,lastRel,lastAgree,stack⟩ := template_exec_sound_full (c := bodyBase) (env := (quoteEnv start limit scratch frames cursor,model))
      source tokens live tailRoom prefixTokens hl middleFacts.shape middleFacts.distinct middleFacts.rel middleFacts.scope
      (agrees_of_inputs middleFacts.inputs) exec
    have prefixBody := prefix_.trans (testPath.trans (body.safePath lastFrame))
    rcases post with ⟨finish,hflow,hlo,hhi⟩ | hflow | ⟨next,count,hflow,known,nextInv,advanced⟩
    · subst flow
      exact Or.inl ⟨last,prefixBody,Or.inr ⟨[.bool true,u64 finish],Or.inr ⟨finish,rfl,hlo,hhi⟩,
        body.pending_return,out.2,lastRel⟩⟩
    · subst flow
      exact Or.inl ⟨last,prefixBody,Or.inr ⟨[.bool false,u64 0],Or.inl rfl,body.pending_return,out.2,lastRel⟩⟩
    · have lastFacts : FullTemplateState a before start limit scratch slots last next count out.2 :=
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
        rw [template_current_full lastFacts source hl,template_current_full facts source hl]
        have hn := nextInv.2.1
        omega
  · have htest : evalBool middle.frame middle.state templateCondCode = .ok false := by simpa [more] using test
    have stepFalse := step_loopTest_false (prep := templatePrepCode) (ann := templateAnnCode) (body := templateBodyCode)
      (previous := previous) lexerS3 {middle with todo := tail} htest
    change step lexerS3 {middle with todo := .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail} =
      .next {middle with todo := tail} at stepFalse
    rw [loop_todo_eta hmiddle] at stepFalse
    exact Or.inl ⟨{middle with todo := tail},prefix_.trans (SafePath.todoStep lexerS3 a middle stepFalse),Or.inl ⟨rfl,model,relMiddle⟩⟩

theorem template_loop_and_after_full (source : Source a before) (tokens : Tokens a before) (live : Live before)
    (tailRoom : TemplateTail a committed scratch slots) (prefixTokens : TokenPrefix a before committed)
    (room : limit-start ≤ slots) (hl : limit ≤ a.n) (c : Config)
    (facts : FullTemplateState a before start limit scratch slots c cursor frames model) :
    ∃ vs t, Checked lexerS3 a (.seq templateLoopCode templateAfterCode) c .returned vs t ∧
      TemplateReturn start limit vs ∧ ∃ model, FullTemplateRelation a before scratch slots t.frame t.state model := by
  let whileBase := {c with todo := .stmt templateAfterCode :: c.todo}
  let initial := {c with todo := .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode none :: whileBase.todo}
  have header : FullTemplateHeader a before start limit scratch slots whileBase.todo initial :=
    ⟨cursor,frames,model,none,facts,rfl,Or.inl rfl⟩
  obtain ⟨t,path,post⟩ := SafePath.by_rank lexerS3 a
    (FullTemplateHeader a before start limit scratch slots whileBase.todo) (fun c => limit+1-quoteCurrent c)
    (FullTemplateDone a before start limit scratch slots whileBase.todo)
    (template_header_progress_full source tokens live tailRoom prefixTokens room hl whileBase.todo) initial header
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


#print axioms template_loop_and_after_full
end S6.Pilot
