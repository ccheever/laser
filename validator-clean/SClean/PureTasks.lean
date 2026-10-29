import SClean.ExceptTransport

/-!
[inferred] The continuation machine's tests and loop bookkeeping observe only
scalar cells and descriptor lengths. Actual memory statements remain a
separate transport obligation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain control/rank behavior under relocated canonical pools.
-/
namespace SClean.PureTasks
open Validator Showcase.FragmentV1 PoolExpressions PoolFrames PoolConfig
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def ranks (f : Frame) (s : State) (clauses : List Clause) : EvalM (List Int) :=
  clauses.mapM fun clause => do (← eval f s clause.proposition).asInt (← rankSign f clause.proposition)

theorem ranks_relocate (move : Addr → Addr) (f : Frame) (s t : State) (cells : s.cells = t.cells) (clauses : List Clause) :
    ranks (frame move f) t clauses = ranks f s clauses := by
  unfold ranks
  have same : (fun clause : Clause => do (← eval (frame move f) t clause.proposition).asInt (← rankSign (frame move f) clause.proposition)) =
      (fun clause : Clause => do (← eval f s clause.proposition).asInt (← rankSign f clause.proposition)) := by
    funext clause
    simp only [PoolExpressions.expression move f s t cells clause.proposition,PoolExpressions.rank]
  rw [same]

def supported : Showcase.FragmentV1.Task → Bool
  | .stmt statement => PureStatements.supported statement
  | _ => true

theorem task (move : Addr → Addr) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access)
    (p : Program) (c : Config) (item : Showcase.FragmentV1.Task) (eligible : supported item = true) :
    perform p (config move memory initialized accesses {c with todo := item::c.todo}) =
      (perform p {c with todo := item::c.todo}).map (transition move memory initialized accesses) := by
  cases item with
  | stmt statement => exact PureStatements.transport move memory initialized accesses p c statement eligible
  | branch condition yes no =>
    simp only [perform,config,PoolExpressions.boolean move c.frame c.state (heap c.state memory initialized accesses) rfl condition,
      ExceptTransport.map_bind,ExceptTransport.map_if]
    cases evalBool c.frame c.state condition with
    | error message => rfl
    | ok flag => cases flag <;> rfl
  | loopBreak ann =>
    simp only [perform,config,PoolExpressions.clauses move c.frame c.state (heap c.state memory initialized accesses) rfl ann.invariants,
      ExceptTransport.map_bind]
    cases checkClauses c.frame c.state ann.invariants with
    | error message => rfl
    | ok site => cases site <;> rfl
  | loopHead prep condition ann body previous =>
    simp only [perform,config,PoolExpressions.clauses move c.frame c.state (heap c.state memory initialized accesses) rfl ann.invariants,
      ExceptTransport.map_bind]
    cases checkClauses c.frame c.state ann.invariants with
    | error message => rfl
    | ok site => cases site <;> rfl
  | loopNext prep condition ann body rank => rfl
  | loopTest prep condition ann body previous =>
    simp only [perform,config,PoolExpressions.boolean move c.frame c.state (heap c.state memory initialized accesses) rfl condition,
      PoolExpressions.clauses move c.frame c.state (heap c.state memory initialized accesses) rfl ann.iterationInvariants,
      PoolExpressions.clauses move c.frame c.state (heap c.state memory initialized accesses) rfl ann.rankChecks]
    have rankSame := ranks_relocate move c.frame c.state (heap c.state memory initialized accesses) rfl (⟨ann.rank,ann.site⟩::ann.extraRanks)
    unfold ranks at rankSame
    rw [rankSame]
    simp only [ExceptTransport.map_bind,ExceptTransport.map_if,Except.map,Bind.bind,Except.bind]
    repeat' first | rfl | split

#print axioms ranks_relocate
#print axioms task
end SClean.PureTasks
