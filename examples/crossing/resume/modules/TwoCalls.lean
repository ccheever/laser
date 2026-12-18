-- @ref LLP 0049.017.009.000#binding-boundary-after-review
import Bind
import Clients
open Laser.Edit Laser.Edit.Prefix ImportLaw
namespace Binding

def schedule (hooks : Nat → K.Hook) : List K.Cmd :=
  [K.branch (K.lt (K.len 1) (K.len 0)) (K.seq [K.ret (K.lit 0)]) (K.seq []),
   K.branch (K.lt (K.len 0) (K.get 2)) (K.seq [K.ret (K.lit 0)]) (K.seq []),
   K.part false 3 0 (K.get 2), K.part false 4 1 (K.get 2),
   K.call (hooks 0) 5 [3,4], K.set 6 (K.get 5),
   K.branch (K.ne (K.get 6) (K.lit 0)) (K.seq [K.ret (K.sub (K.get 2) (K.get 6))]) (K.seq []),
   K.part true 7 0 (K.get 2), K.part true 8 1 (K.get 2),
   K.call (hooks 1) 9 [7,8], K.set 10 (K.get 9),
   K.ret (K.sub (K.len 0) (K.get 10))]

structure ProviderBound : Prop where
  sites : Direct.sites0 = [step 5 3 4,step 9 7 8]
  width : Direct.client0.wide = false
  opened : ∀ hooks ops n, Direct.open0 hooks ops n = schedule hooks
  closed : ∀ h n, Direct.client0Code h n = schedule (fun _ => h)

theorem boundProvider : ProviderBound := ⟨rfl,rfl,fun _ _ _ => rfl,fun _ _ => rfl⟩

theorem provider {f : Action} (svc : Service Direct.trial Direct.caller)
    (law : Provides f svc.invoke) : supplies f (Direct.client0.apply svc) := by
  intro fuel s d k h dom
  exact Resume.allCuts svc law fuel s d k h dom.edit dom.source dom.dest dom.apart
end Binding
