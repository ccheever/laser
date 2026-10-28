import SInline.SymbolicAlpha
import Validator.Showcase.FragmentV1Rules.Pure
import Validator.Showcase.LexerCore.Rules.Pure

/-!
[inferred] Adding private homes preserves successful symbolic executions over
the original declarations. Extra stale homes are never supplied as source
reads. The proof is over the construct, independently of each caller block.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reuse V2's scalar and tracked certificates under an enlarged caller frame.
-/
namespace SInline.ExtendLocals
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

 def Declarations (old current : List Local) : Prop := ∀ name decl,
    old.find? (·.name == name) = some decl → ∃ target,
      current.find? (·.name == name) = some target ∧ target.ty = decl.ty

 theorem pure (locals targetLocals : List Local) (declarations : Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value) (stmt : Stmt)
    (env env' : Hoare.Symbolic.Env) (out : Option (List Value))
    (run : Hoare.Symbolic.exec locals readonly lengths env stmt = .ok (env',out)) :
    Hoare.Symbolic.exec targetLocals readonly lengths env stmt = .ok (env',out) := by
  induction stmt generalizing env env' out with
  | assign n e =>
    obtain ⟨value,evaluated,step1⟩ := bind_ok.mp run
    obtain ⟨decl,found,step2⟩ := bind_ok.mp step1
    have found' : locals.find? (·.name == n) = some decl := by
      cases actual : locals.find? (·.name == n) <;> simp_all [Option.toExcept]
    obtain ⟨target,targetFound,ty⟩ := declarations n decl found'
    simpa only [Hoare.Symbolic.exec,evaluated,targetFound,ty,Option.toExcept,Bind.bind,Except.bind] using step2
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihl env middle exit_ first
    simp only [Hoare.Symbolic.exec,first',Bind.bind,Except.bind]
    cases exit_ with
    | none => exact ihr middle env' out step1
    | some vs => exact step1
  | ite prep cond yes no ihp ihy ihn =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihp env middle exit_ first
    simp only [Hoare.Symbolic.exec,first',Bind.bind,Except.bind]
    cases exit_ with
    | some vs => contradiction
    | none =>
      obtain ⟨value,evaluated,step2⟩ := bind_ok.mp step1
      obtain ⟨flag,tested,step3⟩ := bind_ok.mp step2
      simp only [evaluated,tested,Bind.bind,Except.bind]
      cases flag
      · exact ihn middle env' out step3
      · exact ihy middle env' out step3
  | _ => exact run

 theorem core_pure (locals targetLocals : List Local) (declarations : Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value) (stmt : Stmt)
    (env env' : Hoare.Symbolic.Env) (out : Option (List Value))
    (run : Hoare.CoreRules.Symbolic.exec locals readonly lengths env stmt = .ok (env',out)) :
    Hoare.CoreRules.Symbolic.exec targetLocals readonly lengths env stmt = .ok (env',out) := by
  induction stmt generalizing env env' out with
  | assign n e =>
    obtain ⟨value,evaluated,step1⟩ := bind_ok.mp run
    obtain ⟨decl,found,step2⟩ := bind_ok.mp step1
    have found' : locals.find? (·.name == n) = some decl := by
      cases actual : locals.find? (·.name == n) <;> simp_all [Option.toExcept]
    obtain ⟨target,targetFound,ty⟩ := declarations n decl found'
    simpa only [Hoare.CoreRules.Symbolic.exec,evaluated,targetFound,ty,Option.toExcept,Bind.bind,Except.bind] using step2
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihl env middle exit_ first
    simp only [Hoare.CoreRules.Symbolic.exec,first',Bind.bind,Except.bind]
    cases exit_ with
    | none => exact ihr middle env' out step1
    | some vs => exact step1
  | ite prep cond yes no ihp ihy ihn =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihp env middle exit_ first
    simp only [Hoare.CoreRules.Symbolic.exec,first',Bind.bind,Except.bind]
    cases exit_ with
    | some vs => contradiction
    | none =>
      obtain ⟨value,evaluated,step2⟩ := bind_ok.mp step1
      obtain ⟨flag,tested,step3⟩ := bind_ok.mp step2
      simp only [evaluated,tested,Bind.bind,Except.bind]
      cases flag
      · exact ihn middle env' out step3
      · exact ihy middle env' out step3
  | _ => exact run

 theorem tracked {σ : Type} (locals targetLocals : List Local) (declarations : Declarations locals targetLocals)
    (atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow))
    (readonly : List Name) (lengths : Name → EvalM Value) (stmt : Stmt)
    (env env' : Hoare.Symbolic.Env × σ) (out : Flow)
    (run : execTrackedControl atom locals readonly lengths env stmt = .ok (env',out)) :
    execTrackedControl atom targetLocals readonly lengths env stmt = .ok (env',out) := by
  induction stmt generalizing env env' out with
  | assign n e =>
    obtain ⟨value,evaluated,step1⟩ := bind_ok.mp run
    obtain ⟨decl,found,step2⟩ := bind_ok.mp step1
    have found' : locals.find? (·.name == n) = some decl := by
      cases actual : locals.find? (·.name == n) <;> simp_all [Option.toExcept]
    obtain ⟨target,targetFound,ty⟩ := declarations n decl found'
    simpa only [execTrackedControl,evaluated,targetFound,ty,Option.toExcept,Bind.bind,Except.bind] using step2
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihl env middle exit_ first
    simp only [execTrackedControl,first',Bind.bind,Except.bind]
    cases exit_ with
    | normal => exact ihr middle env' out step1
    | returned vs | breakLoop | continueLoop => exact step1
  | ite prep cond yes no ihp ihy ihn =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihp env middle exit_ first
    simp only [execTrackedControl,first',Bind.bind,Except.bind]
    cases exit_ with
    | returned vs | breakLoop | continueLoop => contradiction
    | normal =>
      obtain ⟨value,evaluated,step2⟩ := bind_ok.mp step1
      obtain ⟨flag,tested,step3⟩ := bind_ok.mp step2
      simp only [evaluated,tested,Bind.bind,Except.bind]
      cases flag
      · exact ihn middle env' out step3
      · exact ihy middle env' out step3
  | _ => exact run

#print axioms pure
#print axioms tracked
end SInline.ExtendLocals
