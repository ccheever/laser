import SInline.SymbolicAlpha
import SInline.Cells

/-!
[inferred] The generic body-substitution layer combines alpha conversion,
local return elimination and the existing executor soundness theorem. Entry
snapshot/alias maps and primitive realizations remain explicit obligations.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge primitive effects before obtaining a real source path.
-/
namespace SInline
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

structure Realization {τ : Type} (p : Program) (a : EntryInput) (callers : List Caller)
    (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (atom : (Hoare.Symbolic.Env × τ) → Stmt → EvalM ((Hoare.Symbolic.Env × τ) × Flow))
    (Rel : Frame → State → τ → Prop) : Prop where
  localUpdate : ∀ {f s t model}, LocalEffect f readonly s t → Rel f s model → Rel f t model
  atomic : ∀ stmt (env env' : Hoare.Symbolic.Env × τ) out (c : Config),
    c.frame.bindings.map (·.decl) = locals → CellDistinct c.frame →
    Agrees c.frame c.state env.1 → Rel c.frame c.state env.2 → c.callers = callers →
    (∀ n, Sound (lengths n) (Showcase.FragmentV1.eval c.frame c.state (.len n))) →
    atom env stmt = .ok (env',out) →
    ∃ t, Checked p a stmt c out.exit out.values t ∧ t.frame = c.frame ∧
      Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 ∧ ExitStack out c t

/-- A single theorem for every literal body and every substitution site.
It produces a real, safe normal segment in the caller's frame; no return
transition can pop that caller. The primitive obligations include any loops'
local break behavior and any nested calls. Results are assigned after the
body, while direct inout aliases are carried by the entry and effect maps.

This theorem is the body layer. It does not yet establish the concrete
snapshot/alias map at any lexer call site. -/
theorem body_substitution {σ τ : Type}
    {names buffers : Name → Name} {locals targetLocals : List Local}
    {readonly targetReadonly : List Name} {lengths targetLengths : Name → EvalM Value}
    {atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow)}
    {targetAtom : (Hoare.Symbolic.Env × τ) → Stmt → EvalM ((Hoare.Symbolic.Env × τ) × Flow)}
    {R : (Hoare.Symbolic.Env × σ) → (Hoare.Symbolic.Env × τ) → Prop}
    (mapping : Alpha.ExecutionMap names buffers locals targetLocals readonly targetReadonly
      lengths targetLengths atom targetAtom R)
    (body : Stmt) (dst : List Name) (source target : Hoare.Symbolic.Env × σ)
    (prepared : Hoare.Symbolic.Env × τ) (vs : List Value)
    (paired : R source prepared)
    (sourceRun : execTrackedControl atom locals readonly lengths source body = .ok (target,.returned vs))
    (arity : dst.length ≤ 1) (support : Cps.supported dst.length (Alpha.statement names buffers body))
    (noReturn : ∀ env stmt env' values, targetAtom env stmt ≠ .ok (env',.returned values))
    (results : ∀ after, R target after → ∃ env,
      Cps.writeResults targetLocals targetReadonly after.1 dst vs = .ok env)
    (p : Program) (a : EntryInput) (c : Config)
    (Rel : Frame → State → τ → Prop)
    (realization : Realization p a c.callers targetLocals targetReadonly targetLengths targetAtom Rel)
    (shape : c.frame.bindings.map (·.decl) = targetLocals) (distinct : CellDistinct c.frame)
    (agrees : Agrees c.frame c.state prepared.1) (model : Rel c.frame c.state prepared.2)
    (lens : ∀ n, Sound (targetLengths n) (Showcase.FragmentV1.eval c.frame c.state (.len n))) :
    ∃ after env final,
      R target after ∧ Cps.writeResults targetLocals targetReadonly after.1 dst vs = .ok env ∧
      Checked p a (_root_.returnsTo dst (Alpha.statement names buffers body) .skip) c .normal [] final ∧
      final.frame = c.frame ∧ Rel final.frame final.state after.2 ∧ Agrees final.frame final.state env := by
  obtain ⟨after,executed,related⟩ := Alpha.execution mapping body source prepared paired sourceRun
  obtain ⟨env,assigned⟩ := results after related
  have converted : execTrackedControl targetAtom targetLocals targetReadonly targetLengths prepared
      (_root_.returnsTo dst (Alpha.statement names buffers body) .skip) = .ok ((env,after.2),.normal) := by
    rw [Cps.returnsTo_correct targetAtom targetLocals targetReadonly targetLengths dst
      _ .skip prepared arity support noReturn,executed]
    simp only [Bind.bind,Except.bind,Cps.finish,assigned]
    rfl
  obtain ⟨final,checked,frame,model,agrees,_⟩ := execTrackedControl_scoped_sound p a c.callers
    targetAtom Rel realization.localUpdate realization.atomic _ c shape distinct agrees model rfl lens converted
  exact ⟨after,env,final,related,assigned,checked,frame,model,agrees⟩

#print axioms body_substitution
end SInline
