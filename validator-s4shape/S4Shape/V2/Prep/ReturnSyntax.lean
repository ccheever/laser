import Validator.Showcase.FragmentV1Rules.ScopedControl

-- @ref LLP 0002.003#118-s4-the-route — retain the actual return expression selected by the existing symbolic source execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

def returnsAllowed (allowed : List Expr → Bool) : Stmt → Bool
  | .seq a b => returnsAllowed allowed a && returnsAllowed allowed b
  | .ite prep _ yes no => returnsAllowed allowed prep && returnsAllowed allowed yes && returnsAllowed allowed no
  | .while prep _ _ body => returnsAllowed allowed prep && returnsAllowed allowed body
  | .ret es => allowed es
  | _ => true

def ReturnHead (allowed : List Expr → Bool) (flow : Flow) (t : Config) : Prop :=
  match flow with
  | .returned _ => ∃ es rest, t.todo = .stmt (.ret es) :: rest ∧ allowed es = true
  | _ => True

theorem execControl_return_sound (p : Program) (a : EntryInput) (callers : List Caller) (allowed : List Expr → Bool)
    (atom : Env → Stmt → EvalM (Env × Flow))
    (Eff : Frame → State → State → Prop) (effects : EffectSystem readonly Eff)
    (Inv : Frame → State → Prop)
    (preserve : ∀ {f s t}, Eff f s t → Inv f s → Inv f t)
    (atomic : ∀ stmt env env' out (c : Config),
      c.frame.bindings.map (·.decl) = locals → CellDistinct c.frame →
      Agrees c.frame c.state env → Inv c.frame c.state → c.callers = callers →
      (∀ n, Sound (lengths n) (Validator.Showcase.FragmentV1.eval c.frame c.state (.len n))) →
      atom env stmt = .ok (env',out) → returnsAllowed allowed stmt = true →
      ∃ t, Checked p a stmt c (out.exit) (out.values) t ∧
        t.frame = c.frame ∧ Eff c.frame c.state t.state ∧ Agrees t.frame t.state env' ∧ ExitStack out c t ∧ ReturnHead allowed out t)
    (stmt : Stmt) (cert : returnsAllowed allowed stmt = true)
    (c : Config) (shape : c.frame.bindings.map (·.decl) = locals)
    (distinct : CellDistinct c.frame) (agree : Agrees c.frame c.state env)
    (inv : Inv c.frame c.state) (scope : c.callers = callers)
    (lens : ∀ n, Sound (lengths n) (Validator.Showcase.FragmentV1.eval c.frame c.state (.len n)))
    (run : execControl atom locals readonly lengths env stmt = .ok (env',out)) :
    ∃ t, Checked p a stmt c (out.exit) (out.values) t ∧
      t.frame = c.frame ∧ Eff c.frame c.state t.state ∧ Agrees t.frame t.state env' ∧ ExitStack out c t ∧ ReturnHead allowed out t := by
  induction stmt generalizing c env env' out with
  | skip =>
    simp only [execControl, Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨c, checked_skip p a c, rfl, effects.localUpdate (LocalEffect.refl _ readonly _), agree, trivial,trivial⟩
  | assign dst e =>
    rcases bind_ok.mp run with ⟨v,hv,run⟩
    rcases bind_ok.mp run with ⟨decl,hd,run⟩
    have hdecl : locals.find? (·.name == dst) = some decl := by
      cases he : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
    obtain ⟨b,hb,hbd⟩ := binding_of_decl shape hdecl
    by_cases hro : dst ∈ readonly
    · simp [hro] at run
    · by_cases ht : decl.ty.accepts v = true
      · simp only [hro, ↓reduceIte, ht, Pure.pure, Except.pure, Except.ok.injEq,
          Prod.mk.injEq] at run
        rcases run with ⟨rfl,rfl⟩
        have hw : c.frame.write c.state dst v = .ok (c.state.setCell b.cell v) := by
          simp [Frame.write, hb, hbd, ht, Bind.bind, Except.bind, Pure.pure, Except.pure]
        exact ⟨{ c with state := c.state.setCell b.cell v },
          checked_assign p a c (eval_sound agree lens e v hv) hw, rfl,
          effects.localUpdate (localEffect_setCell distinct hb hro), agrees_cons agree distinct hb, trivial,trivial⟩
      · simp [hro, ht] at run
  | seq left right ihl ihr =>
    have cert : returnsAllowed allowed left = true ∧ returnsAllowed allowed right = true := by
      simpa only [returnsAllowed,Bool.and_eq_true] using cert
    rcases bind_ok.mp run with ⟨⟨env₁,out₁⟩,hl,run⟩
    cases out₁ with
    | returned vs =>
      simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      obtain ⟨t,hc,hf,he,ha,hstack,hreturn⟩ := ihl cert.1
        { c with todo := .stmt right :: c.todo } shape distinct agree inv scope lens hl
      exact ⟨t, checked_seq_exit hc (by intro h; cases h), hf, he, ha, trivial,hreturn⟩
    | breakLoop =>
      simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      obtain ⟨t,hc,hf,he,ha,hstack,hreturn⟩ := ihl cert.1
        { c with todo := .stmt right :: c.todo } shape distinct agree inv scope lens hl
      exact ⟨t, checked_seq_exit hc (by intro h; cases h), hf, he, ha, hstack,hreturn⟩
    | continueLoop =>
      simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      obtain ⟨t,hc,hf,he,ha,hstack,hreturn⟩ := ihl cert.1
        { c with todo := .stmt right :: c.todo } shape distinct agree inv scope lens hl
      exact ⟨t, checked_seq_exit hc (by intro h; cases h), hf, he, ha, hstack,hreturn⟩
    | normal =>
      obtain ⟨middle,hc,hf,he,ha,hstack,hreturn⟩ := ihl cert.1
        { c with todo := .stmt right :: c.todo } shape distinct agree inv scope lens hl
      obtain ⟨t,hc',hf',he',ha',hstack',hreturn'⟩ := ihr cert.2 { middle with todo := c.todo }
        (by simpa [hf] using shape) (by simpa [hf] using distinct) ha (by simpa only [hf] using preserve he inv)
        ((checked_callers hc).trans scope) (by simpa only [hf, Validator.Showcase.FragmentV1.eval] using lens) run
      exact ⟨t, checked_seq hc hc', hf'.trans hf,
        effects.trans he (by simpa [hf] using he'), ha', hstack',hreturn'⟩
  | ite prep cond yes no ihp ihy ihn =>
    have cert : (returnsAllowed allowed prep = true ∧ returnsAllowed allowed yes = true) ∧ returnsAllowed allowed no = true := by
      simpa only [returnsAllowed,Bool.and_eq_true] using cert
    rcases bind_ok.mp run with ⟨⟨env₁,out₁⟩,hp,run⟩
    cases out₁ with
    | returned vs | breakLoop | continueLoop => contradiction
    | normal =>
      rcases bind_ok.mp run with ⟨v,hv,run⟩
      rcases bind_ok.mp run with ⟨flag,hflag,run⟩
      obtain ⟨middle,hc,hf,he,ha,hstack,hreturn⟩ := ihp cert.1.1
        { c with todo := .branch cond yes no :: c.todo } shape distinct agree inv scope lens hp
      have hcond : evalBool middle.frame middle.state cond = .ok flag := by
        unfold evalBool
        rw [eval_sound ha (by simpa only [hf, Validator.Showcase.FragmentV1.eval] using lens) cond v hv]
        simpa only [Bind.bind, Except.bind] using hflag
      have hbranch : ∃ t, Checked p a (if flag then yes else no)
          { middle with todo := c.todo } (out.exit) (out.values) t ∧
          t.frame = middle.frame ∧ Eff middle.frame middle.state t.state ∧
          Agrees t.frame t.state env' ∧ ExitStack out { middle with todo := c.todo } t ∧ ReturnHead allowed out t := by
        cases flag
        · exact ihn cert.2 { middle with todo := c.todo } (by simpa [hf] using shape)
            (by simpa [hf] using distinct) ha (by simpa only [hf] using preserve he inv) ((checked_callers hc).trans scope) (by simpa only [hf, Validator.Showcase.FragmentV1.eval] using lens) run
        · exact ihy cert.1.2 { middle with todo := c.todo } (by simpa [hf] using shape)
            (by simpa [hf] using distinct) ha (by simpa only [hf] using preserve he inv) ((checked_callers hc).trans scope) (by simpa only [hf, Validator.Showcase.FragmentV1.eval] using lens) run
      obtain ⟨t,hc',hf',he',ha',hstack',hreturn'⟩ := hbranch
      exact ⟨t, checked_ite cond hc hcond hc', hf'.trans hf,
        effects.trans he (by simpa [hf] using he'), ha', hstack',hreturn'⟩
  | guard e site code =>
    obtain ⟨hbool,he⟩ := control_bool_ok run
    cases he
    have ht : evalBool c.frame c.state e = .ok true :=
      (eval_sound agree lens e).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_guard p a c ht, rfl, effects.localUpdate (LocalEffect.refl _ readonly _), agree, trivial,trivial⟩
  | fact fact =>
    obtain ⟨hbool,he⟩ := control_bool_ok run
    cases he
    have ht : evalBool c.frame c.state fact.proposition = .ok true :=
      (eval_sound agree lens fact.proposition).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_fact p a c fact ht, rfl, effects.localUpdate (LocalEffect.refl _ readonly _), agree, trivial,trivial⟩
  | invariant clause =>
    obtain ⟨hbool,he⟩ := control_bool_ok run
    cases he
    have ht : evalBool c.frame c.state clause.proposition = .ok true :=
      (eval_sound agree lens clause.proposition).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_invariant p a c clause ht, rfl, effects.localUpdate (LocalEffect.refl _ readonly _), agree, trivial,trivial⟩
  | ret es =>
    rcases bind_ok.mp run with ⟨vs,hvs,run⟩
    simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨_, checked_return p a c (evalList_sound agree lens es vs hvs), rfl,
      effects.localUpdate (LocalEffect.refl _ readonly _), agree, trivial,⟨es,c.todo,rfl,cert⟩⟩
  | breakLoop =>
    simp only [execControl,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨{ c with todo := .stmt .breakLoop :: c.todo },
      ⟨0,.breakLoop (.refl _) rfl rfl,trivial,immutable_refl p a _⟩,rfl,
      effects.localUpdate (LocalEffect.refl _ readonly _),agree,(fun _ => rfl),trivial⟩
  | continueLoop =>
    simp only [execControl,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨{ c with todo := .stmt .continueLoop :: c.todo },
      ⟨0,.continueLoop (.refl _) rfl rfl,trivial,immutable_refl p a _⟩,rfl,
      effects.localUpdate (LocalEffect.refl _ readonly _),agree,(fun _ => rfl),trivial⟩
  | _ => exact atomic _ env env' out c shape distinct agree inv scope lens run cert


end S4Shape.Callee
