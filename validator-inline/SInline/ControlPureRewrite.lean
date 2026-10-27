import SInline.ExtendControl
import SInline.CodeContext
import S4Shape.V2.ScanJoint.Control

-- @ref LLP 0002.003#118-s4-the-route — preserve successful structured scalar control certificates beneath call-only substitution.
namespace SInline.ControlPureRewrite
open Validator Showcase.FragmentV1 Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanJoint
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem execute (rewrite : Stmt → Stmt) (hom : CodeContext.Homomorphic rewrite)
    (locals : List Local) (readonly : List Name) (stmt : Stmt)
    (env env' : Symbolic.Env) (out : Flow)
    (run : pureExec locals readonly env stmt = .ok (env',out)) :
    pureExec locals readonly env (rewrite stmt) = .ok (env',out) := by
  induction stmt generalizing env env' out with
  | seq left right ihl ihr =>
    rw [hom.seq]
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihl env middle exit_ first
    dsimp only [pureExec] at first'
    simp only [pureExec,execControl,first',Bind.bind,Except.bind]
    cases exit_ with
    | normal => exact ihr middle env' out step1
    | returned vs | breakLoop | continueLoop => exact step1
  | ite prep cond yes no ihp ihy ihn =>
    rw [hom.ite]
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihp env middle exit_ first
    dsimp only [pureExec] at first'
    simp only [pureExec,execControl,first',Bind.bind,Except.bind]
    cases exit_ with
    | returned vs | breakLoop | continueLoop => contradiction
    | normal =>
      obtain ⟨value,evaluated,step2⟩ := bind_ok.mp step1
      obtain ⟨flag,tested,step3⟩ := bind_ok.mp step2
      simp only [evaluated,tested,Bind.bind,Except.bind]
      cases flag
      · exact ihn middle env' out step3
      · exact ihy middle env' out step3
  | «while» prep cond ann body ihp ihb => contradiction
  | call dst name args site => contradiction
  | load dst buf idx field check => contradiction
  | store buf idx field value check => contradiction
  | _ => rw [hom.leaf _ (by trivial)]; exact run

theorem extend (rewrite : Stmt → Stmt) (hom : CodeContext.Homomorphic rewrite)
    (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (stmt : Stmt) (env env' : Symbolic.Env) (out : Flow)
    (run : pureExec locals readonly env stmt = .ok (env',out)) :
    pureExec targetLocals readonly env (rewrite stmt) = .ok (env',out) :=
  execute rewrite hom targetLocals readonly stmt env env' out
    (ExtendControl.control locals targetLocals declarations noAtom noAtom (by intros; exact .refl _)
      readonly noLengths stmt env env' out run)

#print axioms extend
end SInline.ControlPureRewrite
