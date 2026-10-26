import S4Shape.V2.RootMemory.Cells
import Validator.Showcase.LexerCore.RootInit.Execute

-- @ref LLP 0002.003#118-s4-the-route — certify the literal initialization blocks separately from its arithmetic assertion prefix.
namespace S4Shape.V2.RootMemory.InitialScalar
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit.Init (env lengths)
set_option maxRecDepth 32768
set_option maxHeartbeats 2000000

def first : Stmt := RootSplit.left shapeRoot.body
def second : Stmt := RootSplit.left (RootSplit.right shapeRoot.body)
def stores : Stmt := RootSplit.left (RootSplit.right (RootSplit.right shapeRoot.body))
def consumed : Stmt := RootSplit.left (RootSplit.left (RootSplit.right (RootSplit.right (RootSplit.right shapeRoot.body))))

def assertEnv (a : EntryInput) : Symbolic.Env :=
  [("$shortCircuitResult21",.bool true),("$shortCircuitResult21",.bool true),
   ("$shortCircuitResult9",.bool true),("$shortCircuitResult9",.bool true)] ++ env a

def resultEnv (a : EntryInput) : Symbolic.Env :=
  [("count@5214",u64 1),("s@5117.second",u32 0),("s@5117.first",u32 0),
   ("s@5117.seen",u64 0),("s@5117.base",u64 0),("s@5117.line",u32 0),
   ("s@5117.depth",u64 0),("s@5117.nref",u64 0),("s@5117.ntok",u64 0)] ++ assertEnv a

theorem counter_exec (a : EntryInput) :
    Symbolic.exec shapeRoot.locals (shapeRoot.params.flatMap paramNames) (lengths a) (assertEnv a)
      second = .ok (resultEnv a,none) := rfl

theorem stores_exec (a : EntryInput) (s : State) :
    Hoare.Symbolic.execTracked (Hoare.storeAtom (RootSplit.Init.levelLookup a) (lengths a))
      shapeRoot.locals (shapeRoot.params.flatMap paramNames) (lengths a) (resultEnv a,s) stores =
        .ok ((resultEnv a,RootSplit.Init.model a s),none) := rfl

def headerEnv (a : EntryInput) : Symbolic.Env := ("consumed@5293",u64 a.n) :: resultEnv a

theorem consumed_exec (a : EntryInput) :
    Symbolic.exec shapeRoot.locals (shapeRoot.params.flatMap paramNames) (lengths a) (resultEnv a)
      consumed = .ok (headerEnv a,none) := rfl

#print axioms counter_exec
#print axioms stores_exec
#print axioms consumed_exec
end S4Shape.V2.RootMemory.InitialScalar
