import SInline.CallSubstitution
import SInline.Environments
import SInline.ControlLift
import Validator.Showcase.FragmentV1Rules.Pure

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reuse successful finite helper evaluations in the generic call construct.
namespace SInline.Pure
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

def atom (_ : Hoare.Symbolic.Env × Unit) (_ : Stmt) : EvalM ((Hoare.Symbolic.Env × Unit) × Flow) :=
  .error "pure helper: unsupported atom"

theorem execution (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (stmt : Stmt) (env env' : Hoare.Symbolic.Env) (out : Option (List Value))
    (run : Hoare.Symbolic.exec locals readonly lengths env stmt = .ok (env',out)) :
    execTrackedControl atom locals readonly lengths (env,()) stmt =
      .ok ((env',()),ControlLift.flow out) := by
  induction stmt generalizing env env' out with
  | skip => cases run; rfl
  | assign n e =>
    obtain ⟨v,hv,step1⟩ := bind_ok.mp run
    obtain ⟨decl,hd,step2⟩ := bind_ok.mp step1
    by_cases hr : n ∈ readonly
    · simp [hr] at step2
    · by_cases ht : decl.ty.accepts v = true
      · simp only [hr,ht,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at step2
        rcases step2 with ⟨rfl,rfl⟩
        simp only [execTrackedControl,hv,hd,Bind.bind,Except.bind,hr,ht,↓reduceIte]
        rfl
      · simp [hr,ht] at step2
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihl env middle exit_ first
    simp only [execTrackedControl,first',Bind.bind,Except.bind]
    cases exit_ with
    | none => exact ihr middle env' out step1
    | some vs => cases step1; rfl
  | ite prep cond yes no ihp ihy ihn =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    cases exit_ with
    | some vs => contradiction
    | none =>
      obtain ⟨v,hv,step2⟩ := bind_ok.mp step1
      obtain ⟨flag,hflag,step3⟩ := bind_ok.mp step2
      have first' := ihp env middle none first
      simp only [execTrackedControl,first',Bind.bind,Except.bind,ControlLift.flow,hv,hflag]
      cases flag
      · exact ihn middle env' out step3
      · exact ihy middle env' out step3
  | guard e site code | fact fact | invariant clause =>
    all_goals
      obtain ⟨truth,equal⟩ := exec_bool_ok run
      cases equal
      obtain ⟨v,hv,hbool⟩ := bind_ok.mp truth
      simp only [execTrackedControl,hv,Bind.bind,Except.bind,hbool]
      rfl
  | ret es =>
    obtain ⟨vs,hvs,step1⟩ := bind_ok.mp run
    cases step1
    simp only [execTrackedControl,hvs,Bind.bind,Except.bind]
    rfl
  | _ => contradiction

theorem atomic_map (names buffers : Name → Name)
    (s t : Hoare.Symbolic.Env × Unit) (related : Alpha.TrackedRelation names Eq s t)
    (run : atom s stmt = .ok (s',out)) :
    ∃ t', atom t (Alpha.statement names buffers stmt) = .ok (t',out) ∧ Alpha.TrackedRelation names Eq s' t' := by
  cases run

def Relation (before : Config) (readonly : List Name) (frame : Frame) (state : State) (_ : Unit) : Prop :=
  frame = before.frame ∧ LocalEffect before.frame readonly before.state state

theorem realization (p : Program) (a : EntryInput) (before : Config) (readonly : List Name)
    (lengths : Name → EvalM Value) :
    Realization p a before.callers (before.frame.bindings.map (·.decl)) readonly lengths atom (Relation before readonly) where
  localUpdate := by
    intro frame s t model effect relation
    exact ⟨relation.1,relation.2.trans (relation.1 ▸ effect)⟩
  atomic := by
    intro stmt env env' out c shape distinct agree model scope lens run
    cases run

theorem body (p : Program) (a : EntryInput) (c : Config) (names buffers : Name → Name)
    (locals : List Local) (readonly targetReadonly : List Name)
    (lengths targetLengths : Name → EvalM Value) (stmt : Stmt) (dst : List Name)
    (source result : Hoare.Symbolic.Env) (vs : List Value)
    (injective : Function.Injective names)
    (lengthMap : ∀ n, Sound (lengths n) (targetLengths (buffers n)))
    (declarations : ∀ n d, locals.find? (·.name == n) = some d →
      ∃ e, (c.frame.bindings.map (·.decl)).find? (·.name == names n) = some e ∧ e.ty = d.ty)
    (writable : ∀ n, n ∉ readonly → names n ∉ targetReadonly)
    (run : Hoare.Symbolic.exec locals readonly lengths source stmt = .ok (result,some vs))
    (arity : dst.length ≤ 1) (supported : Cps.supported dst.length (Alpha.statement names buffers stmt))
    (returns : ∀ after : Hoare.Symbolic.Env × Unit, Alpha.EnvRelation names result after.1 →
      ∃ env, Cps.writeResults (c.frame.bindings.map (·.decl)) targetReadonly after.1 dst vs = .ok env)
    (distinct : CellDistinct c.frame) (inputs : Agrees c.frame c.state (Alpha.renameEnv names source))
    (lens : ∀ n, Sound (targetLengths n) (Showcase.FragmentV1.eval c.frame c.state (.len n))) :
    ∃ final env after,
      Checked p a (_root_.returnsTo dst (Alpha.statement names buffers stmt) .skip) c .normal [] final ∧
      final.frame = c.frame ∧ LocalEffect c.frame targetReadonly c.state final.state ∧
      Agrees final.frame final.state env ∧ Alpha.EnvRelation names result after ∧
      Cps.writeResults (c.frame.bindings.map (·.decl)) targetReadonly after dst vs = .ok env := by
  have mapping := Alpha.executionMap (atom := atom) (targetAtom := atom) (model := Eq)
    injective lengthMap declarations writable (fun s t stmt s' out related run => atomic_map names buffers s t related run)
  obtain ⟨after,env,final,related,assigned,checked,frame,model,agree⟩ := body_substitution mapping
    stmt dst (source,()) (result,()) (Alpha.renameEnv names source,()) vs
    ⟨Alpha.renameEnv_related names injective source,rfl⟩ (execution locals readonly lengths stmt source result (some vs) run)
    arity supported (by intro env stmt env' values h; cases h) (fun after related => returns after related.1)
    p a c (Relation c targetReadonly) (realization p a c targetReadonly targetLengths)
    rfl distinct inputs ⟨rfl,LocalEffect.refl _ _ _⟩ lens
  exact ⟨final,env,after.1,checked,frame,model.2,agree,related.1,assigned⟩

#print axioms body
end SInline.Pure
