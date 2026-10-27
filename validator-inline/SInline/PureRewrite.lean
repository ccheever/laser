import SInline.CodeContext
import SInline.ExtendLocals

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — call-only rewrites preserve every successful scalar certificate, including changed calls in branches that were not taken.
namespace SInline.PureRewrite
open Validator Showcase.FragmentV1 Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

 theorem execute (rewrite : Stmt → Stmt) (hom : CodeContext.Homomorphic rewrite)
    (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (stmt : Stmt) (env env' : Symbolic.Env) (out : Option (List Value))
    (run : Symbolic.exec locals readonly lengths env stmt = .ok (env',out)) :
    Symbolic.exec locals readonly lengths env (rewrite stmt) = .ok (env',out) := by
  induction stmt generalizing env env' out with
  | seq left right ihl ihr =>
    rw [hom.seq]
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihl env middle exit_ first
    simp only [Symbolic.exec,first',Bind.bind,Except.bind]
    cases exit_ with
    | none => exact ihr middle env' out step1
    | some vs => exact step1
  | ite prep cond yes no ihp ihy ihn =>
    rw [hom.ite]
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihp env middle exit_ first
    simp only [Symbolic.exec,first',Bind.bind,Except.bind]
    cases exit_ with
    | some vs => contradiction
    | none =>
      obtain ⟨value,evaluated,step2⟩ := bind_ok.mp step1
      obtain ⟨flag,tested,step3⟩ := bind_ok.mp step2
      simp only [evaluated,tested,Bind.bind,Except.bind]
      cases flag
      · exact ihn middle env' out step3
      · exact ihy middle env' out step3
  | «while» prep cond ann body ihp ihb => contradiction
  | call dst name args site => contradiction
  | _ => rw [hom.leaf _ (by trivial)]; exact run

 theorem extend (rewrite : Stmt → Stmt) (hom : CodeContext.Homomorphic rewrite)
    (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value)
    (stmt : Stmt) (env env' : Symbolic.Env) (out : Option (List Value))
    (run : Symbolic.exec locals readonly lengths env stmt = .ok (env',out)) :
    Symbolic.exec targetLocals readonly lengths env (rewrite stmt) = .ok (env',out) :=
  execute rewrite hom targetLocals readonly lengths stmt env env' out
    (ExtendLocals.core_pure locals targetLocals declarations readonly lengths stmt env env' out run)

#print axioms execute
#print axioms extend
end SInline.PureRewrite
