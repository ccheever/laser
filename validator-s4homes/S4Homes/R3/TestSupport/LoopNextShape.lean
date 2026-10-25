import S4Homes.R3.TestSupport.EntryShapes

import S4Homes.R3.Contracts

/-!
[observed] Transport of S3 `Simulation/Statements/LoopNextShape.lean` to the
configured executable builder. Only the S4 syntax representation is changed.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved S3 control proof for configured recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def whileBeforeNext (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel _nextLabel breakLabel bodyLabel : Label) : Build Unit := do
  let inner := {exits with broken := breakLabel, continued := headLabel}
  statement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
  mark testLabel
  addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
  expression ctx 0 condition
  emit (.compareBranch .x64 false 0 breakLabel)
  mark bodyLabel
  statement ctx (path++[3]) inner (.loopNext prep condition ann body) body

def nextSymbolic (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[4], .loopNext prep condition ann body, labelAt (fresh+4), labelAt (fresh+5),
    exits.returned, labelAt (fresh+5), labelAt (fresh+2)⟩

def breakSymbolic (ctx : Context) (path : List Nat) (exits : Exits) (ann : LoopAnn) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[5], .loopBreak ann, labelAt (fresh+5), labelAt (fresh+5),
    exits.returned, exits.broken, exits.continued⟩

def whileFinal (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : Build Unit := do
  let inner := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  mark (labelAt (fresh+4))
  addNode ctx (path++[4]) (.loopNext prep condition ann body) (labelAt (fresh+4)) (labelAt (fresh+5)) inner
  emit (.branch false (labelAt (fresh+2)))
  mark (labelAt (fresh+5))
  addNode ctx (path++[5]) (.loopBreak ann) (labelAt (fresh+5)) (labelAt (fresh+5)) exits
  mark (labelAt (fresh+1))

end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
