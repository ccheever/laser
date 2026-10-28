import SPromote.Links

/-!
[inferred] LR-origin facts may describe only LR and designated saved-link
cells. This is checked independently of the demand analysis, so an ordinary
scalar write cannot silently preserve an invented pointer-origin fact.
-- @ref LLP 0002.003#118-s4-the-route — validate the domain of the return-address relation.
-/
namespace SPromote.OriginShape
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def allowed (location : Nat) : Bool := location == 30 ||
  (decide (100000 ≤ location) && Context.links.contains (location-100000))

def blockCheck (index : Nat) : Bool :=
  match Links.blocks[index]? with
  | none => false
  | some block => block.all (fun facts => facts.known.all (fun pair => allowed pair.1))

theorem known_allowed (facts : Links.Facts) (checked : facts.known.all (fun pair => allowed pair.1) = true)
    (location tag : Nat) (found : Abstract.lookup location facts.known = some tag) :
    location = 30 ∨ 100000 ≤ location ∧ location-100000 ∈ Context.links := by
  have member := AbstractSound.lookup_member location tag _ found
  have valid := List.all_eq_true.mp checked (location,tag) member
  simpa only [allowed,Bool.or_eq_true,Bool.and_eq_true,beq_iff_eq,decide_eq_true_eq,
    List.contains_iff_mem] using valid

end SPromote.OriginShape
