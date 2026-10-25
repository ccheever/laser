import Validator.Showcase.FragmentV1Rules.ScopedControl

/-!
[inferred] C1's structured and tracked rules combined with a fixed caller stack.
The model is proof-side data, separate from the program's scalar locals.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked control with evolving scratch state.
-/
namespace Validator.Showcase.FragmentV1.Hoare.Symbolic
variable {σ : Type}
def execTrackedControl (atom : (Env × σ) → Stmt → EvalM ((Env × σ) × Flow)) (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (env : Env × σ) : Stmt → EvalM ((Env × σ) × Flow)
  | .skip => pure (env, .normal)
  | .assign dst e => do
    let v ← eval env.1 lengths e
    let decl ← (locals.find? (·.name == dst)).toExcept "symbolic undeclared destination"
    if dst ∈ readonly then throw "symbolic assignment to protected parameter"
    else if decl.ty.accepts v then pure (((dst,v)::env.1,env.2), .normal)
    else throw "symbolic assignment type mismatch"
  | .seq left right => do
    let (env, out) ← execTrackedControl atom locals readonly lengths env left
    match out with
    | .returned vs => pure (env, .returned vs)
    | .breakLoop => pure (env, .breakLoop)
    | .continueLoop => pure (env, .continueLoop)
    | .normal => execTrackedControl atom locals readonly lengths env right
  | .ite prep cond yes no => do
    let (env, out) ← execTrackedControl atom locals readonly lengths env prep
    match out with
    | .normal =>
      if ← (← eval env.1 lengths cond).asBool then execTrackedControl atom locals readonly lengths env yes
      else execTrackedControl atom locals readonly lengths env no
    | _ => throw "symbolic transfer in conditional preparation"
  | .guard e _ _ => do
    if ← (← eval env.1 lengths e).asBool then pure (env, .normal)
    else throw "symbolic guard failed"
  | .fact fact => do
    if ← (← eval env.1 lengths fact.proposition).asBool then pure (env, .normal)
    else throw "symbolic fact failed"
  | .invariant clause => do
    if ← (← eval env.1 lengths clause.proposition).asBool then pure (env, .normal)
    else throw "symbolic invariant failed"
  | .ret es => do pure (env, .returned (← evalList env.1 lengths es))
  | .breakLoop => pure (env,.breakLoop)
  | .continueLoop => pure (env,.continueLoop)
  | other => atom env other

theorem trackedControl_bool_ok {x : EvalM Value} {env : Env × σ} :
    (do if ← (← x).asBool then pure (env, .normal) else throw msg) =
      (.ok result : EvalM ((Env × σ) × Flow)) →
    (x >>= Value.asBool) = .ok true ∧ result = (env, .normal) := by
  intro h
  rcases bind_ok.mp h with ⟨v,hv,h⟩
  rcases bind_ok.mp h with ⟨flag,hflag,h⟩
  cases flag <;> simp only [Bool.false_eq_true, ↓reduceIte] at h
  · contradiction
  · simp only [Pure.pure, Except.pure, Except.ok.injEq] at h
    exact ⟨by simp [hv, hflag, Bind.bind, Except.bind], h.symm⟩


theorem execTrackedControl_scoped_sound (p : Program) (a : EntryInput) (callers : List Caller)
    (atom : (Env × σ) → Stmt → EvalM ((Env × σ) × Flow))
    (Rel : Frame → State → σ → Prop)
    (preserve : ∀ {f s t g}, LocalEffect f readonly s t → Rel f s g → Rel f t g)
    (atomic : ∀ stmt (env env' : Env × σ) out (c : Config),
      c.frame.bindings.map (·.decl) = locals → CellDistinct c.frame →
      Agrees c.frame c.state env.1 → Rel c.frame c.state env.2 → c.callers = callers →
      (∀ n, Sound (lengths n) (FragmentV1.eval c.frame c.state (.len n))) →
      atom env stmt = .ok (env',out) →
      ∃ t, Checked p a stmt c (out.exit) (out.values) t ∧
        t.frame = c.frame ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 ∧ ExitStack out c t)
    (stmt : Stmt)
    (c : Config) (shape : c.frame.bindings.map (·.decl) = locals)
    (distinct : CellDistinct c.frame) (agree : Agrees c.frame c.state env.1)
    (inv : Rel c.frame c.state env.2) (scope : c.callers = callers)
    (lens : ∀ n, Sound (lengths n) (FragmentV1.eval c.frame c.state (.len n)))
    (run : execTrackedControl atom locals readonly lengths env stmt = .ok (env',out)) :
    ∃ t, Checked p a stmt c (out.exit) (out.values) t ∧
      t.frame = c.frame ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 ∧ ExitStack out c t := by
  induction stmt generalizing c env env' out with
  | skip =>
    simp only [execTrackedControl, Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨c, checked_skip p a c, rfl, inv, agree, trivial⟩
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
          preserve (localEffect_setCell distinct hb hro) inv, agrees_cons agree distinct hb, trivial⟩
      · simp [hro, ht] at run
  | seq left right ihl ihr =>
    rcases bind_ok.mp run with ⟨⟨env₁,out₁⟩,hl,run⟩
    cases out₁ with
    | returned vs =>
      simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      obtain ⟨t,hc,hf,he,ha,hstack⟩ := ihl
        { c with todo := .stmt right :: c.todo } shape distinct agree inv scope lens hl
      exact ⟨t, checked_seq_exit hc (by intro h; cases h), hf, he, ha, trivial⟩
    | breakLoop =>
      simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      obtain ⟨t,hc,hf,he,ha,hstack⟩ := ihl
        { c with todo := .stmt right :: c.todo } shape distinct agree inv scope lens hl
      exact ⟨t, checked_seq_exit hc (by intro h; cases h), hf, he, ha, hstack⟩
    | continueLoop =>
      simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      obtain ⟨t,hc,hf,he,ha,hstack⟩ := ihl
        { c with todo := .stmt right :: c.todo } shape distinct agree inv scope lens hl
      exact ⟨t, checked_seq_exit hc (by intro h; cases h), hf, he, ha, hstack⟩
    | normal =>
      obtain ⟨middle,hc,hf,he,ha,hstack⟩ := ihl
        { c with todo := .stmt right :: c.todo } shape distinct agree inv scope lens hl
      obtain ⟨t,hc',hf',he',ha',hstack'⟩ := ihr { middle with todo := c.todo }
        (by simpa [hf] using shape) (by simpa [hf] using distinct) ha he
        ((checked_callers hc).trans scope) (by simpa only [hf, FragmentV1.eval] using lens) run
      exact ⟨t, checked_seq hc hc', hf'.trans hf,
        he', ha', hstack'⟩
  | ite prep cond yes no ihp ihy ihn =>
    rcases bind_ok.mp run with ⟨⟨env₁,out₁⟩,hp,run⟩
    cases out₁ with
    | returned vs | breakLoop | continueLoop => contradiction
    | normal =>
      rcases bind_ok.mp run with ⟨v,hv,run⟩
      rcases bind_ok.mp run with ⟨flag,hflag,run⟩
      obtain ⟨middle,hc,hf,he,ha,hstack⟩ := ihp
        { c with todo := .branch cond yes no :: c.todo } shape distinct agree inv scope lens hp
      have hcond : evalBool middle.frame middle.state cond = .ok flag := by
        unfold evalBool
        rw [eval_sound ha (by simpa only [hf, FragmentV1.eval] using lens) cond v hv]
        simpa only [Bind.bind, Except.bind] using hflag
      have hbranch : ∃ t, Checked p a (if flag then yes else no)
          { middle with todo := c.todo } (out.exit) (out.values) t ∧
          t.frame = middle.frame ∧ Rel t.frame t.state env'.2 ∧
          Agrees t.frame t.state env'.1 ∧ ExitStack out { middle with todo := c.todo } t := by
        cases flag
        · exact ihn { middle with todo := c.todo } (by simpa [hf] using shape)
            (by simpa [hf] using distinct) ha he ((checked_callers hc).trans scope) (by simpa only [hf, FragmentV1.eval] using lens) run
        · exact ihy { middle with todo := c.todo } (by simpa [hf] using shape)
            (by simpa [hf] using distinct) ha he ((checked_callers hc).trans scope) (by simpa only [hf, FragmentV1.eval] using lens) run
      obtain ⟨t,hc',hf',he',ha',hstack'⟩ := hbranch
      exact ⟨t, checked_ite cond hc hcond hc', hf'.trans hf,
        he', ha', hstack'⟩
  | guard e site code =>
    obtain ⟨hbool,he⟩ := trackedControl_bool_ok run
    cases he
    have ht : evalBool c.frame c.state e = .ok true :=
      (eval_sound agree lens e).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_guard p a c ht, rfl, inv, agree, trivial⟩
  | fact fact =>
    obtain ⟨hbool,he⟩ := trackedControl_bool_ok run
    cases he
    have ht : evalBool c.frame c.state fact.proposition = .ok true :=
      (eval_sound agree lens fact.proposition).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_fact p a c fact ht, rfl, inv, agree, trivial⟩
  | invariant clause =>
    obtain ⟨hbool,he⟩ := trackedControl_bool_ok run
    cases he
    have ht : evalBool c.frame c.state clause.proposition = .ok true :=
      (eval_sound agree lens clause.proposition).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_invariant p a c clause ht, rfl, inv, agree, trivial⟩
  | ret es =>
    rcases bind_ok.mp run with ⟨vs,hvs,run⟩
    simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨_, checked_return p a c (evalList_sound agree lens es vs hvs), rfl,
      inv, agree, trivial⟩
  | breakLoop =>
    simp only [execTrackedControl,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨{ c with todo := .stmt .breakLoop :: c.todo },
      ⟨0,.breakLoop (.refl _) rfl rfl,trivial,immutable_refl p a _⟩,rfl,
      inv,agree,fun _ => rfl⟩
  | continueLoop =>
    simp only [execTrackedControl,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨{ c with todo := .stmt .continueLoop :: c.todo },
      ⟨0,.continueLoop (.refl _) rfl rfl,trivial,immutable_refl p a _⟩,rfl,
      inv,agree,fun _ => rfl⟩
  | _ => exact atomic _ env env' out c shape distinct agree inv scope lens run

#print axioms execTrackedControl_scoped_sound
end Validator.Showcase.FragmentV1.Hoare.Symbolic
