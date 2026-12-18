-- @ref LLP 0049.017.009.000#binding-boundary-after-review
import Guard
import Plan
open Laser.Edit Laser.Edit.Prefix ImportLaw
namespace Binding

-- The endpoint includes the two structural checks as well as the
-- closed result. No hypothetical provider or runtime choice remains.
theorem application :
    ConsumerBound ∧ ProviderBound ∧
    (∀ a, valid Direct.caller.toProfile a.views →
      Resume.connected.service.invoke a = some (Resume.expect a)) ∧
    supplies (Resume.action Resume.op) (Direct.client0.apply Resume.connected.service) ∧
    ∀ n s d k h, Domain s d k →
      Direct.client1.apply Resume.connected.service n (actual s d k) h =
        some (.done (observe (Resume.action Resume.op) s d k h)) := by
  have law := provider Resume.connected.service Resume.provides
  exact ⟨boundConsumer,boundProvider,Resume.connected.invoke,law,observer Resume.connected.service law⟩

#print axioms application
end Binding
