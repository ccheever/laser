import SInline.CodeContext
import SInline.ExtendLocals

/-!
[inferred] A call-only rewrite reuses source scalar certificates and primitive
contracts. The actual atomic obligation executes the substituted statement;
structured continuations, conditionals, early returns and local loop exits are
proved once over the construct. Whole loops retain their explicit invariant
and execution obligation, rather than becoming an assumed target run.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose the generic helper law through the caller's structured control.
-/
namespace SInline.RewriteSound
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic
variable {σ : Type}
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem execute (p : Program) (a : EntryInput) (callers : List Caller)
    (rewrite : Stmt → Stmt) (homomorphic : CodeContext.Homomorphic rewrite)
    (atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow))
    (Rel : Frame → State → σ → Prop)
    (preserve : ∀ {f s t g}, LocalEffect f readonly s t → Rel f s g → Rel f t g)
    (atomic : ∀ stmt (env env' : Hoare.Symbolic.Env × σ) out (c : Config),
      c.frame.bindings.map (·.decl) = locals → CellDistinct c.frame →
      Agrees c.frame c.state env.1 → Rel c.frame c.state env.2 → c.callers = callers →
      (∀ n, Sound (lengths n) (Showcase.FragmentV1.eval c.frame c.state (.len n))) →
      atom env stmt = .ok (env',out) →
      ∃ t, Checked p a (rewrite stmt) c (out.exit) (out.values) t ∧
        t.frame = c.frame ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 ∧ ExitStack out c t)
    (stmt : Stmt)
    (c : Config) (shape : c.frame.bindings.map (·.decl) = locals)
    (distinct : CellDistinct c.frame) (agree : Agrees c.frame c.state env.1)
    (inv : Rel c.frame c.state env.2) (scope : c.callers = callers)
    (lens : ∀ n, Sound (lengths n) (Showcase.FragmentV1.eval c.frame c.state (.len n)))
    (run : execTrackedControl atom locals readonly lengths env stmt = .ok (env',out)) :
    ∃ t, Checked p a (rewrite stmt) c (out.exit) (out.values) t ∧
      t.frame = c.frame ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 ∧ ExitStack out c t := by
  induction stmt generalizing c env env' out with
  | skip =>
    rw [homomorphic.leaf .skip trivial]
    simp only [execTrackedControl, Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨c, checked_skip p a c, rfl, inv, agree, trivial⟩
  | assign dst e =>
    rw [homomorphic.leaf (.assign dst e) trivial]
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
    rw [homomorphic.seq]
    rcases bind_ok.mp run with ⟨⟨env₁,out₁⟩,hl,run⟩
    cases out₁ with
    | returned vs =>
      simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      obtain ⟨t,hc,hf,he,ha,hstack⟩ := ihl
        { c with todo := .stmt (rewrite right) :: c.todo } shape distinct agree inv scope lens hl
      exact ⟨t, checked_seq_exit hc (by intro h; cases h), hf, he, ha, trivial⟩
    | breakLoop =>
      simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      obtain ⟨t,hc,hf,he,ha,hstack⟩ := ihl
        { c with todo := .stmt (rewrite right) :: c.todo } shape distinct agree inv scope lens hl
      exact ⟨t, checked_seq_exit hc (by intro h; cases h), hf, he, ha, hstack⟩
    | continueLoop =>
      simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      obtain ⟨t,hc,hf,he,ha,hstack⟩ := ihl
        { c with todo := .stmt (rewrite right) :: c.todo } shape distinct agree inv scope lens hl
      exact ⟨t, checked_seq_exit hc (by intro h; cases h), hf, he, ha, hstack⟩
    | normal =>
      obtain ⟨middle,hc,hf,he,ha,hstack⟩ := ihl
        { c with todo := .stmt (rewrite right) :: c.todo } shape distinct agree inv scope lens hl
      obtain ⟨t,hc',hf',he',ha',hstack'⟩ := ihr { middle with todo := c.todo }
        (by simpa [hf] using shape) (by simpa [hf] using distinct) ha he
        ((checked_callers hc).trans scope) (by simpa only [hf, Showcase.FragmentV1.eval] using lens) run
      exact ⟨t, checked_seq hc hc', hf'.trans hf,
        he', ha', hstack'⟩
  | ite prep cond yes no ihp ihy ihn =>
    rw [homomorphic.ite]
    rcases bind_ok.mp run with ⟨⟨env₁,out₁⟩,hp,run⟩
    cases out₁ with
    | returned vs | breakLoop | continueLoop => contradiction
    | normal =>
      rcases bind_ok.mp run with ⟨v,hv,run⟩
      rcases bind_ok.mp run with ⟨flag,hflag,run⟩
      obtain ⟨middle,hc,hf,he,ha,hstack⟩ := ihp
        { c with todo := .branch cond (rewrite yes) (rewrite no) :: c.todo } shape distinct agree inv scope lens hp
      have hcond : evalBool middle.frame middle.state cond = .ok flag := by
        unfold evalBool
        rw [eval_sound ha (by simpa only [hf, Showcase.FragmentV1.eval] using lens) cond v hv]
        simpa only [Bind.bind, Except.bind] using hflag
      have hbranch : ∃ t, Checked p a (if flag then rewrite yes else rewrite no)
          { middle with todo := c.todo } (out.exit) (out.values) t ∧
          t.frame = middle.frame ∧ Rel t.frame t.state env'.2 ∧
          Agrees t.frame t.state env'.1 ∧ ExitStack out { middle with todo := c.todo } t := by
        cases flag
        · exact ihn { middle with todo := c.todo } (by simpa [hf] using shape)
            (by simpa [hf] using distinct) ha he ((checked_callers hc).trans scope) (by simpa only [hf, Showcase.FragmentV1.eval] using lens) run
        · exact ihy { middle with todo := c.todo } (by simpa [hf] using shape)
            (by simpa [hf] using distinct) ha he ((checked_callers hc).trans scope) (by simpa only [hf, Showcase.FragmentV1.eval] using lens) run
      obtain ⟨t,hc',hf',he',ha',hstack'⟩ := hbranch
      exact ⟨t, checked_ite cond hc hcond hc', hf'.trans hf,
        he', ha', hstack'⟩
  | guard e site code =>
    rw [homomorphic.leaf (.guard e site code) trivial]
    obtain ⟨hbool,he⟩ := trackedControl_bool_ok run
    cases he
    have ht : evalBool c.frame c.state e = .ok true :=
      (eval_sound agree lens e).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_guard p a c ht, rfl, inv, agree, trivial⟩
  | fact fact =>
    rw [homomorphic.leaf (.fact fact) trivial]
    obtain ⟨hbool,he⟩ := trackedControl_bool_ok run
    cases he
    have ht : evalBool c.frame c.state fact.proposition = .ok true :=
      (eval_sound agree lens fact.proposition).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_fact p a c fact ht, rfl, inv, agree, trivial⟩
  | invariant clause =>
    rw [homomorphic.leaf (.invariant clause) trivial]
    obtain ⟨hbool,he⟩ := trackedControl_bool_ok run
    cases he
    have ht : evalBool c.frame c.state clause.proposition = .ok true :=
      (eval_sound agree lens clause.proposition).bind (fun _ => .refl _) true hbool
    exact ⟨c, checked_invariant p a c clause ht, rfl, inv, agree, trivial⟩
  | ret es =>
    rw [homomorphic.leaf (.ret es) trivial]
    rcases bind_ok.mp run with ⟨vs,hvs,run⟩
    simp only [Pure.pure, Except.pure, Except.ok.injEq, Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨_, checked_return p a c (evalList_sound agree lens es vs hvs), rfl,
      inv, agree, trivial⟩
  | breakLoop =>
    rw [homomorphic.leaf (.breakLoop) trivial]
    simp only [execTrackedControl,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨{ c with todo := .stmt .breakLoop :: c.todo },
      ⟨0,.breakLoop (.refl _) rfl rfl,trivial,immutable_refl p a _⟩,rfl,
      inv,agree,fun _ => rfl⟩
  | continueLoop =>
    rw [homomorphic.leaf (.continueLoop) trivial]
    simp only [execTrackedControl,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    exact ⟨{ c with todo := .stmt .continueLoop :: c.todo },
      ⟨0,.continueLoop (.refl _) rfl rfl,trivial,immutable_refl p a _⟩,rfl,
      inv,agree,fun _ => rfl⟩
  | _ => exact atomic _ env env' out c shape distinct agree inv scope lens run

#print axioms execute
end SInline.RewriteSound
