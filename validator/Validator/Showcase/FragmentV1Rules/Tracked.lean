import Validator.Showcase.FragmentV1Rules.Structured

/-!
[inferred] Symbolic execution with arbitrary proof-side state. The tracked
state is trusted only through the atomic soundness premise; local updates
must preserve the supplied relation with the real machine state. This permits
memory and initialization models without encoding ghosts in program locals.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reusable checked store composition.
-/
namespace Validator.Showcase.FragmentV1.Hoare.Symbolic
def execTracked (atom : (Env × σ) → Stmt → EvalM ((Env × σ) × Option (List Value))) (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (env : Env × σ) : Stmt → EvalM ((Env × σ) × Option (List Value))
  | .skip => pure (env, none)
  | .assign dst e => do
    let v ← eval env.1 lengths e
    let decl ← (locals.find? (·.name == dst)).toExcept "symbolic undeclared destination"
    if dst ∈ readonly then throw "symbolic assignment to protected parameter"
    else if decl.ty.accepts v then pure (((dst,v)::env.1,env.2), none)
    else throw "symbolic assignment type mismatch"
  | .seq left right => do
    let (env, out) ← execTracked atom locals readonly lengths env left
    match out with
    | some vs => pure (env, some vs)
    | none => execTracked atom locals readonly lengths env right
  | .ite prep cond yes no => do
    let (env, out) ← execTracked atom locals readonly lengths env prep
    match out with
    | some _ => throw "symbolic return in conditional preparation"
    | none =>
      if ← (← eval env.1 lengths cond).asBool then execTracked atom locals readonly lengths env yes
      else execTracked atom locals readonly lengths env no
  | .guard e _ _ => do
    if ← (← eval env.1 lengths e).asBool then pure (env, none)
    else throw "symbolic guard failed"
  | .fact fact => do
    if ← (← eval env.1 lengths fact.proposition).asBool then pure (env, none)
    else throw "symbolic fact failed"
  | .invariant clause => do
    if ← (← eval env.1 lengths clause.proposition).asBool then pure (env, none)
    else throw "symbolic invariant failed"
  | .ret es => do pure (env, some (← evalList env.1 lengths es))
  | other => atom env other

variable {σ : Type} {env env' : Env × σ}

theorem tracked_bool_ok {x : EvalM Value} {env : Env × σ} :
    (do if ← (← x).asBool then pure (env, none) else throw msg) =
      (.ok result : EvalM ((Env × σ) × Option (List Value))) →
    (x >>= Value.asBool) = .ok true ∧ result = (env, none) := by
  intro h
  rcases bind_ok.mp h with ⟨v,hv,h⟩
  rcases bind_ok.mp h with ⟨flag,hflag,h⟩
  cases flag <;> simp only [Bool.false_eq_true, ↓reduceIte] at h
  · contradiction
  · simp only [Pure.pure, Except.pure, Except.ok.injEq] at h
    exact ⟨by simp [hv,hflag,Bind.bind,Except.bind],h.symm⟩

theorem execTracked_sound (p : Program) (a : EntryInput)
    (atom : (Env × σ) → Stmt → EvalM ((Env × σ) × Option (List Value)))
    (Rel : Frame → State → σ → Prop)
    (preserve : ∀ {f s t g}, LocalEffect f readonly s t → Rel f s g → Rel f t g)
    (atomic : ∀ stmt (env env' : Env × σ) out (c : Config),
      c.frame.bindings.map (·.decl) = locals → CellDistinct c.frame →
      Agrees c.frame c.state env.1 → Rel c.frame c.state env.2 →
      (∀ n, Sound (lengths n) (FragmentV1.eval c.frame c.state (.len n))) →
      atom env stmt = .ok (env',out) →
      ∃ t, Checked p a stmt c (exitOf out) (valuesOf out) t ∧
        t.frame = c.frame ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1)
    (stmt : Stmt) (c : Config) (shape : c.frame.bindings.map (·.decl) = locals)
    (distinct : CellDistinct c.frame) (agree : Agrees c.frame c.state env.1)
    (inv : Rel c.frame c.state env.2)
    (lens : ∀ n, Sound (lengths n) (FragmentV1.eval c.frame c.state (.len n)))
    (run : execTracked atom locals readonly lengths env stmt = .ok (env',out)) :
    ∃ t, Checked p a stmt c (exitOf out) (valuesOf out) t ∧
      t.frame = c.frame ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 := by
  induction stmt generalizing c env env' out with
  | skip =>
    simp only [execTracked, Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨c, checked_skip p a c, rfl, inv, agree⟩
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
          preserve (localEffect_setCell distinct hb hro) inv, agrees_cons agree distinct hb⟩
      · simp [hro, ht] at run
  | seq left right ihl ihr =>
    rcases bind_ok.mp run with ⟨⟨env₁,out₁⟩,hl,run⟩
    cases out₁ with
    | some vs =>
      simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      obtain ⟨t,hc,hf,he,ha⟩ := ihl
        { c with todo := .stmt right :: c.todo } shape distinct agree inv lens hl
      exact ⟨t, checked_seq_exit hc (by intro h; cases h), hf, he, ha⟩
    | none =>
      obtain ⟨middle,hc,hf,he,ha⟩ := ihl
        { c with todo := .stmt right :: c.todo } shape distinct agree inv lens hl
      obtain ⟨t,hc',hf',he',ha'⟩ := ihr { middle with todo := c.todo }
        (by simpa [hf] using shape) (by simpa [hf] using distinct) ha he
        (by simpa only [hf, FragmentV1.eval] using lens) run
      exact ⟨t, checked_seq hc hc', hf'.trans hf,
        he', ha'⟩
  | ite prep cond yes no ihp ihy ihn =>
    rcases bind_ok.mp run with ⟨⟨env₁,out₁⟩,hp,run⟩
    cases out₁ with
    | some vs => contradiction
    | none =>
      rcases bind_ok.mp run with ⟨v,hv,run⟩
      rcases bind_ok.mp run with ⟨flag,hflag,run⟩
      obtain ⟨middle,hc,hf,he,ha⟩ := ihp
        { c with todo := .branch cond yes no :: c.todo } shape distinct agree inv lens hp
      have hcond : evalBool middle.frame middle.state cond = .ok flag := by
        unfold evalBool
        rw [eval_sound ha (by simpa only [hf, FragmentV1.eval] using lens) cond v hv]
        simpa only [Bind.bind, Except.bind] using hflag
      have hbranch : ∃ t, Checked p a (if flag then yes else no)
          { middle with todo := c.todo } (exitOf out) (valuesOf out) t ∧
          t.frame = middle.frame ∧ Rel t.frame t.state env'.2 ∧
          Agrees t.frame t.state env'.1 := by
        cases flag
        · exact ihn { middle with todo := c.todo } (by simpa [hf] using shape)
            (by simpa [hf] using distinct) ha he (by simpa only [hf, FragmentV1.eval] using lens) run
        · exact ihy { middle with todo := c.todo } (by simpa [hf] using shape)
            (by simpa [hf] using distinct) ha he (by simpa only [hf, FragmentV1.eval] using lens) run
      obtain ⟨t,hc',hf',he',ha'⟩ := hbranch
      exact ⟨t, checked_ite cond hc hcond hc', hf'.trans hf,
        he', ha'⟩
  | guard e site code =>
    obtain ⟨hbool,he⟩ := tracked_bool_ok run
    cases he
    have ht : evalBool c.frame c.state e = .ok true :=
      (eval_sound agree lens e).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_guard p a c ht, rfl, inv, agree⟩
  | fact fact =>
    obtain ⟨hbool,he⟩ := tracked_bool_ok run
    cases he
    have ht : evalBool c.frame c.state fact.proposition = .ok true :=
      (eval_sound agree lens fact.proposition).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_fact p a c fact ht, rfl, inv, agree⟩
  | invariant clause =>
    obtain ⟨hbool,he⟩ := tracked_bool_ok run
    cases he
    have ht : evalBool c.frame c.state clause.proposition = .ok true :=
      (eval_sound agree lens clause.proposition).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_invariant p a c clause ht, rfl, inv, agree⟩
  | ret es =>
    rcases bind_ok.mp run with ⟨vs,hvs,run⟩
    simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨_, checked_return p a c (evalList_sound agree lens es vs hvs), rfl,
      inv, agree⟩
  | _ => exact atomic _ env env' out c shape distinct agree inv lens run


#print axioms execTracked_sound
end Validator.Showcase.FragmentV1.Hoare.Symbolic
