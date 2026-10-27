import SInline.CodeContext
import SInline.ExtendReadStores

-- @ref LLP 0002.003#118-s4-the-route — successful tracked prefixes transport structurally; only executed primitive replacements require a realization.
namespace SInline.TrackedRewrite
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

 theorem execute {σ : Type} (rewrite : Stmt → Stmt) (hom : CodeContext.Homomorphic rewrite)
    (atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Option (List Value)))
    (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (atomic : ∀ stmt env env' out, atom env stmt = .ok (env',out) →
      execTracked atom locals readonly lengths env (rewrite stmt) = .ok (env',out))
    (stmt : Stmt) (env env' : Hoare.Symbolic.Env × σ) (out : Option (List Value))
    (run : execTracked atom locals readonly lengths env stmt = .ok (env',out)) :
    execTracked atom locals readonly lengths env (rewrite stmt) = .ok (env',out) := by
   induction stmt generalizing env env' out with
   | seq left right ihl ihr =>
     rw [hom.seq]
     obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
     have first' := ihl env middle exit_ first
     simp only [execTracked,first',Bind.bind,Except.bind]
     cases exit_ with
     | none => exact ihr middle env' out step1
     | some vs => exact step1
   | ite prep cond yes no ihp ihy ihn =>
     rw [hom.ite]
     obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
     have first' := ihp env middle exit_ first
     simp only [execTracked,first',Bind.bind,Except.bind]
     cases exit_ with
     | some vs => contradiction
     | none =>
       obtain ⟨value,evaluated,step2⟩ := bind_ok.mp step1
       obtain ⟨flag,tested,step3⟩ := bind_ok.mp step2
       simp only [evaluated,tested,Bind.bind,Except.bind]
       cases flag
       · exact ihn middle env' out step3
       · exact ihy middle env' out step3
   | skip | assign dst e | guard e site code | fact f | invariant c | ret es =>
     rw [hom.leaf _ (by trivial)]; exact run
   | _ => exact atomic _ _ _ _ run

 theorem stores (rewrite : Stmt → Stmt) (hom : CodeContext.Homomorphic rewrite)
    (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (lookup : StoreLookup) (readonly : List Name) (lengths : Name → EvalM Value)
    (stmt : Stmt) (env env' : Hoare.Symbolic.Env × State) (out : Option (List Value))
    (run : execTracked (storeAtom lookup lengths) locals readonly lengths env stmt = .ok (env',out)) :
    execTracked (storeAtom lookup lengths) targetLocals readonly lengths env (rewrite stmt) = .ok (env',out) := by
   apply execute rewrite hom (storeAtom lookup lengths) targetLocals readonly lengths (by
     intro stmt env env' out ran
     cases stmt with
     | store buf idx field value check | checkAccess buf idx fields write check => rw [hom.leaf _ (by trivial)]; exact ran
     | _ => contradiction)
   exact ExtendReadStores.tracked locals targetLocals declarations _ _ (fun _ _ => .refl _) readonly lengths stmt env env' out run

#print axioms execute
#print axioms stores
end SInline.TrackedRewrite
