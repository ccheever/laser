import SClean.PoolCallPreparation
import SClean.PoolIdentity

/-!
[inferred] All non-memory statement constructors commute with relocated pool
frames and arbitrary heap replacement. Calls and returns use their checked
frame/argument adapters; expression evaluation retains exact scalar cells.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reduce IR pool transport to its actual memory operations.
-/
namespace SClean.PureStatements
open Validator Showcase.FragmentV1 PoolExpressions PoolFrames PoolConfig
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def supported : Stmt → Bool
  | .checkAccess .. | .load .. | .store .. | .loadLane .. | .storeLane .. => false
  | _ => true

theorem transport (move : Addr → Addr) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access)
    (p : Program) (c : Config) (statement : Stmt) (eligible : supported statement = true) :
    performStmt p (config move memory initialized accesses c) statement =
      (performStmt p c statement).map (transition move memory initialized accesses) := by
  cases statement with
  | skip | seq first second | ite prep condition yes no | «while» prep condition ann body => rfl
  | assign destination expr =>
    simp only [performStmt,config,PoolExpressions.expression move c.frame c.state (heap c.state memory initialized accesses) rfl expr,PoolFrames.write]
    cases evaluated : eval c.frame c.state expr with
    | error message => rfl
    | ok value =>
      simp only [evaluated,Bind.bind,Except.bind]
      cases c.frame.write c.state destination value <;> rfl
  | guard expr site code =>
    simp only [performStmt,config,PoolExpressions.boolean move c.frame c.state (heap c.state memory initialized accesses) rfl expr]
    cases evaluated : evalBool c.frame c.state expr with
    | error message => rfl
    | ok flag => cases flag <;> rfl
  | fact fact =>
    simp only [performStmt,config,PoolExpressions.boolean move c.frame c.state (heap c.state memory initialized accesses) rfl fact.proposition]
    cases evaluated : evalBool c.frame c.state fact.proposition with
    | error message => rfl
    | ok flag => cases flag <;> rfl
  | invariant clause =>
    simp only [performStmt,config,PoolExpressions.boolean move c.frame c.state (heap c.state memory initialized accesses) rfl clause.proposition]
    cases evaluated : evalBool c.frame c.state clause.proposition with
    | error message => rfl
    | ok flag => cases flag <;> rfl
  | call destinations name arguments site =>
    simp only [performStmt,PoolCallPreparation.prepare]
    cases prepareCall p c destinations name arguments <;> rfl
  | ret expressions =>
    simp only [performStmt,config,PoolExpressions.expressions move c.frame c.state (heap c.state memory initialized accesses) rfl expressions]
    cases evaluated : evalList c.frame c.state expressions with
    | error message => rfl
    | ok values =>
      simp only [evaluated,Bind.bind,Except.bind]
      have returns := PoolConfig.returns move memory initialized accesses c values
      unfold config at returns
      exact returns
  | breakLoop =>
    simp only [performStmt,config]
    cases loopExit false c.todo <;> rfl
  | continueLoop =>
    simp only [performStmt,config]
    cases loopExit true c.todo <;> rfl
  | _ => contradiction

#print axioms transport
end SClean.PureStatements
