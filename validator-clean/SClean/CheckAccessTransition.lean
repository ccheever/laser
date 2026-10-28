import SClean.StoreTransition

/-!
[inferred] Multi-field checkAccess transports the actual sequence of checks,
including errors and failing guards. The mapping preserves each result's Bool;
no scalar or initialized byte is read outside the checked access adapter.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve whole access propositions in relocated IR control.
-/
namespace SClean.CheckAccessTransition
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions PoolFrames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem map_checks {α β : Type} (names : List Name) (source : Name → EvalM α) (target : Name → EvalM β)
    (move : α → β) (equal : ∀ name, target name = (source name).map move) :
    names.mapM target = (names.mapM source).map (List.map move) := by
  induction names with
  | nil => rfl
  | cons name rest ih =>
    simp only [List.mapM_cons,equal name,ih]
    cases source name <;> cases rest.mapM source <;> rfl

theorem all_results (move : Addr → Addr) (results : List (Buffer × Field × Addr × Bool)) :
    (results.map (AccessRelocation.result move)).all (fun (_,_,_,ok) => ok) = results.all (fun (_,_,_,ok) => ok) := by
  simp [List.all_map,AccessRelocation.result,Function.comp_def]

theorem target (move : Addr → Addr) (p : Program) (a : EntryInput)
    (c : Config) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access)
    (facts : LocalAccess.Facts move p a c.frame c.state (heap c.state memory initialized accesses))
    (name : Name) (index : Expr) (fields : List Name) (write : Bool) (check : Check) :
    performStmt p (PoolConfig.config move memory initialized accesses c) (.checkAccess name index fields write check) =
      (performStmt p c (.checkAccess name index fields write check)).map (PoolConfig.transition move memory initialized accesses) := by
  have computations := map_checks fields
    (fun field => accessAddress p c.frame c.state name index field write)
    (fun field => accessAddress p (frame move c.frame) (heap c.state memory initialized accesses) name index field write)
    (AccessRelocation.result move)
    (fun field => LocalAccess.access move p a c.frame c.state (heap c.state memory initialized accesses) facts name field index write)
  unfold performStmt
  by_cases empty : fields.isEmpty = true
  · simp [empty,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp only [empty,↓reduceIte,PoolConfig.config,Bind.bind,Except.bind,Pure.pure,Except.pure,computations]
    cases result : fields.mapM (fun field => accessAddress p c.frame c.state name index field write) with
    | error message => rfl
    | ok addresses =>
      simp only [Except.map,Bind.bind,Except.bind,all_results]
      by_cases accepted : addresses.all (fun (_,_,_,ok) => ok) = true
      · simp only [accepted,↓reduceIte]; rfl
      · simp only [accepted,↓reduceIte]; rfl

#print axioms target
end SClean.CheckAccessTransition
