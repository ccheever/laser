import SInline.FocusRewrite

-- @ref LLP 0002.003#118-s4-the-route — successful prefix zippers preserve an arbitrary enclosing continuation.
namespace SInline.FocusAppend
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem execute {σ : Type}
    (run : (Hoare.CoreRules.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.CoreRules.Symbolic.Env × σ) × Option (List Value)))
    (lengths : Name → EvalM Value) (route : Focus) (stmt : Stmt) (base rest : List Task)
    (env env' : Hoare.CoreRules.Symbolic.Env × σ) (tasks : List Task)
    (ran : focusRun run lengths route stmt base env = .ok (env',tasks)) :
    focusRun run lengths route stmt (base++rest) env = .ok (env',tasks++rest) := by
  induction route generalizing stmt base env env' tasks with
  | here => cases ran; rfl
  | left route ih =>
    cases stmt <;> simp only [focusRun] at ran <;> try contradiction
    rename_i first second
    exact ih first (.stmt second::base) env env' tasks ran
  | right route ih =>
    cases stmt <;> simp only [focusRun] at ran <;> try contradiction
    rename_i first second
    obtain ⟨⟨middle,out⟩,first,after⟩ := Hoare.Symbolic.bind_ok.mp ran
    cases out with
    | some vs => contradiction
    | none =>
      simp only [focusRun,first,Bind.bind,Except.bind,Option.isSome_none,Bool.false_eq_true,↓reduceIte]
      exact ih second base middle env' tasks after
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
        simp only [focusRun,first,evaluated,tested,Bind.bind,Except.bind,Option.isSome_none,Bool.false_eq_true,↓reduceIte]
        exact ih yes base middle env' tasks after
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
        simp only [focusRun,first,evaluated,tested,Bind.bind,Except.bind,Option.isSome_none,Bool.false_eq_true,↓reduceIte]
        exact ih no base middle env' tasks after

#print axioms execute
end SInline.FocusAppend
