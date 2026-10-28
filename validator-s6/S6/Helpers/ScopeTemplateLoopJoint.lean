import S6.Helpers.ScopeTemplateBodyJoint

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact template replay retains actual source permissions.
namespace S6.Pilot.ScopeTemplate
open Validator Validator.Showcase.FragmentV1
open Hoare Hoare.Symbolic
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
variable {loans : List String} [ClearLoans loans]
set_option maxHeartbeats 6000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before : Config} {start limit committed scratch slots cursor frames : Nat} {model : Depths}

def sourceTemplateLoop : Surface.Stmt := .annotatedLoop
  (.binary .lt (.var "i") (.var "limit")) [templateCursorInv,templateFramesInv] templateRank templateBody

def sourceTemplatePrevious (previous : Option (List Nat)) : Option Int :=
  (previous.bind List.head?).map (fun n => (n : Int))

theorem source_template_previous_valid {previous : Option (List Nat)} {measure : Nat}
    (h : previous = none ∨ ∃ old, previous = some [old] ∧ measure < old) :
    (decide ((measure : Int) < 0) ||
      (sourceTemplatePrevious previous).any (fun old => (measure : Int) >= old)) = false := by
  rcases h with rfl | ⟨old,rfl,smaller⟩ <;> simp [sourceTemplatePrevious]
  all_goals omega

def TemplateLoopSource (previous : Option (List Nat)) (ctx : Surface.Context)
    (result : Option (BitVec 64)) (final : Surface.Context) : Prop :=
  ∃ mode : Surface.Flow,
    ((mode = .normal ∧ result = none) ∨ mode = .returned (.optionSize result)) ∧
    LoopReplay (loans := loans) layouts templateProgram (.binary .lt (.var "i") (.var "limit"))
      [templateCursorInv,templateFramesInv] templateRank templateBody [] (sourceTemplatePrevious previous)
      ctx mode final

/-- Close the actual source loop and its final None expression. The prefix
certificate quantifies over the caller's suffix and all valid readonly names. -/
theorem template_loop_source_completion
    (invariants : PureClauses (loans := loans) layouts templateProgram ctx [templateCursorInv,templateFramesInv])
    (run : TemplateLoopSource (loans := loans) none ctx result final) :
    TemplateCompletion (loans := loans) layouts templateProgram [sourceTemplateLoop,.result .noneSize]
      ctx (.returned (.optionSize result)) final := by
  intro readonly safe
  obtain ⟨mode,compatible,execution⟩ := run
  obtain ⟨afterReadonly,afterSafe,path⟩ := execution readonly safe [.result .noneSize]
  refine ⟨afterReadonly,afterSafe,?_⟩
  apply BodyPath.annotatedLoop (fun clause member => invariants clause member readonly)
  apply path
  rcases compatible with ⟨normal,rfl⟩ | returned
  · rw [normal]
    exact BodyPath.result ((PureValue.noneSize (loans := loans)) afterReadonly)
  · rw [returned]
    exact ⟨rfl,rfl⟩

private theorem joint_todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) : {c with todo := todo} = c := by
  cases c; simp_all

