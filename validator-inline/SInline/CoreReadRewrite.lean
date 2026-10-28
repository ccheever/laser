import SInline.CodeContext
import SInline.ExtendLocals
import Validator.Showcase.LexerCore.Rules.ReadExec

-- @ref LLP 0002.003#118-s4-the-route — reuse successful finite read certificates under added private homes and call-only rewriting.
namespace SInline.CoreReadRewrite
open Validator Showcase.FragmentV1 Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

 theorem execute (rewrite : Stmt → Stmt) (hom : CodeContext.Homomorphic rewrite)
    (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value) (fetch : Fetch)
    (stmt : Stmt) (env env' : Hoare.CoreRules.Symbolic.Env) (out : Option (List Value))
    (run : execWith (readAtom locals readonly lengths fetch) locals readonly lengths env stmt = .ok (env',out)) :
    execWith (readAtom targetLocals readonly lengths fetch) targetLocals readonly lengths env (rewrite stmt) = .ok (env',out) := by
   induction stmt generalizing env env' out with
   | assign n e =>
     rw [hom.leaf _ (by trivial)]
     obtain ⟨value,evaluated,step1⟩ := Hoare.Symbolic.bind_ok.mp run
     obtain ⟨decl,found,step2⟩ := Hoare.Symbolic.bind_ok.mp step1
     have found' : locals.find? (·.name == n) = some decl := by
       cases actual : locals.find? (·.name == n) <;> simp_all [Option.toExcept]
     obtain ⟨target,targetFound,ty⟩ := declarations n decl found'
     simpa only [execWith,evaluated,targetFound,ty,Option.toExcept,Bind.bind,Except.bind] using step2
   | seq left right ihl ihr =>
     rw [hom.seq]
     obtain ⟨⟨middle,exit_⟩,first,step1⟩ := Hoare.Symbolic.bind_ok.mp run
     have first' := ihl env middle exit_ first
     simp only [execWith,first',Bind.bind,Except.bind]
     cases exit_ with
     | none => exact ihr middle env' out step1
     | some vs => exact step1
   | ite prep cond yes no ihp ihy ihn =>
     rw [hom.ite]
     obtain ⟨⟨middle,exit_⟩,first,step1⟩ := Hoare.Symbolic.bind_ok.mp run
     have first' := ihp env middle exit_ first
     simp only [execWith,first',Bind.bind,Except.bind]
     cases exit_ with
     | some vs => contradiction
     | none =>
       obtain ⟨value,evaluated,step2⟩ := Hoare.Symbolic.bind_ok.mp step1
       obtain ⟨flag,tested,step3⟩ := Hoare.Symbolic.bind_ok.mp step2
       simp only [evaluated,tested,Bind.bind,Except.bind]
       cases flag
       · exact ihn middle env' out step3
       · exact ihy middle env' out step3
   | load dst buf idx field check =>
     rw [hom.leaf _ (by trivial)]
     obtain ⟨value,evaluated,step1⟩ := Hoare.Symbolic.bind_ok.mp run
     obtain ⟨i,natural,step2⟩ := Hoare.Symbolic.bind_ok.mp step1
     obtain ⟨loaded,fetched,step3⟩ := Hoare.Symbolic.bind_ok.mp step2
     obtain ⟨decl,found,step4⟩ := Hoare.Symbolic.bind_ok.mp step3
     have found' : locals.find? (·.name == dst) = some decl := by
       cases actual : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
     obtain ⟨target,targetFound,ty⟩ := declarations dst decl found'
     simpa only [execWith,readAtom,evaluated,natural,fetched,targetFound,ty,Option.toExcept,Bind.bind,Except.bind] using step4
   | «while» prep cond ann body ihp ihb => contradiction
   | call dst name args site => contradiction
   | store buf idx field value check => contradiction
   | _ => rw [hom.leaf _ (by trivial)]; exact run

theorem extend (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value) (fetch : Fetch)
    (stmt : Stmt) (env env' : Hoare.CoreRules.Symbolic.Env) (out : Option (List Value))
    (run : execWith (readAtom locals readonly lengths fetch) locals readonly lengths env stmt = .ok (env',out)) :
    execWith (readAtom targetLocals readonly lengths fetch) targetLocals readonly lengths env stmt = .ok (env',out) :=
  execute id ⟨by intros; rfl,by intros; rfl,by intros; rfl,by intros; rfl⟩
    locals targetLocals declarations readonly lengths fetch stmt env env' out run

#print axioms execute
end SInline.CoreReadRewrite
