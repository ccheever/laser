import S4Homes.R3.Contracts
import Validator.Lower.FragmentV1.Simulation.Statements.Source
import S4Homes.Recipe.Control.Metadata
import S4Homes.R3.TestSupport.Metadata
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
 theorem nodes_expression (ctx : S4Homes.Context) (depth : Nat) (expr : Showcase.FragmentV1.Expr) :
    R3.TestSupport.NoNodes (S4Homes.recipeExpression ctx depth expr) :=
  Recipe.Control.nodes_expression ctx depth expr
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
