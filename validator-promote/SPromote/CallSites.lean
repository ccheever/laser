import SPromote.Target

-- @ref LLP 0002.003#118-s4-the-route — lift call-site certificates to all indices while empty transfer lists stay vacuous.
namespace SPromote.CallSites
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem all_indices (predicate : Nat → Prop)
    (empty : ∀ index, Target.callAt index = [] → predicate index)
    (sites : ∀ site ∈ Target.calls, predicate site.index) (index : Nat) : predicate index := by
  cases found : Target.calls.find? (fun site => site.index == index) with
  | none =>
    apply empty index
    simp only [Target.callAt,found,Option.map_none,Option.getD_none]
  | some site =>
    have member := List.mem_of_find?_eq_some found
    have selected : (site.index == index) = true :=
      @List.find?_some Target.CallSite (fun candidate => candidate.index == index) site Target.calls found
    have key : site.index = index := beq_iff_eq.mp selected
    rw [←key]
    exact sites site member

end SPromote.CallSites
