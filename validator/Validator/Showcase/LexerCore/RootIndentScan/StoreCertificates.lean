import Validator.Showcase.FragmentV1Rules.Stores

/-!
[inferred] Small tracked certificates bound kernel term depth around checked
arithmetic, independently of the surrounding frozen IR tree.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compositional store and local-update certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan

theorem store_seq
    (first : Hoare.Symbolic.execTracked atom locals readonly lengths env firstStmt = .ok (middle,none))
    (second : Hoare.Symbolic.execTracked atom locals readonly lengths middle secondStmt = .ok (after,none)) :
    Hoare.Symbolic.execTracked atom locals readonly lengths env (.seq firstStmt secondStmt) = .ok (after,none) := by
  simpa only [Hoare.Symbolic.execTracked,first,Bind.bind,Except.bind] using second

theorem store_assign
    (evaluated : Hoare.Symbolic.eval env.1 lengths expr = .ok value)
    (declared : locals.find? (·.name == dst) = some decl)
    (unprotected : dst ∉ readonly) (typed : decl.ty.accepts value = true) :
    Hoare.Symbolic.execTracked atom locals readonly lengths env (.assign dst expr) =
      .ok (((dst,value)::env.1,env.2),none) := by
  simp only [Hoare.Symbolic.execTracked,evaluated,declared,unprotected,typed,Option.toExcept,
    Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]

theorem store_guard (truth : Hoare.Symbolic.eval env.1 lengths expr = .ok (.bool true)) :
    Hoare.Symbolic.execTracked atom locals readonly lengths env (.guard expr site code) = .ok (env,none) := by
  simp only [Hoare.Symbolic.execTracked,truth,Value.asBool,Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
