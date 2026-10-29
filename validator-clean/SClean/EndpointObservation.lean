import SClean.ReferenceEntry
import SPromote.Observation

/-!
[inferred] The scanner observation depends only on three returned counts,
output bytes and initialized ghosts. Reference image placement and pool bases
are absent from this final initialized observation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transfer the actual reference observation to the cleaned endpoint.
-/
namespace SClean.EndpointObservation
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem machine (a : EntryInput) (base : Nat) (source target : FragmentV1Machine.State)
    (results : ∀ r : Fin 31, r.val ∈ [0,1,2] → source.machine.x r = target.machine.x r)
    (tokens : ∀ i, i < 16*a.tokenCapacity → source.machine.mem (a.tokens+BitVec.ofNat 64 i) = target.machine.mem (a.tokens+BitVec.ofNat 64 i) ∧
      source.initialized (a.tokens+BitVec.ofNat 64 i) = target.initialized (a.tokens+BitVec.ofNat 64 i))
    (refusals : ∀ i, i < 240 → source.machine.mem (a.refusals+BitVec.ofNat 64 i) = target.machine.mem (a.refusals+BitVec.ofNat 64 i) ∧
      source.initialized (a.refusals+BitVec.ofNat 64 i) = target.initialized (a.refusals+BitVec.ofNat 64 i))
    (observation : Observation)
    (observed : SPromote.promotedImage.machine.observation (ReferenceEntry.input a base) source = some observation) :
    cleanImage.machine.observation a target = some observation := by
  change observeChecked a source.machine.mem source.initialized (source.machine.x 0).toNat (source.machine.x 1).toNat (source.machine.x 2).toNat = some observation at observed
  change observeChecked a target.machine.mem target.initialized (target.machine.x 0).toNat (target.machine.x 1).toNat (target.machine.x 2).toNat = some observation
  rw [←results 0 (by decide),←results 1 (by decide),←results 2 (by decide)]
  exact SPromote.Observation.checked a source target tokens refusals _ _ _ observation observed

#print axioms machine
end SClean.EndpointObservation
