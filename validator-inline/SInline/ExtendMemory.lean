import SInline.ExtendReadStores
import Validator.Showcase.LexerCore.RootRecovery.Memory

-- @ref LLP 0002.003#118-s4-the-route — preserve initialized recovery read/store certificates under added private declarations.
namespace SInline.ExtendMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic RootSplit.Recovery
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

 theorem atom (lookup : StoreLookup) (locals targetLocals : List Local)
    (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value) (env : Hoare.Symbolic.Env × State) (stmt : Stmt) :
    Sound (memoryAtom lookup locals readonly lengths env stmt)
      (memoryAtom lookup targetLocals readonly lengths env stmt) := by
  intro result run
  cases stmt with
  | load dst buf idx field check =>
    obtain ⟨value,evaluated,step1⟩ := bind_ok.mp run
    obtain ⟨i,natural,step2⟩ := bind_ok.mp step1
    obtain ⟨⟨b,fld,addr⟩,foundAddress,step3⟩ := bind_ok.mp step2
    simp only [memoryAtom,evaluated,natural,foundAddress,Bind.bind,Except.bind] at run ⊢
    split at run
    next initialized =>
      simp only [initialized,↓reduceIte]
      obtain ⟨decl,found,step4⟩ := bind_ok.mp run
      have found' : locals.find? (·.name == dst) = some decl := by
        cases actual : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
      obtain ⟨target,targetFound,ty⟩ := declarations dst decl found'
      simpa only [targetFound,ty,Option.toExcept,Bind.bind,Except.bind] using step4
    next bad => contradiction
  | _ => exact run

 theorem execute (lookup : StoreLookup) (locals targetLocals : List Local)
    (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value) (stmt : Stmt)
    (env env' : Hoare.Symbolic.Env × State) (out : Option (List Value))
    (run : execTracked (memoryAtom lookup locals readonly lengths) locals readonly lengths env stmt = .ok (env',out)) :
    execTracked (memoryAtom lookup targetLocals readonly lengths) targetLocals readonly lengths env stmt = .ok (env',out) :=
  ExtendReadStores.tracked locals targetLocals declarations _ _ (atom lookup locals targetLocals declarations readonly lengths)
    readonly lengths stmt env env' out run

#print axioms execute
end SInline.ExtendMemory
