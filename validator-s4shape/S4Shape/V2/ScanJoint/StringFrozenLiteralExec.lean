import S4Shape.V2.ScanJoint.StringReturnSyntax

-- The frozen proof uses CoreRules' distinct Flow and Checked types; this
-- wrapper preserves those existing constructors instead of transporting executions.
-- @ref LLP 0002.003#118-s4-the-route — retain the literal return task when replaying the finite string body, using the existing read interpreter for normal prefixes.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral.Frozen
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem literal_read_exec (p : Program) (a : EntryInput) (code : Stmt) (c : Config)
    (shape : c.frame.bindings.map (·.decl) = locals) (distinct : CellDistinct c.frame)
    (agree : Agrees c.frame c.state env)
    (lens : ∀ n, Sound (lengths n) (Validator.Showcase.FragmentV1.eval c.frame c.state (.len n)))
    (reads : FetchSound p a c.frame c.state.mem c.state.initialized fetch)
    (literal : returnsFour code = true)
    (run : execControl (controlReadAtom locals readonly lengths fetch) locals readonly lengths env code =
      .ok (env',.returned vs)) :
    ∃ t, Checked p a code c .returned vs t ∧ t.frame = c.frame ∧
      Hoare.CoreRules.ReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env' ∧
      ∃ rest, t.todo = .stmt (.ret [.lit (u32 4)]) :: rest := by
  induction code generalizing c env env' vs with
  | seq left right ihl ihr =>
    obtain ⟨⟨middleEnv,flow⟩,first,second⟩ := bind_ok.mp run
    have leftLiteral := (Bool.and_eq_true_iff.mp literal).1
    have rightLiteral := (Bool.and_eq_true_iff.mp literal).2
    cases flow with
    | returned values =>
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq,Flow.returned.injEq] at second
      obtain ⟨rfl,rfl⟩ := second
      obtain ⟨t,checked,frame,effect,after_,pending⟩ := ihl
        {c with todo := .stmt right :: c.todo} shape distinct agree lens reads leftLiteral first
      exact ⟨t,checked_seq_exit checked (by intro h; cases h),frame,effect,after_,pending⟩
    | normal =>
      obtain ⟨middle,checked,frame,effect,after_,_⟩ := execControlRead_sound p a left
        {c with todo := .stmt right :: c.todo} shape distinct agree lens reads first
      have memory : middle.state.mem = c.state.mem := effect.1.2.1
      have initialized : middle.state.initialized = c.state.initialized := effect.1.2.2.1
      obtain ⟨t,checked',frame',effect',after_',pending⟩ := ihr
        {middle with todo := c.todo} (by simpa only [frame] using shape)
        (by simpa only [frame] using distinct) after_
        (by simpa only [frame,Validator.Showcase.FragmentV1.eval] using lens)
        (by simpa only [frame,memory,initialized] using reads) rightLiteral second
      exact ⟨t,checked_seq checked checked',frame'.trans frame,
        (Hoare.CoreRules.readEffectSystem readonly).trans effect (by simpa only [frame] using effect'),after_',pending⟩
    | breakLoop | continueLoop => simp [Pure.pure,Except.pure] at second
  | ite prep condition yes no ihp ihy ihn =>
    obtain ⟨⟨middleEnv,flow⟩,first,second⟩ := bind_ok.mp run
    cases flow with
    | returned values | breakLoop | continueLoop => simp at second
    | normal =>
      obtain ⟨value,evaluated,second⟩ := bind_ok.mp second
      obtain ⟨flag,boolean,second⟩ := bind_ok.mp second
      obtain ⟨middle,checked,frame,effect,after_,_⟩ := execControlRead_sound p a prep
        {c with todo := .branch condition yes no :: c.todo} shape distinct agree lens reads first
      have memory : middle.state.mem = c.state.mem := effect.1.2.1
      have initialized : middle.state.initialized = c.state.initialized := effect.1.2.2.1
      have test : evalBool middle.frame middle.state condition = .ok flag := by
        unfold evalBool
        rw [eval_sound after_ (by simpa only [frame,Validator.Showcase.FragmentV1.eval] using lens) condition value evaluated]
        simpa only [Bind.bind,Except.bind] using boolean
      have branch : ∃ t, Checked p a (if flag then yes else no) {middle with todo := c.todo} .returned vs t ∧
          t.frame = middle.frame ∧ Hoare.CoreRules.ReadEffect readonly middle.frame middle.state t.state ∧
          Agrees t.frame t.state env' ∧ ∃ rest, t.todo = .stmt (.ret [.lit (u32 4)]) :: rest := by
        cases flag
        · exact ihn {middle with todo := c.todo} (by simpa only [frame] using shape)
            (by simpa only [frame] using distinct) after_
            (by simpa only [frame,Validator.Showcase.FragmentV1.eval] using lens)
            (by simpa only [frame,memory,initialized] using reads)
            (Bool.and_eq_true_iff.mp literal).2 second
        · exact ihy {middle with todo := c.todo} (by simpa only [frame] using shape)
            (by simpa only [frame] using distinct) after_
            (by simpa only [frame,Validator.Showcase.FragmentV1.eval] using lens)
            (by simpa only [frame,memory,initialized] using reads)
            (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp literal).1).2 second
      obtain ⟨t,checked',frame',effect',after_',pending⟩ := branch
      exact ⟨t,checked_ite condition checked test checked',frame'.trans frame,
        (Hoare.CoreRules.readEffectSystem readonly).trans effect (by simpa only [frame] using effect'),after_',pending⟩
  | ret expressions =>
    obtain ⟨values,evaluated,result⟩ := bind_ok.mp run
    simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq,Flow.returned.injEq] at result
    obtain ⟨rfl,rfl⟩ := result
    have same := literal_four_sound literal
    exact ⟨_,checked_return p a c (evalList_sound agree lens expressions _ evaluated),rfl,
      (Hoare.CoreRules.readEffectSystem readonly).localUpdate (LocalEffect.refl _ readonly _),agree,c.todo,by simp only [same]⟩
  | skip | breakLoop | continueLoop => simp [execControl,Pure.pure,Except.pure] at run
  | assign dst expression =>
    obtain ⟨value,evaluated,rest⟩ := bind_ok.mp run
    obtain ⟨decl,found,rest⟩ := bind_ok.mp rest
    split at rest <;> try contradiction
    split at rest <;> simp_all [Pure.pure,Except.pure]
  | guard expression site code | fact expression | invariant expression =>
    obtain ⟨_,bad⟩ := control_bool_ok run
    cases bad
  | load dst buffer index field site =>
    obtain ⟨valueIndex,evaluated,rest⟩ := bind_ok.mp run
    obtain ⟨index,indexed,rest⟩ := bind_ok.mp rest
    obtain ⟨value,fetched,rest⟩ := bind_ok.mp rest
    obtain ⟨decl,found,rest⟩ := bind_ok.mp rest
    split at rest <;> try contradiction
    split at rest <;> simp_all [Pure.pure,Except.pure]
  | _ => contradiction

#print axioms literal_read_exec
end S4Shape.V2.ScanJoint.Quoted.StringLiteral.Frozen
