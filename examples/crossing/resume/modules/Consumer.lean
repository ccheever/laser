-- @ref LLP 0049.017.009.000#revised-experiment
import Prefix
import Quoted
open Laser.Edit Laser.Edit.Prefix
namespace ImportLaw

-- Consumer dependencies end at the K interpreter and the shared law.
-- No Problem, Service, worker, register assignment or provider here.
abbrev Operation := Nat → List K.Arg → Heap → Option K.Result

def actual (s d : View) (k : Nat) : List K.Arg := [.read s,.edit d,.scalar k]

def start (s d : View) (k : Nat) (h : Heap) : K.State :=
  ⟨fun i => match i with | 0 => s | 1 => d | _ => ⟨0,0⟩,
    h, fun i => if i = 2 then k else 0⟩

structure Domain (s d : View) (k : Nat) : Prop where
  read : s.len < limit
  edit : d.len < limit
  cut : k < limit
  source : s.base+s.len < 2^62
  dest : d.base+d.len < 2^62
  apart : s.len = 0 ∨ d.len = 0 ∨ s.base+s.len ≤ d.base ∨ d.base+d.len ≤ s.base

def count (f : Action) (s d : View) (k : Nat) (h : Heap) : Answer :=
  if d.len < s.len ∨ s.len < k then ⟨0,h⟩
  else
    let r := walk f s.len s.base d.base h
    ⟨s.len-r.status,r.heap⟩

def supplies (f : Action) (op : Operation) :=
  ∀ fuel s d k h, Domain s d k →
    op fuel (actual s d k) h = some (.done (count f s d k h))

def observe (f : Action) (s d : View) (k : Nat) (h : Heap) : Answer :=
  if d.len < s.len then ⟨4294967296,h⟩
  else if s.len < k then ⟨4294967297,h⟩
  else if s.len = 0 then ⟨4294967298,h⟩
  else
    let r := walk f s.len s.base d.base h
    let n := s.len-r.status
    ⟨if n = 0 then 4294967299 else (r.heap (d.base+(n-1))).toNat, r.heap⟩

-- @ref LLP 0049.017.010.000#use-the-existing-open-program
-- Bind checks equality for arbitrary hooks and import choices.
def caller (op : Operation) (fuel : Nat) :=
  Quoted.open1 (fun _ _ => none) (fun _ => op) fuel

theorem consumer {f op} (law : supplies f op) (fuel : Nat)
    (s d : View) (k : Nat) (h : Heap) (dom : Domain s d k) :
    K.seq (caller op fuel) (start s d k h) = some (.done (observe f s d k h)) := by
  by_cases cap : d.len < s.len
  · simp [observe,cap,caller,Quoted.open1,K.seq,K.follow,K.branch,K.lt,K.cmp,K.len,start,K.ret,K.lit]
  by_cases cut : s.len < k
  · simp [observe,cap,cut,caller,Quoted.open1,K.seq,K.follow,K.branch,K.lt,K.cmp,K.len,K.get,start,K.ret,K.lit]
  by_cases empty : s.len = 0
  · simp [observe,empty,caller,Quoted.open1,K.seq,K.follow,K.branch,K.lt,K.eq,K.cmp,K.len,K.get,start,K.ret,K.lit,
      show k = 0 by omega]
  have use : Quoted.openCall op fuel 3 [.read 0,.edit 1,.scalar 2] (start s d k h) =
      K.resume (start s d k h) 3 (some (.done (count f s d k h))) :=
    congrArg (K.resume (start s d k h) 3) (law fuel s d k h dom)
  simp [caller,Quoted.open1,K.seq,K.follow,K.branch,K.lt,K.eq,K.cmp,K.len,K.get,start,K.lit,cap,cut,empty]
  unfold start at use
  rw [use]
  have le := bound f s.len s.base d.base h
  have small := dom.read
  unfold observe count
  generalize walk f s.len s.base d.base h = r at *
  simp [cap,cut,empty,K.lit,K.get,K.ret,K.resume,K.State.set,K.set,K.read,
    K.sub,K.binary,show s.len-r.status < limit by omega]
  by_cases un : s.len-r.status = 0
  · simp [un]
  · have lb : 1 ≤ s.len-r.status := by omega
    have fitLast : s.len-r.status-1 < d.len := by omega
    simp [un,lb,fitLast]

#print axioms consumer
end ImportLaw
