import S4Homes.Recipe.Functions
import S4Homes.R3.ResolverTransport
import S4Homes.R3.Control.Labels
import Validator.Lower.FragmentV1.Simulation.Statements.GlobalNodes
import S4Homes.R3.Control.Stream
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution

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

theorem static_stream {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) :
    ∃ stream : R3.Control.Stream image, S4Homes.recipeProgram atomicWide p image.allocation = .ok stream.symbolic := by
  obtain ⟨symbolic, labels, bytes, all, lowered, gathered, resolved, nodes, _⟩ := static_resolution h
  exact ⟨⟨symbolic, labels, all, bytes, gathered, resolved, nodes⟩, lowered⟩

#print axioms static_stream
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