theorem template_header_joint (source : Source a before) (tokens : Tokens a before) (live : Live before)
    (tailRoom : TemplateTail a committed scratch slots) (prefixTokens : TokenPrefix a before committed)
    (room : limit-start ≤ slots) (hl : limit ≤ a.n) (tail : List Task)
    (c : Config) (ctx : Surface.Context)
    (facts : FullTemplateState a before start limit scratch slots c cursor frames model)
    (h : TemplateSourceHeader a c ctx start limit scratch frames cursor)
    (htodo : c.todo = .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail)
    (hprevious : previous = none ∨ ∃ old, previous = some [old] ∧ limit+1-cursor < old) :
    ∃ result t final, SafePath lexerS3 a c t ∧
      ((t.todo = tail ∧ result = none) ∨ PendingReturn (optionSizeValues result) t) ∧
      TemplateReturn start limit (optionSizeValues result) ∧
      (∃ model, FullTemplateRelation a before scratch slots t.frame t.state model) ∧
      TemplateLoopSource (loans := loans) previous ctx result final ∧
      t.state.mem = final.heap.mem ∧ t.state.initialized = final.heap.initialized := by
  generalize rankEq : limit+1-cursor = rank
  induction rank using Nat.strongRecOn generalizing c ctx cursor frames model previous with
  | ind rank ih =>
    have inv := facts.inv
    have hs := inv.1
    have hc := inv.2.1
    have hp := inv.2.2.1
    have hf := inv.2.2.2.1
    have hstart : start ≤ limit := by omega
    have hn : a.n ≤ 16777214 := source.1.1.1
    have sourceC := template_relation_source source facts.rel.1
    have tokensC := template_relation_tokens tokens facts.rel.1
    have sourceTest := pure_template_test (loans := loans) sourceC h hc hl
    have sourceRank := pure_template_rank (loans := loans) sourceC h hc hl
    have sourceInteger := size_asInt (limit+1-cursor) (by omega)
    have sourcePrevious := source_template_previous_valid hprevious
    let prepBase := {c with todo := .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail}
    have headStep := step_loopHead (prep := templatePrepCode) (cond := templateCondCode) (body := templateBodyCode)
      (previous := previous) lexerS3 {c with todo := tail} (template_invariants sourceC tokensC facts.inputs hc hl hstart hp hf)
    change step lexerS3 {c with todo := .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail} =
      .next {prepBase with todo := .stmt templatePrepCode :: prepBase.todo} at headStep
    rw [joint_todo_eta htodo] at headStep
    have headPath := SafePath.todoStep lexerS3 a c headStep
    obtain ⟨middle,prep,hframe,relMiddle,agreeMiddle,_⟩ := template_exec_sound_full (c := prepBase) (env := (quoteEnv start limit scratch frames cursor,model))
      source tokens live tailRoom prefixTokens hl facts.shape facts.distinct facts.rel facts.scope (agrees_of_inputs facts.inputs)
      (template_prep_exec a before.state.mem start limit scratch slots frames cursor model)
    have middleFacts : FullTemplateState a before start limit scratch slots middle cursor frames model :=
      ⟨by simpa only [hframe] using facts.shape,by simpa only [CellDistinct,hframe] using facts.distinct,
        relMiddle,(checked_callers (c := prepBase) prep).trans facts.scope,
        template_known_inputs agreeMiddle (template_prep_known start limit scratch frames cursor),inv⟩
    have heaps := full_frames_unique facts.rel.2 relMiddle.2
    have mh : TemplateSourceHeader a middle ctx start limit scratch frames cursor :=
      (TemplateBindings.of_header h).header (h.memory.trans heaps.1) (h.initialized.trans heaps.2)
    have prefix_ := headPath.trans (prep.safePath hframe)
    have hmiddle : middle.todo = .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail := by
      cases prep.segment with | normal path rest scope => exact rest
    have test := template_test_full middleFacts agreeMiddle source tokens hl
    by_cases more : cursor < limit
    · have htest : evalBool middle.frame middle.state templateCondCode = .ok true := by simpa [more] using test
      have stest : PureValue (loans := loans) layouts templateProgram ctx (.binary .lt (.var "i") (.var "limit")) (.bool true) :=
        sourceTest.trans (by rw [show decide (cursor < limit) = true from decide_eq_true more])
      let measure := limit+1-cursor
      let bodyBase := {middle with todo := .loopNext templatePrepCode templateCondCode templateAnnCode templateBodyCode [measure] :: tail}
      have testStep := step_loopTest_true (prep := templatePrepCode) (cond := templateCondCode) (body := templateBodyCode)
        (previous := previous) lexerS3 {middle with todo := tail} measure htest (by rfl)
        (template_rankchecks (template_relation_source source relMiddle.1) (template_relation_tokens tokens relMiddle.1)
          middleFacts.inputs hc hl hstart hp hf) (by rfl) (by rfl)
        (template_rank_value (template_relation_source source relMiddle.1) (template_relation_tokens tokens relMiddle.1) middleFacts.inputs hc hl)
        (by dsimp [measure]; omega) hprevious
      change step lexerS3 {middle with todo := .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail} =
        .next {bodyBase with todo := .stmt templateBodyCode :: bodyBase.todo} at testStep
      rw [joint_todo_eta hmiddle] at testStep
      have testPath := SafePath.todoStep lexerS3 a middle testStep
      have bodyWitness := template_body_joint (loans := loans) (template_relation_source source relMiddle.1) (template_relation_tokens tokens relMiddle.1)
        mh (template_relation_source_same source relMiddle.1) tailRoom
        (template_path_bounds source inv tailRoom room more hl) inv relMiddle.2
      cases bodyWitness with
      | returned result env newModel exec ret sourceRun =>
        obtain ⟨last,body,lastFrame,lastRel,_,_⟩ := template_exec_sound_full (c := bodyBase) (env := (quoteEnv start limit scratch frames cursor,model))
          source tokens live tailRoom prefixTokens hl middleFacts.shape middleFacts.distinct middleFacts.rel middleFacts.scope
          (agrees_of_inputs middleFacts.inputs) exec
        obtain ⟨final,sourceBody,full⟩ := sourceRun
        have equal := full_frames_unique lastRel.2 full
        refine ⟨result,last,final,prefix_.trans (testPath.trans (body.safePath lastFrame)),
          Or.inr body.pending_return,ret,⟨newModel,lastRel⟩,?_,equal⟩
        exact ⟨.returned (.optionSize result),Or.inr rfl,
          LoopReplay.return_ (loans := loans) stest sourceRank sourceInteger sourcePrevious sourceBody⟩
      | next next count newModel continues env exec known nextInv advanced sourceRun =>
        obtain ⟨last,body,lastFrame,lastRel,lastAgree,stack⟩ := template_exec_sound_full (c := bodyBase) (env := (quoteEnv start limit scratch frames cursor,model))
          source tokens live tailRoom prefixTokens hl middleFacts.shape middleFacts.distinct middleFacts.rel middleFacts.scope
          (agrees_of_inputs middleFacts.inputs) exec
        obtain ⟨sourceLast,sourceBody,sourceBindings,full⟩ := sourceRun
        have equal := full_frames_unique full lastRel.2
        have lastFacts : FullTemplateState a before start limit scratch slots last next count newModel :=
          ⟨by simpa only [lastFrame] using middleFacts.shape,
            by simpa only [CellDistinct,lastFrame] using middleFacts.distinct,lastRel,
            (checked_callers (c := bodyBase) body).trans middleFacts.scope,
            template_known_inputs lastAgree known,nextInv⟩
        let nextConfig := {last with todo := .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode (some [measure]) :: tail}
        have transfer : SafePath lexerS3 a last nextConfig := by
          cases continues with
          | false =>
            have pending : last.todo = .loopNext templatePrepCode templateCondCode templateAnnCode templateBodyCode [measure] :: tail := by
              cases body.segment with | normal path rest scope => exact rest
            have stepNext := step_loopNext (prep := templatePrepCode) (cond := templateCondCode) (ann := templateAnnCode)
              (body := templateBodyCode) (rank := [measure]) lexerS3 {last with todo := tail}
            change step lexerS3 {last with todo := .loopNext templatePrepCode templateCondCode templateAnnCode templateBodyCode [measure] :: tail} = .next nextConfig at stepNext
            rw [joint_todo_eta pending] at stepNext
            exact SafePath.todoStep lexerS3 a last stepNext
          | true =>
            obtain ⟨rest,pending⟩ : ∃ rest, last.todo = .stmt .continueLoop :: rest := by
              cases body.segment with | continueLoop path pending scope => exact ⟨_,pending⟩
            have exit_ : loopExit true rest = .ok (.loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode (some [measure]) :: tail) := by
              simpa [bodyBase,pending,loopExit,Pure.pure,Except.pure] using stack true
            have stepContinue := step_continueLoop lexerS3 last exit_
            rw [joint_todo_eta pending] at stepContinue
            exact SafePath.todoStep lexerS3 a last stepContinue
        have lastHeader : TemplateSourceHeader a nextConfig sourceLast start limit scratch count next := sourceBindings.header equal.1 equal.2
        have nextRank : limit+1-next < rank := by have nh := nextInv.2.1; omega
        have previous : some [measure] = none ∨ ∃ old, some [measure] = some [old] ∧ limit+1-next < old :=
          Or.inr ⟨measure,rfl,by dsimp [measure]; have nh := nextInv.2.1; omega⟩
        obtain ⟨result,t,final,path,post,ret,rel,sourceRest,mem,init⟩ :=
          ih (limit+1-next) nextRank nextConfig sourceLast lastFacts lastHeader rfl previous rfl
        refine ⟨result,t,final,prefix_.trans (testPath.trans ((body.safePath lastFrame).trans (transfer.trans path))),post,ret,rel,?_,mem,init⟩
        obtain ⟨mode,compatible,execution⟩ := sourceRest
        refine ⟨mode,compatible,?_⟩
        have nextSource : Source a nextConfig := template_relation_source source lastRel.1
        exact LoopReplay.next (loans := loans) stest sourceRank sourceInteger sourcePrevious sourceBody
          (by cases continues with | false => exact Or.inl rfl | true => exact Or.inr rfl)
          (pure_template_invariants (loans := loans) nextSource lastHeader nextInv.2.1 hl hstart nextInv.2.2.1 nextInv.2.2.2.1)
          execution
    · have htest : evalBool middle.frame middle.state templateCondCode = .ok false := by simpa [more] using test
      have stepFalse := step_loopTest_false (prep := templatePrepCode) (ann := templateAnnCode) (body := templateBodyCode)
        (previous := previous) lexerS3 {middle with todo := tail} htest
      change step lexerS3 {middle with todo := .loopTest templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail} =
        .next {middle with todo := tail} at stepFalse
      rw [joint_todo_eta hmiddle] at stepFalse
      refine ⟨none,{middle with todo := tail},ctx,prefix_.trans (SafePath.todoStep lexerS3 a middle stepFalse),
        Or.inl ⟨rfl,rfl⟩,Or.inl rfl,⟨model,relMiddle⟩,?_,mh.memory.symm,mh.initialized.symm⟩
      exact ⟨.normal,Or.inl ⟨rfl,rfl⟩,
        LoopReplay.stop (loans := loans) (sourceTest.trans (by rw [show decide (cursor < limit) = false from decide_eq_false more])) (TemplateReplay.nil (loans := loans))⟩

