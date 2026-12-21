-- @ref LLP 0049.017.014#chunk-contracts
import SupplyISA
import OneRow
import Visits

namespace InPlace
open StageISA O2.ISA Arm Arm.Graph Arm.Forward LaserP.Settlement
set_option maxRecDepth 1600
set_option maxHeartbeats 2400000

-- A representation relation, not a second worker run. Same addresses,
-- including when the two output areas are far apart or in reverse order.
structure Region (t : S) (m : Mem) (base n : Nat) : Prop where
  room : base + 32*n < 2^64
  data : ∀ i, i < 32*n → octets m (base+i) = byteOf t base i
  read : ∀ i, i+4 ≤ 32*n → m.canRead (uv (base+i)) 4

def exposed (m : Mem) (x y n : Nat) : Publication.Pair :=
  ⟨Staging.bytes (octets m) (uv x) (32*n),Staging.bytes (octets m) (uv y) (32*n)⟩

variable {t : S} {m : Mem} {x y n : Nat}

theorem observed (a : Region t m x n) (b : Region t m y n) :
    exposed m x y n = arrays t x y n := by
  obtain ⟨hi,ha⟩ := sizes t x y n
  have xp : (uv x).toNat = x := by rw [uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by have := a.room; omega)]
  have yp : (uv y).toNat = y := by rw [uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by have := b.room; omega)]
  have first : (exposed m x y n).incoming = (arrays t x y n).incoming := by
    rw [exposed,← hi]
    apply Staging.recover
    intro i ok
    rw [hi] at ok
    rw [xp,a.data i ok]
    simp only [arrays,Publication.splitPair,ByteArray.getElem_extract]
    simp only [Graph.bytes,ByteArray.getElem_eq_getElem_data,Array.getElem_ofFn,Nat.zero_add]
    rw [ite_eq_left (by omega)]
  have second : (exposed m x y n).across = (arrays t x y n).across := by
    rw [exposed,← ha]
    apply Staging.recover
    intro i ok
    rw [ha] at ok
    rw [yp,b.data i ok]
    simp only [arrays,Publication.splitPair,ByteArray.getElem_extract]
    simp only [Graph.bytes,ByteArray.getElem_eq_getElem_data,Array.getElem_ofFn]
    rw [ite_eq_right (by omega),show 32*n+i-n*32 = i by omega]
  calc
    _ = Publication.Pair.mk (exposed m x y n).incoming (exposed m x y n).across := rfl
    _ = _ := by rw [first,second]

-- A failed completion never submits a partial pair. The caller reports
-- completion. The actual count must still agree with the allocated span.
def deliver (m : Mem) (x y n count : Nat) (done : Bool) : Policy.Supply :=
  fun p => p = if done ∧ count = n then some (exposed m x y n) else none

theorem supplier (a : Region t m x n) (b : Region t m y n) (done : Bool) :
    Policy.Provides (deliver m x y n (t.r 15) done) (done ∧ t.r 15 = n) (arrays t x y n) := by
  refine ⟨⟨_,rfl⟩,?_⟩
  intro p hp
  rw [deliver,observed a b] at hp
  split at hp
  · exact .inl ⟨by assumption,hp⟩
  exact .inr ⟨by assumption,hp⟩

theorem stop {count done} (h : ¬(done = true ∧ count = n)) :
    deliver m x y n count done = fun p => p = none := by
  unfold deliver
  rw [ite_eq_right h]

-- Even completely unmapped memory suffices when completion fails or
-- the worker's count disagrees. No new policy or validation premise.
theorem noAttempt {count done} (h : ¬(done = true ∧ count = n)) (keys : Receipt.Tickets)
    (prev : Delta.Saved) (slot : Slot) (ticket passes : Nat) (candidate : Option ByteArray)
    (exit : Int) (src : Publication.Pair) (p) (sent : deliver m x y n count done p) :
    Policy.Decision keys prev slot ticket passes candidate exit src (done ∧ count = n) p := by
  rw [stop h] at sent
  exact .inl ⟨h,sent,by rw [show p = none from sent]; rfl⟩

