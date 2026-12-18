import Question
import Prefix

-- @ref LLP 0049.017.008#revision — no assumption about the image,
-- operation, placement or bounds of a particular implementation.
open Laser.Edit Laser.Edit.Prefix
namespace Resume
set_option maxRecDepth 4096

def start (s d : View) (cut : Nat) (h : Heap) : K.State :=
  ⟨fun i => match i with | 0 => s | 1 => d | _ => ⟨0,0⟩,
  h, fun i => if i = 2 then cut else 0⟩

theorem call {f : Action} {hook : K.Hook} (law : Provides f hook)
    (s : K.State) (dst a b : Nat) (fit : Fits (s.views a) (s.views b)) :
    K.call hook dst [a,b] s =
      let out := walk f (s.views a).len (s.views a).base (s.views b).base s.heap
      some (.more {s.set dst out.status with heap := out.heap}) := by
  unfold K.call
  rw [law (K.actual s [a,b]) fit]
  rfl

theorem split {f : Action} {hook : K.Hook} (law : Provides f hook)
    (fuel : Nat) (s d : View) (cut : Nat) (h : Heap) (fit : Fits s d) (ok : cut ≤ s.len) :
    K.seq (Direct.client0Code hook fuel) (start s d cut h) =
      let out := walk f s.len s.base d.base h
      some (.done ⟨s.len-out.status,out.heap⟩) := by
  have cap := fit.size
  have capacity : cut ≤ d.len := Nat.le_trans ok cap
  simp [Direct.client0Code,K.seq,K.follow,K.branch,K.lt,K.cmp,K.len,K.get,
    start,K.part,K.State.bindView, Nat.not_lt.mpr cap,Nat.not_lt.mpr ok,ok,capacity]
  rw [call law _ _ _ _ (fit.head cut ok)]
  have full := append f (s.len-cut) cut s.base d.base h
  rw [Nat.add_sub_of_le ok] at full
  have le := bound f cut s.base d.base h
  rw [full]
  by_cases complete : (walk f cut s.base d.base h).status = 0
  · simp [K.set,K.State.set,K.ne,K.cmp,K.get,K.lit,complete,capacity,ok]
    rw [call law _ _ _ _ (fit.tail cut ok)]
    have rest := bound f (s.len-cut) (s.base+cut) (d.base+cut) (walk f cut s.base d.base h).heap
    simp [K.State.set,K.get,K.ret,K.sub,K.binary,K.len,
      show (walk f (s.len-cut) (s.base+cut) (d.base+cut) (walk f cut s.base d.base h).heap).status ≤ s.len by omega]
  · simp [K.set,K.State.set,K.ne,K.cmp,K.get,K.lit,complete,K.ret,K.sub,K.binary,le]
    omega


def args (s d : View) (k : Nat) : List K.Arg := [.read s,.edit d,.scalar k]

theorem initial {p c} (g : K.Client p c) (e : g.params = [.read,.edit,.scalar])
    (s d : View) (k : Nat) (h : Heap) : g.start (args s d k) h = some (start s d k h) := by
  unfold K.Client.start
  rw [e,ite_eq_left (by rfl)]
  unfold start
  congr 2 <;> funext i <;> match i with
    | 0 | 1 | 2 | _+3 => rfl

variable {f : Action} (svc : Service Direct.trial Direct.caller)

theorem splitApply (law : Provides f svc.invoke) (fuel : Nat)
    (s d : View) (k : Nat) (h : Heap) (fit : Fits s d) (ok : k ≤ s.len) :
    Direct.client0.apply svc fuel (args s d k) h =
      let out := walk f s.len s.base d.base h
      some (.done ⟨s.len-out.status,out.heap⟩) := by
  unfold K.Client.apply
  rw [initial _ rfl]
  exact split law fuel s d k h fit ok

-- The public split operation is also callable without the last-word observer.
def count (f : Action) (s d : View) (k : Nat) (h : Heap) : Answer :=
  if d.len < s.len ∨ s.len < k then ⟨0,h⟩
  else
    let r := walk f s.len s.base d.base h
    ⟨s.len-r.status,r.heap⟩

