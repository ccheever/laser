import Validator.Showcase.LexerCore.Rules.Pure

/-!
[inferred] Adapted from C1's in-progress generic rules (read 2026-10-25); local copy for later deduplication.
[inferred] Structured symbolic execution with a verified atomic extension.
Loops, calls, and memory operations may be handled by a client callback, but
every successful callback result needs a real checked-segment proof. Failed
callbacks imply nothing. The effect relation is supplied by a proved system.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked, scope-local control flow.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic

/-- Composition only needs reflexive local updates, transitivity, and a proof
for every successful user-supplied atomic operation. The callback is untrusted. -/
structure EffectSystem (readonly : List Name) (Eff : Frame → State → State → Prop) : Prop where
  localUpdate : ∀ {f s t}, LocalEffect f readonly s t → Eff f s t
  trans : ∀ {f s t u}, Eff f s t → Eff f t u → Eff f s u

def execWith (atom : Env → Stmt → EvalM (Env × Option (List Value))) (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (env : Env) : Stmt → EvalM (Env × Option (List Value))
  | .skip => pure (env, none)
  | .assign dst e => do
    let v ← eval env lengths e
    let decl ← (locals.find? (·.name == dst)).toExcept "symbolic undeclared destination"
    if dst ∈ readonly then throw "symbolic assignment to protected parameter"
    else if decl.ty.accepts v then pure ((dst,v)::env, none)
    else throw "symbolic assignment type mismatch"
  | .seq left right => do
    let (env, out) ← execWith atom locals readonly lengths env left
    match out with
    | some vs => pure (env, some vs)
    | none => execWith atom locals readonly lengths env right
  | .ite prep cond yes no => do
    let (env, out) ← execWith atom locals readonly lengths env prep
    match out with
    | some _ => throw "symbolic return in conditional preparation"
    | none =>
      if ← (← eval env lengths cond).asBool then execWith atom locals readonly lengths env yes
      else execWith atom locals readonly lengths env no
  | .guard e _ _ => do
    if ← (← eval env lengths e).asBool then pure (env, none)
    else throw "symbolic guard failed"
  | .fact fact => do
    if ← (← eval env lengths fact.proposition).asBool then pure (env, none)
    else throw "symbolic fact failed"
  | .invariant clause => do
    if ← (← eval env lengths clause.proposition).asBool then pure (env, none)
    else throw "symbolic invariant failed"
  | .ret es => do pure (env, some (← evalList env lengths es))
  | other => atom env other

/-- Success yields an actual finite safe segment, together with its local-cell
footprint. No fuel bound or cell allocation is guessed by the evaluator. -/
theorem execWith_sound (p : Program) (a : EntryInput)
    (atom : Env → Stmt → EvalM (Env × Option (List Value)))
    (Eff : Frame → State → State → Prop) (effects : EffectSystem readonly Eff)
    (Inv : Frame → State → Prop)
    (preserve : ∀ {f s t}, Eff f s t → Inv f s → Inv f t)
    (atomic : ∀ stmt env env' out (c : Config),
      c.frame.bindings.map (·.decl) = locals → CellDistinct c.frame →
      Agrees c.frame c.state env → Inv c.frame c.state →
      (∀ n, Sound (lengths n) (FragmentV1.eval c.frame c.state (.len n))) →
      atom env stmt = .ok (env',out) →
      ∃ t, Checked p a stmt c (exitOf out) (valuesOf out) t ∧
        t.frame = c.frame ∧ Eff c.frame c.state t.state ∧ Agrees t.frame t.state env')
    (stmt : Stmt)
    (c : Config) (shape : c.frame.bindings.map (·.decl) = locals)
    (distinct : CellDistinct c.frame) (agree : Agrees c.frame c.state env)
    (inv : Inv c.frame c.state)
    (lens : ∀ n, Sound (lengths n) (FragmentV1.eval c.frame c.state (.len n)))
    (run : execWith atom locals readonly lengths env stmt = .ok (env',out)) :
    ∃ t, Checked p a stmt c (exitOf out) (valuesOf out) t ∧
      t.frame = c.frame ∧ Eff c.frame c.state t.state ∧ Agrees t.frame t.state env' := by
  induction stmt generalizing c env env' out with
  | skip =>
    simp only [execWith, Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨c, checked_skip p a c, rfl, effects.localUpdate (LocalEffect.refl _ readonly _), agree⟩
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
          effects.localUpdate (localEffect_setCell distinct hb hro), agrees_cons agree distinct hb⟩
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
        (by simpa [hf] using shape) (by simpa [hf] using distinct) ha (by simpa only [hf] using preserve he inv)
        (by simpa only [hf, FragmentV1.eval] using lens) run
      exact ⟨t, checked_seq hc hc', hf'.trans hf,
        effects.trans he (by simpa [hf] using he'), ha'⟩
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
          t.frame = middle.frame ∧ Eff middle.frame middle.state t.state ∧
          Agrees t.frame t.state env' := by
        cases flag
        · exact ihn { middle with todo := c.todo } (by simpa [hf] using shape)
            (by simpa [hf] using distinct) ha (by simpa only [hf] using preserve he inv) (by simpa only [hf, FragmentV1.eval] using lens) run
        · exact ihy { middle with todo := c.todo } (by simpa [hf] using shape)
            (by simpa [hf] using distinct) ha (by simpa only [hf] using preserve he inv) (by simpa only [hf, FragmentV1.eval] using lens) run
      obtain ⟨t,hc',hf',he',ha'⟩ := hbranch
      exact ⟨t, checked_ite cond hc hcond hc', hf'.trans hf,
        effects.trans he (by simpa [hf] using he'), ha'⟩
  | guard e site code =>
    obtain ⟨hbool,he⟩ := exec_bool_ok run
    cases he
    have ht : evalBool c.frame c.state e = .ok true :=
      (eval_sound agree lens e).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_guard p a c ht, rfl, effects.localUpdate (LocalEffect.refl _ readonly _), agree⟩
  | fact fact =>
    obtain ⟨hbool,he⟩ := exec_bool_ok run
    cases he
    have ht : evalBool c.frame c.state fact.proposition = .ok true :=
      (eval_sound agree lens fact.proposition).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_fact p a c fact ht, rfl, effects.localUpdate (LocalEffect.refl _ readonly _), agree⟩
  | invariant clause =>
    obtain ⟨hbool,he⟩ := exec_bool_ok run
    cases he
    have ht : evalBool c.frame c.state clause.proposition = .ok true :=
      (eval_sound agree lens clause.proposition).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_invariant p a c clause ht, rfl, effects.localUpdate (LocalEffect.refl _ readonly _), agree⟩
  | ret es =>
    rcases bind_ok.mp run with ⟨vs,hvs,run⟩
    simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨_, checked_return p a c (evalList_sound agree lens es vs hvs), rfl,
      effects.localUpdate (LocalEffect.refl _ readonly _), agree⟩
  | _ => exact atomic _ env env' out c shape distinct agree inv lens run

#print axioms execWith_sound
end Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
