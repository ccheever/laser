import S4Homes.R3.Contracts
import Validator.Lower.FragmentV1.Simulation.Statements.Context
import S4Homes.R3.Control.PreparationSupport
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Showcase.FragmentV1
open Simulation.Statements (bind_ok function_lookup)

theorem function_loop_preparations_supported {p : Program} {candidate : AllocationCandidate}
    {image : Image} (h : Recipe.Static atomicWide p candidate image) {name : Name} {fn : Function}
    (lookup : p.function name = .ok fn) :
    Certificate.loopPreparationsSupported fn.body = true :=
  List.all_eq_true.mp (R3.Control.compiled_loop_preparations_supported h.compiled) fn
    (function_lookup lookup).1

#print axioms function_loop_preparations_supported
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