#print axioms noAttempt

-- First publication via exactly the same supplier interface as either
-- linked staging loop. Include the native decision, not just its reply.
open Arm.Instance Receipt

def proposal (t : S) (p : Publication.Pair) : Offer :=
  ⟨1,⟨0,t.r 24⟩,some Arm.Instance.answer,p⟩

def vacant : Slot := Owned.visible ReaderISA.Sample.initial

def Published (t : S) (m : Mem) :=
  let src := arrays t 24576 28672 1
  let r := proposal t src
  deliver m 24576 28672 1 (t.r 15) true (some src) ∧
    DeliveryLaw.Accepted OneRow.keys OneRow.prev vacant r src ∧
    OwnerGate.native vacant (reply OneRow.prev OneRow.keys r) = 1


theorem gate {keys : Tickets} {prev : Delta.Saved} {slot : Slot} {r : Offer} {src}
    (result : DeliveryLaw.Result keys prev slot r src) (ok : r.status.exit = 0)
    (check : (Observe.checker.release (keys r.ticket).input r.moduleBytes).isSome)
    (latest : r.ticket = slot.latest) (pending : slot.current.ticket < r.ticket) :
    DeliveryLaw.Accepted keys prev slot r src ∧
    OwnerGate.native slot (reply prev keys r) = 1 := by
  have ack := (OneRow.outcomes result).1 ok check latest pending
  have yes : judge (Receipt.check keys) slot (reply prev keys r) = .commit := by
    have current := ack.1
    unfold release at current
    split at current
    · assumption
    exact False.elim (Nat.ne_of_lt pending (congrArg Snapshot.ticket current))
  refine ⟨ack,?_⟩
  rw [OwnerGate.classify,← Receipt.erase keys slot prev r,yes]
  rfl


theorem readyAt {keys : Tickets} {prev : Delta.Saved} {slot : Slot} {ticket : Nat}
    {passes : Nat} {candidate : Option ByteArray} {src p}
    {ready : Prop} (hp : ready)
    (check : (Observe.checker.release (keys ticket).input candidate).isSome)
    (latest : ticket = slot.latest) (pending : slot.current.ticket < ticket)
    (h : Policy.Decision keys prev slot ticket passes candidate 0 src ready p) :
    p = some src ∧
    DeliveryLaw.Accepted keys prev slot ⟨ticket,⟨0,passes⟩,candidate,src⟩ src ∧
    OwnerGate.native slot (reply prev keys ⟨ticket,⟨0,passes⟩,candidate,src⟩) = 1 := by
  rcases h with bad | ⟨_,eq,_,result⟩
  · exact (bad.1 hp).elim
  exact ⟨eq,gate result rfl check latest pending⟩

theorem publication :
    ∃ t, Reaches Arm.image 0x9d4 s 0xfa0 t ∧ Solved q s 24576 28672 t ∧
      ∀ m, Region t m 24576 1 → Region t m 28672 1 → Published t m := by
  obtain ⟨t,path,solved,use⟩ := Policy.original q s 24576 28672 valid wf (by decide)
    Arm.Instance.start outputs
  refine ⟨t,path,solved,?_⟩
  intro m a b
  have ready : true = true ∧ t.r 15 = 1 := ⟨rfl,solved.count⟩
  obtain ⟨⟨p,h⟩,law⟩ := use OneRow.keys OneRow.prev vacant 1 [q.p] [] (some Arm.Instance.answer)
    0 OneRow.decoded rfl rfl _ _ (supplier a b true)
  have z := readyAt (keys:=OneRow.keys) (slot:=vacant) (ticket:=1)
    (candidate:=some Arm.Instance.answer) ready OneRow.shown rfl (show (0:Nat) < 1 by decide) (law p h)
  exact ⟨z.1.symm.trans h,z.2⟩

#print axioms publication
#print axioms supplier
#print axioms stop
end InPlace
