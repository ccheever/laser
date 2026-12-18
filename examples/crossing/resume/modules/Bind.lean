-- @ref LLP 0049.017.009.000#binding-boundary-after-review
import Consumer
import Question
open Laser.Edit Laser.Edit.Prefix ImportLaw
namespace Binding

variable (svc : Service Direct.trial Direct.caller)

-- Definitional equality includes the physical order of the three
-- arguments, the continuation after the call and all rejection paths.
theorem enters (fuel : Nat) :
    Direct.client1Code svc.invoke fuel = caller (Direct.client0.apply svc) fuel := rfl

theorem initial {p c} (g : K.Client p c) (e : g.params = [.read,.edit,.scalar])
    (s d : View) (k : Nat) (h : Heap) : g.start (actual s d k) h = some (start s d k h) := by
  unfold K.Client.start
  rw [e,ite_eq_left (by rfl)]
  unfold start
  congr 2 <;> funext i <;> match i with
    | 0 | 1 | 2 | _+3 => rfl

theorem observer {f} (law : supplies f (Direct.client0.apply svc))
    (fuel : Nat) (s d : View) (k : Nat) (h : Heap) (dom : Domain s d k) :
    Direct.client1.apply svc fuel (actual s d k) h = some (.done (observe f s d k h)) := by
  unfold K.Client.apply
  rw [initial _ rfl]
  change K.seq (Direct.client1Code svc.invoke fuel) _ = _
  rw [enters]
  exact consumer law fuel s d k h dom

#print axioms observer
end Binding

namespace Binding
def key (s : String) : List Nat := s.toUTF8.data.toList.map UInt8.toNat

def step (dst src edit : Nat) : Direct.Site :=
  ⟨key "provider",key "split",key "worker",key "checked",dst,[.read src,.edit edit]⟩

structure ConsumerBound : Prop where
  site : Direct.sites1 =
    [⟨key "app",key "last",key "provider",key "split",3,[.read 0,.edit 1,.scalar 2]⟩]
  width : Direct.client1.wide = true
  opened : ∀ hooks ops n, Direct.open1 hooks ops n = caller (ops 0) n
  closed : ∀ (svc : Service Direct.trial Direct.caller) n,
    Direct.client1Code svc.invoke n =
      Direct.open1 (fun _ => svc.invoke) (fun _ => Direct.client0.apply svc) n

theorem boundConsumer : ConsumerBound := ⟨rfl,rfl,fun _ _ _ => rfl,fun _ _ => rfl⟩
end Binding
