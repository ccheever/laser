import SInline.CodeContext
import Validator.Showcase.LexerCore.RootIndentScan.Focus

-- @ref LLP 0002.003#118-s4-the-route — a single zipper law transports successful prefix certificates and every caller continuation beneath call-only rewriting.
namespace SInline.FocusRewrite
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

 theorem execute {σ : Type} (rewrite : Stmt → Stmt) (hom : CodeContext.Homomorphic rewrite)
    (run targetRun : (Hoare.CoreRules.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.CoreRules.Symbolic.Env × σ) × Option (List Value)))
    (atoms : ∀ env stmt env', run env stmt = .ok (env',none) → targetRun env (rewrite stmt) = .ok (env',none))
    (lengths : Name → EvalM Value) (route : Focus) (stmt : Stmt) (rest : List Task)
    (env env' : Hoare.CoreRules.Symbolic.Env × σ) (tasks : List Task)
    (ran : focusRun run lengths route stmt rest env = .ok (env',tasks)) :
    focusRun targetRun lengths route (rewrite stmt) (rest.map (CodeContext.task rewrite)) env =
      .ok (env',tasks.map (CodeContext.task rewrite)) := by
   induction route generalizing stmt rest env env' tasks with
   | here =>
     cases ran
     rfl
   | left route ih =>
     cases stmt <;> simp only [focusRun] at ran <;> try contradiction
     rename_i first second
     rw [hom.seq]
     exact ih first (.stmt second::rest) env env' tasks ran
   | right route ih =>
     cases stmt <;> simp only [focusRun] at ran <;> try contradiction
     rename_i first second
     obtain ⟨⟨middle,out⟩,first,after⟩ := Hoare.Symbolic.bind_ok.mp ran
     cases out with
     | some vs => contradiction
     | none =>
       rw [hom.seq]
       simp only [focusRun,atoms env _ middle first,Bind.bind,Except.bind,Option.isSome_none,Bool.false_eq_true,↓reduceIte]
       exact ih second rest middle env' tasks after
   | yes route ih =>
     cases stmt <;> simp only [focusRun] at ran <;> try contradiction
     rename_i prep cond yes no
     obtain ⟨⟨middle,out⟩,first,after⟩ := Hoare.Symbolic.bind_ok.mp ran
     cases out with
     | some vs => contradiction
     | none =>
       obtain ⟨value,evaluated,after⟩ := Hoare.Symbolic.bind_ok.mp after
       obtain ⟨flag,tested,after⟩ := Hoare.Symbolic.bind_ok.mp after
       cases flag with
       | false => contradiction
       | true =>
         rw [hom.ite]
         simp only [focusRun,atoms env _ middle first,evaluated,tested,Bind.bind,Except.bind,Option.isSome_none,Bool.false_eq_true,↓reduceIte]
         exact ih yes rest middle env' tasks after
   | no route ih =>
     cases stmt <;> simp only [focusRun] at ran <;> try contradiction
     rename_i prep cond yes no
     obtain ⟨⟨middle,out⟩,first,after⟩ := Hoare.Symbolic.bind_ok.mp ran
     cases out with
     | some vs => contradiction
     | none =>
       obtain ⟨value,evaluated,after⟩ := Hoare.Symbolic.bind_ok.mp after
       obtain ⟨flag,tested,after⟩ := Hoare.Symbolic.bind_ok.mp after
       cases flag with
       | true => contradiction
       | false =>
         rw [hom.ite]
         simp only [focusRun,atoms env _ middle first,evaluated,tested,Bind.bind,Except.bind,Option.isSome_none,Bool.false_eq_true,↓reduceIte]
         exact ih no rest middle env' tasks after

#print axioms execute
end SInline.FocusRewrite
