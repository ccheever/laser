-- @ref LLP 0049.017.014#chunk-contracts
import IndexRead
import Pins

namespace AccessAt
open Route Octets IndexRead LaserP.Settlement
set_option maxHeartbeats 2200000

abbrev Location := Nat → Nat

-- These are obligations of the host. The location is fixed per
-- allocation lifetime, independent of slot changes and reader numbers.
-- The current root does not choose the caller's address.
structure Resident (t : Pins.Table) (loc : Location) (s : State) (v : View) : Prop where
  result : (s.r 5).toNat + 8 < 2^64 ∧ (s.r 5).toNat % 8 = 0
  separated : ∀ j k x y, j ≠ k → t.heap.data j = some x → t.heap.data k = some y →
    Apart (loc j) (Receipt.joined x.pair).size (loc k) (Receipt.joined y.pair).size
  image : ∀ j snap, t.heap.data j = some snap →
    let bytes := Receipt.joined snap.pair
    loc j % 4 = 0 ∧ loc j + bytes.size < 2^64 ∧
    Apart (loc j) bytes.size (s.r 5).toNat 8 ∧
    ∀ k (ok : k < bytes.size), v.mem (loc j + k) = bytes[k]

structure Bound (t : Pins.Table) (i : Nat) (loc : Location) (s : State) : Prop where
  live : (s.r 2).toNat ∈ t.names i
  base : (s.r 0).toNat = loc i
  length : ∀ snap, t.heap.data i = some snap →
    (Receipt.joined snap.pair).size = 4 * Staging.count (s.r 1)

def offset (s : State) := 4 * Staging.count (s.r 4)
def payload (bytes : ByteArray) (j : Nat) : Word :=
  readAt (fun k => bytes[k]?.getD 0) j

-- Expose the actual return, including the result stored by STR X8.
-- Nothing outside that result can change, even on rejection.
def Saw (a : IndexRead.Code) (s : State) (v : View) (atByte : Option Nat) (value : Word) :=
  let w := write (s.r 5) value (before v atByte)
  Returned a s v atByte value ∧ get8 w.mem (s.r 5) = value ∧
    ∀ j, j < (s.r 5).toNat ∨ (s.r 5).toNat+8 ≤ j → w.mem j = v.mem j

variable {a : IndexRead.Code} {s : State} {v : View} {i : Nat} {t : Pins.Table}
  {loc : Location}

theorem saw {p x} (out : Returned a s v p x) (space : (s.r 5).toNat+8 < 2^64) :
    Saw a s v p x := by
  have readback (w : View) : get8 (write (s.r 5) x w).mem (s.r 5) = x :=
    Staging.answer (s := s.set 4 (s.r 5)) w x space
  refine ⟨out,readback _,?_⟩
  intro j away
  cases p <;> exact Octets.left _ _ _ (Nat.le_of_lt space) away

def Reads (a : IndexRead.Code) (s : State) (v : View) (base : Nat) (bytes : ByteArray) :=
  if s.r 2 = s.r 3 ∧ offset s + 4 ≤ bytes.size then
    (base+offset s) % 4 = 0 ∧ base+offset s+4 ≤ base+bytes.size ∧
    Saw a s v (some (base+offset s)) (payload bytes (offset s))
  else Saw a s v none missed

theorem value {p j : Nat} {m : Mem} {b : ByteArray}
    (image : ∀ k (h : k < b.size), m (p+k) = b[k]) (ok : j+4 ≤ b.size) :
    readAt m (p+j) = payload b j := by
  have eq (n) (h : n < 4) : m (p+j+n) = b[j+n]?.getD 0 := by
    rw [Nat.add_assoc,image _ (by omega),getElem?_pos b (j+n) (by omega)]
    rfl
  unfold readAt payload readAt get4
  rw [eq 3 (by decide),eq 2 (by decide),eq 1 (by decide)]
  have z := eq 0 (by decide)
  simp only [Nat.add_zero] at z
  rw [z]

