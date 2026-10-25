import Validator.Showcase.LexerCore.Rules.Control

/-!
[inferred] Small evaluator certificates compose without reducing an entire
scalar path in one kernel term. Their soundness is `execControl_sound`.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked scalar proof certificates.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
variable {atom : Env → Stmt → EvalM (Env × Flow)} {locals : List Local}
  {readonly : List Name} {lengths : Name → EvalM Value} {env env' env'' : Env}
  {dst : Name} {expr : Expr} {decl : Local} {value : Value} {out : Flow}
  {left right : Stmt}

theorem cert_assign (evaluated : eval env lengths expr = .ok value)
    (declared : locals.find? (·.name == dst) = some decl)
    (unprotected : dst ∉ readonly) (typed : decl.ty.accepts value = true) :
    execControl atom locals readonly lengths env (.assign dst expr) =
      .ok ((dst,value)::env,.normal) := by
  simp only [execControl,evaluated,declared,Option.toExcept,Bind.bind,Except.bind,
    unprotected,typed,↓reduceIte,Pure.pure,Except.pure]

theorem cert_guard (truth : eval env lengths expr = .ok (.bool true)) :
    execControl atom locals readonly lengths env (.guard expr site code) = .ok (env,.normal) := by
  simp only [execControl,truth,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,↓reduceIte]

theorem cert_seq (first : execControl atom locals readonly lengths env left = .ok (env',.normal))
    (second : execControl atom locals readonly lengths env' right = .ok (env'',out)) :
    execControl atom locals readonly lengths env (.seq left right) = .ok (env'',out) := by
  simpa only [execControl,first,Bind.bind,Except.bind] using second

end Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
