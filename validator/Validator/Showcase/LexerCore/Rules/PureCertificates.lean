import Validator.Showcase.LexerCore.Rules.Pure

/-!
[inferred] Small scalar certificates avoid deeply nested monadic simplification
proofs when a checked arithmetic guard separates assignment groups.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compositional finite scalar certificates.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
variable {locals : List Local} {readonly : List Name} {lengths : Name → EvalM Value}
  {env env' env'' : Env} {dst : Name} {expr : Expr} {decl : Local} {value : Value}
  {left right : Stmt} {out : Option (List Value)}

 theorem pure_assign (evaluated : eval env lengths expr = .ok value)
    (declared : locals.find? (·.name == dst) = some decl)
    (unprotected : dst ∉ readonly) (typed : decl.ty.accepts value = true) :
    exec locals readonly lengths env (.assign dst expr) = .ok ((dst,value)::env,none) := by
  simp only [exec,evaluated,declared,Option.toExcept,Bind.bind,Except.bind,unprotected,typed,
    ↓reduceIte,Pure.pure,Except.pure]

 theorem pure_guard (truth : eval env lengths expr = .ok (.bool true)) :
    exec locals readonly lengths env (.guard expr site code) = .ok (env,none) := by
  simp only [exec,truth,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,↓reduceIte]

 theorem pure_seq (first : exec locals readonly lengths env left = .ok (env',none))
    (second : exec locals readonly lengths env' right = .ok (env'',out)) :
    exec locals readonly lengths env (.seq left right) = .ok (env'',out) := by
  simpa only [exec,first,Bind.bind,Except.bind] using second
end Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