#print axioms template_header_joint

theorem template_loop_and_after_joint (source : Source a before) (tokens : Tokens a before) (live : Live before)
    (tailRoom : TemplateTail a committed scratch slots) (prefixTokens : TokenPrefix a before committed)
    (room : limit-start ≤ slots) (hl : limit ≤ a.n) (c : Config) (ctx : Surface.Context)
    (facts : FullTemplateState a before start limit scratch slots c cursor frames model)
    (h : TemplateSourceHeader a c ctx start limit scratch frames cursor) :
    ∃ result t final, Checked lexerS3 a (.seq templateLoopCode templateAfterCode) c .returned (optionSizeValues result) t ∧
      TemplateCompletion (loans := loans) layouts templateProgram [sourceTemplateLoop,.result .noneSize] ctx (.returned (.optionSize result)) final ∧
      (∃ model, FullTemplateRelation a before scratch slots t.frame t.state model) ∧
      t.state.mem = final.heap.mem ∧ t.state.initialized = final.heap.initialized := by
  let whileBase := {c with todo := .stmt templateAfterCode :: c.todo}
  let initial := {c with todo := .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode none :: whileBase.todo}
  obtain ⟨result,t,final,path,post,_,rel,sourceRun,mem,init⟩ := template_header_joint (loans := loans) source tokens live tailRoom prefixTokens room hl
    whileBase.todo initial ctx facts ((TemplateBindings.of_header h).header h.memory h.initialized) rfl (Or.inl rfl)
  have inv := facts.inv
  have fullSource : Source a c := template_relation_source source facts.rel.1
  have annotations := pure_template_invariants (loans := loans) fullSource h inv.2.1 hl (by have hp := inv.2.2.1; have hf := inv.2.2.2.1; omega)
    inv.2.2.1 inv.2.2.2.1
  have sourceCompletion := template_loop_source_completion (loans := loans) annotations sourceRun
  obtain ⟨n,hp,hs,hm,hf,hcall⟩ := path
  have pathWhile : Steps lexerS3 (n+1) {whileBase with todo := .stmt templateLoopCode :: whileBase.todo} t :=
    .cons (step_while lexerS3 whileBase templatePrepCode templateBodyCode templateCondCode templateAnnCode) hp
  have safeWhile : AccessSafe lexerS3 a (n+1) {whileBase with todo := .stmt templateLoopCode :: whileBase.todo} := by
    unfold templateLoopCode
    rw [AccessSafe,step_while]
    exact ⟨Or.inl rfl,hs⟩
  rcases post with ⟨rest,rfl⟩ | pendingReturn
  · have loop : Checked lexerS3 a templateLoopCode whileBase .normal [] t :=
      ⟨n+1,.normal pathWhile rest hcall,safeWhile,hm⟩
    let last := {t with todo := .stmt templateAfterCode :: c.todo}
    have after : Checked lexerS3 a templateAfterCode {t with todo := c.todo} .returned [.bool false,u64 0] last :=
      checked_return lexerS3 a _ (by rfl)
    exact ⟨none,last,final,checked_seq loop after,sourceCompletion,rel,mem,init⟩
  · obtain ⟨es,rest,pending,values⟩ := pendingReturn
    have loop : Checked lexerS3 a templateLoopCode whileBase .returned (optionSizeValues result) t :=
      ⟨n+1,.returned pathWhile pending hcall values,safeWhile,hm⟩
    exact ⟨result,t,final,checked_seq_exit loop (by intro h; cases h),sourceCompletion,rel,mem,init⟩

#print axioms template_loop_and_after_joint
end S6.Pilot.ScopeTemplate

#print axioms S6.Pilot.ScopeTemplate.joint_todo_eta
