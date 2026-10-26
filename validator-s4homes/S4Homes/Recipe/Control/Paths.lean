import S4Homes.R3.Control.Branch
import S4Homes.Recipe.Control.Shape
import S4Homes.Recipe.Control.Extraction
import S4Homes.Recipe.Control.Unique
import S4Homes.Recipe.Control.NodeCode
import S4Homes.R3.Control.Paths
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

theorem statement_target {image : Image} {stream : R3.Control.Stream image} {before : List Item}
    {ctx : S4Homes.Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {stmt : Stmt} {input output : BuildState} {tail : List ControlPoint}
    (run : (S4Homes.recipeStatement ctx path exits continuation stmt).run input = .ok ((), output))
    (embedded : R3.Control.Embedded stream before output) :
    R3.Control.Target image ctx.fn ⟨path, .statement stmt, tail⟩ (R3.Control.position before input) := by
  obtain ⟨member, rest, shape⟩ := statement_root run
  obtain ⟨after, items⟩ := embedded.1
  have gathered := stream.gathered
  have shape : stream.symbolic.items = (before ++ input.items.reverse) ++
      .label (labelAt input.fresh) :: (rest ++ after) := by
    simp only [items, shape, List.append_assoc, List.cons_append]
  rw [shape] at gathered
  apply R3.Control.target_label (embedded.2 _ member) rfl rfl rfl
  simpa only [R3.Control.position, rootSymbolic, Nat.zero_add, Std.TreeMap.Raw.get?_eq_getElem?] using
    R3.Control.gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered

#print axioms statement_target
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
