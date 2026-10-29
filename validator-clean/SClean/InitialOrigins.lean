import SClean.LinkFacts00
import SClean.LinksSound

/-!
[inferred] The root link certificate contains only the caller's host return
origin. Both address interpretations therefore hold initially, independently
of arbitrary uninitialized saved-link slots.
-- @ref LLP 0002.003#34-producers — initialize real saved-link provenance from the checked root facts.
-/
namespace SClean.InitialOrigins
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Links.proposal Demand.proposal

theorem reachable : (Links.atRow 0 0).reachable = true := by
  have checked := LinkFacts00.initial
  simp only [Links.initialCheck,Bool.and_eq_true] at checked
  exact checked.1.1

theorem holds (values : Nat → Addr) (frame : Addr) (state : Arm64.State) (host : values 0 = state.x 30) :
    LinksSound.Holds values frame (Links.atRow 0 0) state := by
  have checked := LinkFacts00.initial
  simp only [Links.initialCheck,Bool.and_eq_true] at checked
  intro q tag known
  have member := SPromote.AbstractSound.lookup_member q tag _ known
  have same : (q,tag) = (30,0) := of_decide_eq_true (List.all_eq_true.mp checked.1.2 (q,tag) member)
  cases same
  simpa [SPromote.Links.view,SPromote.WordView.view] using host.symm

#print axioms holds
end SClean.InitialOrigins