theorem project (law : Implements a) (mem : Resident t loc s v) (link : Bound t i loc s)
    (valid : Pins.Valid t) {snap} (owns : t.heap.data i = some snap) :
    Reads a s v (loc i) (Receipt.joined snap.pair) := by
  have active := (valid i).2 _ link.live
  have nz : s.r 2 ≠ 0 := by intro eq; rw [eq] at active; exact Nat.lt_irrefl 0 active.1
  obtain ⟨aligned,space,_,image⟩ := mem.image i _ owns
  have len := link.length _ owns
  have ptr := link.base
  have proof := law s v
  unfold hit at proof
  unfold Reads offset
  split
  · rename_i ok
    rw [ite_eq_left ⟨nz,ok.1,by omega⟩] at proof
    have adr : (address s).toNat = loc i + 4*Staging.count (s.r 4) := by
      unfold address Staging.count
      rw [BitVec.toNat_add,BitVec.toNat_mul,ptr]
      change (loc i + ((low (s.r 4)).toNat * 4) % 2^64) % 2^64 = _
      unfold Staging.count at *
      omega
    rw [adr,value image (by omega)] at proof
    exact ⟨by omega,by omega,saw proof mem.result.1⟩
  next bad =>
    split at proof
    · rename_i ok
      exact (bad ⟨ok.2.1,by omega⟩).elim
    exact saw proof mem.result.1

-- A per-reader fact supplies the positive reference count required by
-- the actual Ultra/P proof. Both halves come from the same snapshot.
def Through (a : IndexRead.Code) :=
  ∀ (keys : Receipt.Tickets) (calls : List Owned.Call) (i seed : Nat)
    (_ : (Owned.execute keys calls).storage.root = some i)
    (_ : seed+1 < 2^64)
    (later : List (Owners.Action Snapshot)) (t : Pins.Table)
    (_ : Pins.Path (Pins.start (Owned.execute keys calls).storage seed i) later t)
    (loc : Location) (s : State) (v : View)
    (_ : Resident t loc s v) (_ : Bound t i loc s),
    let held := (Owned.visible (Owned.execute keys calls)).current
    t.heap.data i = some held ∧ t.heap.freed i = 0 ∧
    0 < held.passes ∧ held.passes ≤ (keys held.ticket).budget ∧
    held.pair.1.length = held.pair.2.length ∧
    (∃ p, Receipt.frame (keys held.ticket) = some p ∧ Observe.valid (Receipt.joined held.pair) [p] 0) ∧
    Reads a s v (loc i) (Receipt.joined held.pair)

theorem through (law : Implements a) : Through a := by
  intro keys calls i seed root room later t p loc s v mem link
  have valid := Pins.safe p (Pins.validStart root room)
  have positive : 0 < t.heap.held i :=
    Nat.lt_of_lt_of_le (List.length_pos_of_mem link.live) (valid i).1
  have step : t.heap = Owners.run (Owners.acquire (Owned.execute keys calls).storage) later :=
    Pins.pathHeap p
  rw [step] at positive
  have ret := Owned.reader keys calls i root later positive
  dsimp only at ret
  rw [← step] at ret
  obtain ⟨owns,live,pos,bound,balanced,validFrame⟩ := ret
  exact ⟨owns,live,pos,bound,balanced,validFrame,project law mem link valid owns⟩

-- A released number fails with NO read even if a second acquisition
-- still has a right to the very same bytes, or a new owner reused space.
theorem stale {a₀ : Pins.Table} {j : Nat} {xs}
    (law : Implements a) (valid : Pins.Valid a₀) (unique : Pins.Unique a₀)
    (released : (s.r 3).toNat ∈ a₀.names j)
    (path : Pins.Path (Pins.drop a₀ j (s.r 3).toNat) xs t)
    (mem : Resident t loc s v) (pin : Bound t i loc s) : Saw a s v none missed := by
  have neq : s.r 2 ≠ s.r 3 := by
    intro h
    have live := pin.live
    rw [h] at live
    exact Pins.oldGone valid unique released path i live
  have proof := law s v
  rw [ite_eq_right (fun yes => neq yes.2.1)] at proof
  exact saw proof mem.result.1

end AccessAt
