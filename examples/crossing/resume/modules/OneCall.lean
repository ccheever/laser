-- @ref LLP 0049.017.009.000#binding-boundary-after-review
import Bind

open Laser.Edit Laser.Edit.Prefix ImportLaw
namespace Binding

def schedule (hooks : Nat → K.Hook) : List K.Cmd :=
  [K.branch (K.lt (K.len 1) (K.len 0)) (K.seq [K.ret (K.lit 0)]) (K.seq []),
   K.branch (K.lt (K.len 0) (K.get 2)) (K.seq [K.ret (K.lit 0)]) (K.seq []),
   K.call (hooks 0) 3 [0,1], K.set 4 (K.get 3),
   K.ret (K.sub (K.len 0) (K.get 4))]

structure ProviderBound : Prop where
  sites : Direct.sites0 = [step 3 0 1]
  width : Direct.client0.wide = false
  opened : ∀ hooks ops n, Direct.open0 hooks ops n = schedule hooks
  closed : ∀ h n, Direct.client0Code h n = schedule (fun _ => h)

theorem boundProvider : ProviderBound := ⟨rfl,rfl,fun _ _ _ => rfl,fun _ _ => rfl⟩

theorem provider {f : Action} (svc : Service Direct.trial Direct.caller)
    (law : Provides f svc.invoke) : supplies f (Direct.client0.apply svc) := by
  intro fuel s d k h dom
  unfold K.Client.apply
  rw [initial _ rfl]
  change K.seq (Direct.client0Code svc.invoke fuel) (start s d k h) = _
  by_cases short : d.len < s.len
  · simp [count,short,Direct.client0Code,K.seq,K.follow,K.branch,K.lt,K.cmp,K.len,start,K.ret,K.lit]
  by_cases cut : s.len < k
  · simp [count,short,cut,Direct.client0Code,K.seq,K.follow,K.branch,K.lt,K.cmp,K.len,K.get,start,K.ret,K.lit]
  have fit : Fits s d := ⟨by omega,dom.edit,dom.source,dom.dest,by have := dom.apart; omega⟩
  let st := start s d k h
  have run : K.call svc.invoke 3 [0,1] st =
      let r := walk f s.len s.base d.base h
      some (.more {st.set 3 r.status with heap := r.heap}) := by
    unfold K.call
    rw [law (K.actual st [0,1]) fit]
    rfl
  simp [count,short,cut,Direct.client0Code,K.seq,K.follow,K.branch,K.lt,K.cmp,K.len,K.get,start,K.ret,K.lit]
  unfold st start at run
  rw [run]
  simp [K.State.set,K.set,K.sub,K.binary,K.get,K.len,bound]
end Binding
