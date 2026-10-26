import S4Homes.Recipe.TestSupport.EntryShapes
import S4Homes.R3.Contracts
import S4Homes.R3.TestSupport.LoopHeadShape
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.TestSupport
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Simulation.Statements (bind_ok)

def whileAfterPrep (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) : Build Unit := do
  let inner := {exits with broken := breakLabel, continued := headLabel}
  mark testLabel
  addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
  recipeExpression ctx 0 condition
  emit (.compareBranch .x64 false 0 breakLabel)
  mark bodyLabel
  recipeStatement ctx (path++[3]) inner (.loopNext prep condition ann body) body
  mark nextLabel
  addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel inner
  emit (.branch false headLabel)
  mark breakLabel
  addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits
  mark finish

theorem tail_whileAfterPrep (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) :
    R3.TestSupport.Tail (whileAfterPrep ctx path exits prep condition ann body headLabel testLabel nextLabel breakLabel bodyLabel finish) := by
  unfold whileAfterPrep
  repeat' (first
    | exact R3.TestSupport.tail_emit _
    | exact R3.TestSupport.tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine R3.TestSupport.tail_bind _ _ ?_ (fun value => ?_)))

end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
