import SInline.PureEmbed
import Validator.Showcase.FragmentV1Rules.Control

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — lift an existing four-exit source execution without losing local loop transfers.
namespace SInline.ControlEmbed
open Validator Showcase.FragmentV1 Hoare.Symbolic

def lift (atom : Hoare.Symbolic.Env → Stmt → EvalM (Hoare.Symbolic.Env × Flow))
    (env : Hoare.Symbolic.Env × Unit) (stmt : Stmt) : EvalM ((Hoare.Symbolic.Env × Unit) × Flow) := do
  let (after,out) ← atom env.1 stmt
  pure ((after,()),out)

theorem execution (atom : Hoare.Symbolic.Env → Stmt → EvalM (Hoare.Symbolic.Env × Flow))
    (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (stmt : Stmt) (env env' : Hoare.Symbolic.Env) (out : Flow)
    (run : execControl atom locals readonly lengths env stmt = .ok (env',out)) :
    execTrackedControl (lift atom) locals readonly lengths (env,()) stmt = .ok ((env',()),out) := by
  induction stmt generalizing env env' out with
  | skip | breakLoop | continueLoop => cases run; rfl
  | assign n e =>
    obtain ⟨v,hv,step1⟩ := bind_ok.mp run
    obtain ⟨decl,hd,step2⟩ := bind_ok.mp step1
    by_cases hr : n ∈ readonly
    · simp [hr] at step2
    · by_cases ht : decl.ty.accepts v = true
      · simp only [hr,ht,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq,and_true] at step2
        rcases step2 with ⟨rfl,rfl⟩
        simp only [execTrackedControl,hv,hd,Bind.bind,Except.bind,hr,ht,↓reduceIte]
        rfl
      · simp [hr,ht] at step2
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihl env middle exit_ first
    simp only [execTrackedControl,first',Bind.bind,Except.bind]
    cases exit_ with
    | normal => exact ihr middle env' out step1
    | returned vs | breakLoop | continueLoop => cases step1; rfl
  | ite prep cond yes no ihp ihy ihn =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    cases exit_ with
    | returned vs | breakLoop | continueLoop => contradiction
    | normal =>
      obtain ⟨v,hv,step2⟩ := bind_ok.mp step1
      obtain ⟨flag,hflag,step3⟩ := bind_ok.mp step2
      have first' := ihp env middle .normal first
      simp only [execTrackedControl,first',Bind.bind,Except.bind,hv,hflag]
      cases flag
      · exact ihn middle env' out step3
      · exact ihy middle env' out step3
  | guard e site code | fact fact | invariant clause =>
    all_goals
      obtain ⟨truth,equal⟩ := control_bool_ok run
      cases equal
      obtain ⟨v,hv,hbool⟩ := bind_ok.mp truth
      simp only [execTrackedControl,hv,Bind.bind,Except.bind,hbool]
      rfl
  | ret es =>
    obtain ⟨vs,hvs,step1⟩ := bind_ok.mp run
    cases step1
    simp only [execTrackedControl,hvs,Bind.bind,Except.bind]
    rfl
  | _ =>
    simp only [execControl] at run
    simp only [execTrackedControl,lift,run,Bind.bind,Except.bind]
    rfl

theorem reflect_execution (atom : Hoare.Symbolic.Env → Stmt → EvalM (Hoare.Symbolic.Env × Flow))
    (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (stmt : Stmt) (env env' : Hoare.Symbolic.Env) (out : Flow)
    (run : execTrackedControl (lift atom) locals readonly lengths (env,()) stmt = .ok ((env',()),out)) :
    execControl atom locals readonly lengths env stmt = .ok (env',out) := by
  induction stmt generalizing env env' out with
  | skip | breakLoop | continueLoop => cases run; rfl
  | assign n e =>
    obtain ⟨v,hv,step1⟩ := bind_ok.mp run
    obtain ⟨decl,hd,step2⟩ := bind_ok.mp step1
    by_cases hr : n ∈ readonly
    · simp [hr] at step2
    · by_cases ht : decl.ty.accepts v = true
      · simp only [hr,ht,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq,and_true] at step2
        rcases step2 with ⟨rfl,rfl⟩
        simp only [execControl,hv,hd,Bind.bind,Except.bind,hr,ht,↓reduceIte]
        rfl
      · simp [hr,ht] at step2
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    rcases middle with ⟨middle,⟨⟩⟩
    have first' := ihl env middle exit_ first
    simp only [execControl,first',Bind.bind,Except.bind]
    cases exit_ with
    | normal => exact ihr middle env' out step1
    | returned vs | breakLoop | continueLoop => cases step1; rfl
  | ite prep cond yes no ihp ihy ihn =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    cases exit_ with
    | returned vs | breakLoop | continueLoop => contradiction
    | normal =>
      obtain ⟨v,hv,step2⟩ := bind_ok.mp step1
      obtain ⟨flag,hflag,step3⟩ := bind_ok.mp step2
      rcases middle with ⟨middle,⟨⟩⟩
      have first' := ihp env middle .normal first
      simp only [execControl,first',Bind.bind,Except.bind,hv,hflag]
      cases flag
      · exact ihn middle env' out step3
      · exact ihy middle env' out step3
  | guard e site code | fact fact | invariant clause =>
    all_goals
      obtain ⟨truth,equal⟩ := trackedControl_bool_ok run
      cases equal
      obtain ⟨v,hv,hbool⟩ := bind_ok.mp truth
      simp only [execControl,hv,Bind.bind,Except.bind,hbool]
      rfl
  | ret es =>
    obtain ⟨vs,hvs,step1⟩ := bind_ok.mp run
    cases step1
    simp only [execControl,hvs,Bind.bind,Except.bind]
    rfl
  | _ =>
    simp only [execTrackedControl,lift] at run
    obtain ⟨⟨result,exit_⟩,executed,equal⟩ := bind_ok.mp run
    cases equal
    exact executed

#print axioms execution
end SInline.ControlEmbed
