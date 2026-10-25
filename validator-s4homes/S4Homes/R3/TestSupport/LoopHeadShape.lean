import S4Homes.R3.TestSupport.EntryShapes

import S4Homes.R3.Contracts

/-!
[observed] Transport of S3 `Simulation/Statements/LoopHeadShape.lean` to the
configured executable builder. Only the S4 syntax representation is changed.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved S3 control proof for configured recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def whileAfterPrep (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) : Build Unit := do
  let inner := {exits with broken := breakLabel, continued := headLabel}
  mark testLabel
  addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
  expression ctx 0 condition
  emit (.compareBranch .x64 false 0 breakLabel)
  mark bodyLabel
  statement ctx (path++[3]) inner (.loopNext prep condition ann body) body
  mark nextLabel
  addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel inner
  emit (.branch false headLabel)
  mark breakLabel
  addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits
  mark finish

theorem tail_whileAfterPrep (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) :
    Tail (whileAfterPrep ctx path exits prep condition ann body headLabel testLabel nextLabel breakLabel bodyLabel finish) := by
  unfold whileAfterPrep
  repeat' (first
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_)))

end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
