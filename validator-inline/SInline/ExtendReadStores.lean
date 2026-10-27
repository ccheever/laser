import SInline.ExtendLocals
import Validator.Showcase.LexerCore.RootSnapshot.ReadStore

-- @ref LLP 0002.003#118-s4-the-route — preserve successful tracked read/store certificates when private declarations are added.
namespace SInline.ExtendReadStores
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic Showcase.FragmentV1.Lexer.RootSplit.Snapshot
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
 theorem tracked {σ : Type} (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (atom targetAtom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Option (List Value)))
    (atoms : ∀ env stmt, Sound (atom env stmt) (targetAtom env stmt))
    (readonly : List Name) (lengths : Name → EvalM Value) (stmt : Stmt)
    (env env' : Hoare.Symbolic.Env × σ) (out : Option (List Value))
    (run : execTracked atom locals readonly lengths env stmt = .ok (env',out)) :
    execTracked targetAtom targetLocals readonly lengths env stmt = .ok (env',out) := by
  induction stmt generalizing env env' out with
  | assign n e =>
    obtain ⟨value,evaluated,step1⟩ := bind_ok.mp run
    obtain ⟨decl,found,step2⟩ := bind_ok.mp step1
    have found' : locals.find? (·.name == n) = some decl := by
      cases actual : locals.find? (·.name == n) <;> simp_all [Option.toExcept]
    obtain ⟨target,targetFound,ty⟩ := declarations n decl found'
    simpa only [execTracked,evaluated,targetFound,ty,Option.toExcept,Bind.bind,Except.bind] using step2
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihl env middle exit_ first
    simp only [execTracked,first',Bind.bind,Except.bind]
    cases exit_ with
    | none => exact ihr middle env' out step1
    | some vs => exact step1
  | ite prep cond yes no ihp ihy ihn =>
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
  | skip | guard e site code | fact f | invariant c | ret es => exact run
  | _ => exact atoms _ _ _ run


 theorem atom (lookup : StoreLookup) (locals targetLocals : List Local)
    (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value) (env : Hoare.Symbolic.Env × State) (stmt : Stmt) :
    Sound (readStoreAtom lookup locals readonly lengths env stmt)
      (readStoreAtom lookup targetLocals readonly lengths env stmt) := by
  intro result run
  cases stmt with
  | load dst buf idx field check =>
    obtain ⟨value,evaluated,step1⟩ := bind_ok.mp run
    obtain ⟨i,natural,step2⟩ := bind_ok.mp step1
    obtain ⟨⟨b,fld,addr⟩,foundAddress,step3⟩ := bind_ok.mp step2
    simp only [readStoreAtom,evaluated,natural,foundAddress,Bind.bind,Except.bind] at run ⊢
    split at run
    next bad => contradiction
    next initialized =>
      simp only [initialized,↓reduceIte]
      obtain ⟨decl,found,step4⟩ := bind_ok.mp run
      have found' : locals.find? (·.name == dst) = some decl := by
        cases actual : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
      obtain ⟨target,targetFound,ty⟩ := declarations dst decl found'
      simpa only [targetFound,ty,Option.toExcept,Bind.bind,Except.bind,Bool.false_eq_true,↓reduceIte] using step4
  | _ => exact run

 theorem readStores (lookup : StoreLookup) (locals targetLocals : List Local)
    (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value) (stmt : Stmt)
    (env env' : Hoare.Symbolic.Env × State) (out : Option (List Value))
    (run : execTracked (readStoreAtom lookup locals readonly lengths) locals readonly lengths env stmt = .ok (env',out)) :
    execTracked (readStoreAtom lookup targetLocals readonly lengths) targetLocals readonly lengths env stmt = .ok (env',out) :=
  tracked locals targetLocals declarations _ _ (atom lookup locals targetLocals declarations readonly lengths)
    readonly lengths stmt env env' out run

#print axioms tracked
#print axioms readStores
end SInline.ExtendReadStores
