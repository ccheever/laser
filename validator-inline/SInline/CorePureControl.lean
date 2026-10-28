import SInline.ControlPureRewrite

-- @ref LLP 0002.003#118-s4-the-route — reuse V2's finite Option-return certificates in the four-exit scalar control interpreter.
namespace SInline.CorePureControl
open Validator Showcase.FragmentV1 Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanJoint
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def flow : Option (List Value) → Flow
  | none => .normal
  | some vs => .returned vs

theorem execute (locals : List Local) (readonly : List Name) (stmt : Stmt)
    (env env' : Symbolic.Env) (out : Option (List Value))
    (run : Symbolic.exec locals readonly noLengths env stmt = .ok (env',out)) :
    pureExec locals readonly env stmt = .ok (env',flow out) := by
  induction stmt generalizing env env' out with
  | skip => cases run; rfl
  | assign n e =>
    obtain ⟨value,evaluated,step1⟩ := bind_ok.mp run
    obtain ⟨decl,found,step2⟩ := bind_ok.mp step1
    by_cases readonly_ : n ∈ readonly
    · simp [readonly_] at step2
    · by_cases typed : decl.ty.accepts value = true
      · simp only [readonly_,typed,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at step2
        rcases step2 with ⟨rfl,rfl⟩
        simp only [pureExec,execControl,evaluated,found,readonly_,typed,↓reduceIte,Bind.bind,Except.bind]
        rfl
      · simp [readonly_,typed] at step2
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihl env middle exit_ first
    dsimp only [pureExec] at first'
    simp only [pureExec,execControl,first',Bind.bind,Except.bind]
    cases exit_ with
    | none => exact ihr middle env' out step1
    | some vs => cases step1; rfl
  | ite prep cond yes no ihp ihy ihn =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    cases exit_ with
    | some vs => contradiction
    | none =>
      obtain ⟨value,evaluated,step2⟩ := bind_ok.mp step1
      obtain ⟨flag,tested,step3⟩ := bind_ok.mp step2
      have first' := ihp env middle none first
      dsimp only [pureExec] at first'
      simp only [pureExec,execControl,first',flow,evaluated,tested,Bind.bind,Except.bind]
      cases flag
      · exact ihn middle env' out step3
      · exact ihy middle env' out step3
  | guard e site code | fact fact | invariant clause =>
    all_goals
      obtain ⟨truth,equal⟩ := exec_bool_ok run
      cases equal
      obtain ⟨value,evaluated,tested⟩ := bind_ok.mp truth
      simp only [pureExec,execControl,evaluated,tested,Bind.bind,Except.bind]
      rfl
  | ret es =>
    obtain ⟨values,evaluated,step1⟩ := bind_ok.mp run
    cases step1
    simp only [pureExec,execControl,evaluated,Bind.bind,Except.bind]
    rfl
  | _ => contradiction

#print axioms execute
end SInline.CorePureControl
