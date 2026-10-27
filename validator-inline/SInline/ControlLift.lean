import SInline.Cps

/-!
[inferred] Existing successful tracked helper evaluations can be consumed by
the four-exit executor. A direct break/continue is excluded here; complete
loops remain atomic, with their local transfers handled by their checked rule.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reuse existing helper execution facts.
-/
namespace SInline.ControlLift
open Validator Showcase.FragmentV1 Hoare.Symbolic
variable {σ : Type}

def flow : Option (List Value) → Flow
  | none => .normal
  | some vs => .returned vs

def lift (atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Option (List Value)))
    (env : Hoare.Symbolic.Env × σ) (stmt : Stmt) : EvalM ((Hoare.Symbolic.Env × σ) × Flow) := do
  let (env,out) ← atom env stmt
  pure (env,flow out)

def supported : Stmt → Prop
  | .seq a b => supported a ∧ supported b
  | .ite p _ y n => supported p ∧ supported y ∧ supported n
  | .breakLoop | .continueLoop => False
  | _ => True

theorem execution
    (atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Option (List Value)))
    (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (stmt : Stmt) (env env' : Hoare.Symbolic.Env × σ) (out : Option (List Value))
    (support : supported stmt)
    (run : execTracked atom locals readonly lengths env stmt = .ok (env',out)) :
    execTrackedControl (lift atom) locals readonly lengths env stmt = .ok (env',flow out) := by
  induction stmt generalizing env env' out with
  | skip => cases run; rfl
  | assign n e =>
    obtain ⟨v,hv,run⟩ := bind_ok.mp run
    obtain ⟨decl,hd,run⟩ := bind_ok.mp run
    by_cases hr : n ∈ readonly
    · simp [hr] at run
    · by_cases ht : decl.ty.accepts v = true
      · simp only [hr,ht,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
        rcases run with ⟨rfl,rfl⟩
        simp only [execTrackedControl,hv,hd,Bind.bind,Except.bind,hr,ht,↓reduceIte]
        rfl
      · simp [hr,ht] at run
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,exit⟩,first,run⟩ := bind_ok.mp run
    have first' := ihl env middle exit support.1 first
    simp only [execTrackedControl,first',Bind.bind,Except.bind]
    cases exit with
    | none => exact ihr middle env' out support.2 run
    | some vs => cases run; rfl
  | ite prep cond yes no ihp ihy ihn =>
    obtain ⟨⟨middle,exit⟩,first,run⟩ := bind_ok.mp run
    cases exit with
    | some vs => contradiction
    | none =>
      obtain ⟨v,hv,run⟩ := bind_ok.mp run
      obtain ⟨flag,hflag,run⟩ := bind_ok.mp run
      have first' := ihp env middle none support.1 first
      simp only [execTrackedControl,first',Bind.bind,Except.bind,flow,hv,hflag]
      cases flag
      · exact ihn middle env' out support.2.2 run
      · exact ihy middle env' out support.2.1 run
  | guard e site code =>
    obtain ⟨truth,equal⟩ := tracked_bool_ok run
    cases equal
    obtain ⟨v,hv,hbool⟩ := bind_ok.mp truth
    simp only [execTrackedControl,hv,Bind.bind,Except.bind,hbool]
    rfl
  | fact fact =>
    obtain ⟨truth,equal⟩ := tracked_bool_ok run
    cases equal
    obtain ⟨v,hv,hbool⟩ := bind_ok.mp truth
    simp only [execTrackedControl,hv,Bind.bind,Except.bind,hbool]
    rfl
  | invariant clause =>
    obtain ⟨truth,equal⟩ := tracked_bool_ok run
    cases equal
    obtain ⟨v,hv,hbool⟩ := bind_ok.mp truth
    simp only [execTrackedControl,hv,Bind.bind,Except.bind,hbool]
    rfl
  | ret es =>
    obtain ⟨vs,hvs,run⟩ := bind_ok.mp run
    cases run
    simp only [execTrackedControl,hvs,Bind.bind,Except.bind]
    rfl
  | breakLoop | continueLoop => cases support
  | _ =>
    simp only [execTracked] at run
    simp only [execTrackedControl,lift,run,Bind.bind,Except.bind]
    rfl

#print axioms execution
end SInline.ControlLift
