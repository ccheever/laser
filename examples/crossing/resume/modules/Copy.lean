-- @ref LLP 0049.017.009.000#binding-boundary-after-review
import Application
open Laser.Edit Laser.Edit.Prefix ImportLaw
namespace Binding

-- Demand independent of the configuration supplied by the provider.
def copy : Action := fun x => if x.toNat = 0 then none else some x

theorem requiredCopy :
    ConsumerBound ∧ ProviderBound ∧
    supplies copy (Direct.client0.apply Resume.connected.service) ∧
    ∀ n s d k h, Domain s d k →
      Direct.client1.apply Resume.connected.service n (actual s d k) h =
        some (.done (observe copy s d k h)) :=
  ⟨application.1,application.2.1,application.2.2.2⟩

#print axioms requiredCopy
end Binding