theorem allCuts (law : Provides f svc.invoke) (fuel : Nat)
    (s d : View) (k : Nat) (h : Heap)
    (small : d.len < limit) (src : s.base+s.len < 2^62) (dst : d.base+d.len < 2^62)
    (apart : s.len = 0 ∨ d.len = 0 ∨ s.base+s.len ≤ d.base ∨ d.base+d.len ≤ s.base) :
    Direct.client0.apply svc fuel (args s d k) h = some (.done (count f s d k h)) := by
  by_cases bad : d.len < s.len ∨ s.len < k
  · unfold K.Client.apply
    rw [initial _ rfl]
    change K.seq (Direct.client0Code svc.invoke fuel) (start s d k h) = _
    by_cases short : d.len < s.len
    · simp [count,short,Direct.client0Code,K.seq,K.follow,K.branch,K.lt,K.cmp,K.len,start,K.ret,K.lit]
    · have cut := bad.resolve_left short
      simp [count,short,cut,Direct.client0Code,K.seq,K.follow,K.branch,K.lt,K.cmp,K.len,K.get,start,K.ret,K.lit]
  · have fit : Fits s d := ⟨by omega,small,src,dst,by omega⟩
    rw [count,ite_eq_right bad]
    exact splitApply svc law fuel s d k h fit (by omega)

def observe (f : Action) (s d : View) (k : Nat) (h : Heap) : Answer :=
  if d.len < s.len then ⟨4294967296,h⟩
  else if s.len < k then ⟨4294967297,h⟩
  else if s.len = 0 then ⟨4294967298,h⟩
  else
    let r := walk f s.len s.base d.base h
    let n := s.len-r.status
    ⟨if n = 0 then 4294967299 else (r.heap (d.base+(n-1))).toNat, r.heap⟩

theorem last (law : Provides f svc.invoke) (fuel : Nat)
    (s d : View) (k : Nat) (h : Heap)
    (small : d.len < limit) (src : s.base+s.len < 2^62) (dst : d.base+d.len < 2^62)
    (apart : s.len = 0 ∨ d.len = 0 ∨ s.base+s.len ≤ d.base ∨ d.base+d.len ≤ s.base) :
    Direct.client1.apply svc fuel (args s d k) h =
      some (.done (observe f s d k h)) := by
  unfold K.Client.apply
  rw [initial _ rfl]
  change K.seq (Direct.client1Code svc.invoke fuel) (start s d k h) = _
  by_cases cap : d.len < s.len
  · simp [observe,cap,Direct.client1Code,K.seq,K.follow,K.branch,K.lt,K.cmp,K.len,start,K.ret,K.lit]
  by_cases cut : s.len < k
  · simp [observe,cap,cut,Direct.client1Code,K.seq,K.follow,K.branch,K.lt,K.cmp,K.len,K.get,start,K.ret,K.lit]
  by_cases empty : s.len = 0
  · simp [observe,empty,Direct.client1Code,K.seq,K.follow,K.branch,K.lt,K.eq,K.cmp,K.len,K.get,start,K.ret,K.lit,
      show k = 0 by omega]
  have fit : Fits s d := ⟨by omega,small,src,dst,by omega⟩
  have enter := K.Client.enter_apply Direct.client0 svc fuel 3 [.read 0, .edit 1, .scalar 2]
    (start s d k h) rfl
  change _ = K.resume _ 3 (Direct.client0.apply svc fuel (args s d k) h) at enter
  rw [splitApply svc law fuel s d k h fit (by omega)] at enter
  simp [Direct.client1Code,K.seq,K.follow,K.branch,K.lt,K.eq,K.cmp,K.len,K.get,start,K.lit,cap,cut,empty]
  unfold start at enter
  rw [enter]
  have le := bound f s.len s.base d.base h
  unfold observe
  generalize walk f s.len s.base d.base h = r at *
  simp [cap,cut,empty,K.lit,K.get,K.ret,
    K.resume,K.State.set,K.set,K.read,K.sub,K.binary,show s.len-r.status < limit by omega]
  by_cases un : s.len-r.status = 0
  · simp [un]
  · have lb : 1 ≤ s.len-r.status := by omega
    have fitLast : s.len-r.status-1 < d.len := by omega
    simp [un,lb,fitLast]
end Resume
