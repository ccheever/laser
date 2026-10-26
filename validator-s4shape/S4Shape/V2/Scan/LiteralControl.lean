import Validator.Showcase.FragmentV1Rules.Control

/-!
[inferred] Small evaluator composition laws used by literal lockstep instances.
They inspect no optimizer output and contain no scanLocals checker.
-- @ref LLP 0002.003#118-s4-the-route — split literal replay certificates at statement boundaries.
-/
namespace S4Shape.V2.ScanProgress.LiteralControl
open Validator Showcase.FragmentV1 Hoare.Symbolic
variable {atom : Env → Stmt → EvalM (Env × Flow)} {locals : List Local}
  {ro : List Name} {lens : Name → EvalM Value} {env env' env'' : Env}
  {prep yes no left right : Stmt} {condition : Expr} {out : Flow}

theorem guard_true {expression : Expr} {site : Site} {code : String}
    (truth : eval env lens expression = .ok (.bool true)) :
    execControl atom locals ro lens env (.guard expression site code) = .ok (env,.normal) := by
  simp only [execControl,truth,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,↓reduceIte]

theorem seq_normal (first : execControl atom locals ro lens env left = .ok (env',.normal))
    (second : execControl atom locals ro lens env' right = .ok (env'',out)) :
    execControl atom locals ro lens env (.seq left right) = .ok (env'',out) := by
  simpa only [execControl,first,Bind.bind,Except.bind] using second

theorem seq_break (first : execControl atom locals ro lens env left = .ok (env',.breakLoop)) :
    execControl atom locals ro lens env (.seq left right) = .ok (env',.breakLoop) := by
  simp only [execControl,first,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem ite_select (flag : Bool)
    (prepared : execControl atom locals ro lens env prep = .ok (env',.normal))
    (tested : eval env' lens condition = .ok (.bool flag))
    (executed : execControl atom locals ro lens env' (if flag then yes else no) = .ok (env'',out)) :
    execControl atom locals ro lens env (.ite prep condition yes no) = .ok (env'',out) := by
  cases flag <;> simpa only [Bool.false_eq_true,↓reduceIte,execControl,prepared,Bind.bind,Except.bind,tested,Value.asBool,Pure.pure,Except.pure] using executed
end S4Shape.V2.ScanProgress.LiteralControl
