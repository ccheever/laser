-- @ref LLP 0049.017.014#chunk-contracts
import AccessAt

namespace Across
open AccessAt Pins LaserP.Settlement IndexRead
set_option maxHeartbeats 1700000

-- Two acquisitions, one swap, retirement of the first acquisition
-- and destruction of the slot. The second read is through its own pin.
def two (h : Owned.Store) (seed i : Nat) := pin (Pins.start h seed i) i
def gone (h : Owned.Store) (seed i : Nat) (v : Snapshot) :=
  close (drop (swap (two h seed i) v) i (seed+1))

theorem schedule {h : Owned.Store} {seed i : Nat} (root : h.root = some i)
    (room : seed+2 < 2^64) (v : Snapshot) :
    let first := Pins.start h seed i
    let both := two h seed i
    let done := gone h seed i v
    Path first [.acquire] both ∧
    Path first [.acquire,.reserve,.publish both.heap.next v,.release i,.close] done ∧
    (seed+2) ∈ both.names i ∧ (seed+2) ∈ done.names i ∧
    (∀ j, (seed+1) ∉ done.names j) ∧ Owners.current done.heap = none := by
  intro first both done
  have ok : Valid first := validStart root (by omega)
  have same : first.heap.root = some i := by
    simp [first,Pins.start,beginAt,pin,Owners.acquire,root]
  have start : Path first [.acquire] both := Path.openPin .nil same room
  have issued := Path.replace start v
  have live : (seed+1) ∈ (swap both v).names i := by
    simp [swap,both,two,pin,Pins.start,beginAt]
  have last : Path (drop (swap both v) i (seed+1)) [.close] done := .shutdown .nil
  refine ⟨start,Path.shutdown (Path.release issued live),?_,?_,
    oldGone (safe issued ok) (unique issued ok uniqueStart) live last,Owners.current_close _⟩
  · simp [both,two,pin,Pins.start,beginAt]
  simp [done,gone,close,drop,swap,two,pin,Pins.start,beginAt]

-- Make the originating snapshot determine the view length. The
-- environment supplies the physical base of each live allocation.
def entry (id : Nat) (loc : Location) (i : Nat) (snap : Snapshot)
    (want : Nat) (index : BitVec 32) (caller : Route.State) : Route.State :=
  {caller with r := fun reg => match reg with
    | 0 => BitVec.ofNat 64 (loc i)
    | 1 => BitVec.ofNat 64 ((Receipt.joined snap.pair).size / 4)
    | 2 => BitVec.ofNat 64 id
    | 3 => BitVec.ofNat 64 want
    | 4 => index.setWidth 64
    | _ => caller.r reg}

def Fits (loc : Location) (i : Nat) (snap : Snapshot) :=
  loc i < 2^64 ∧ (Receipt.joined snap.pair).size % 4 = 0 ∧
    (Receipt.joined snap.pair).size / 4 < 2^32

theorem bound {t : Table} {i id : Nat} {snap loc}
    (owns : t.heap.data i = some snap) (live : id ∈ t.names i) (hi : id < 2^64)
    (fits : Fits loc i snap) (want : Nat) (index : BitVec 32) (reply : Route.State) :
    Bound t i loc (entry id loc i snap want index reply) := by
  obtain ⟨address,aligned,room⟩ := fits
  constructor
  · simpa [entry,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hi] using live
  · simp [entry,Nat.mod_eq_of_lt address]
  intro other same
  have e := Option.some.inj (same.symm.trans owns)
  subst other
  change (Receipt.joined snap.pair).size =
    4 * Staging.count (BitVec.ofNat 64 ((Receipt.joined snap.pair).size / 4))
  rw [Staging.width,BitVec.toNat_ofNat]
  omega

-- Fix the lifetime mapping and *both* uses of the acquisition here.
-- Quantify over separate result cells, offsets and memory at each call.
def Client (a : IndexRead.Code) (t : Table) (loc : Location) (i id : Nat)
    (snap : Snapshot) : Prop :=
  ∀ (pos : BitVec 32) (out : Route.State) (v : Octets.View),
    let s := entry id loc i snap id pos out
    Resident t loc s v → Reads a s v (loc i) (Receipt.joined snap.pair)

variable {a : IndexRead.Code} {keys : Receipt.Tickets} {calls : List Owned.Call}
  {i seed : Nat} {loc : Location}

theorem sameName {t : Table} {id : Nat} {later}
    (law : Implements a) (root : (Owned.execute keys calls).storage.root = some i)
    (room : seed+1 < 2^64)
    (path : Path (Pins.start (Owned.execute keys calls).storage seed i) later t)
    (live : id ∈ t.names i)
    (fits : Fits loc i (Owned.visible (Owned.execute keys calls)).current) :
    Client a t loc i id (Owned.visible (Owned.execute keys calls)).current := by
  have valid := Pins.safe path (validStart root room)
  have positive : 0 < t.heap.held i :=
    Nat.lt_of_lt_of_le (List.length_pos_of_mem live) (valid i).1
  have step : t.heap = Owners.run (Owners.acquire (Owned.execute keys calls).storage) later :=
    Pins.pathHeap path
  rw [step] at positive
  have owns := (Owned.reader keys calls i root later positive).1
  rw [← step] at owns
  have hi : id < 2^64 := by have := (valid i).2 id live; omega
  intro pos out view s mem
  exact project law mem (bound owns live hi fits id pos out) valid owns

-- Transfer a particular acquisition between calls over any legal
-- intervening actions. No second lookup or second membership premise.
theorem continuity {t u : Table} {id : Nat} {prior later}
    (law : Implements a) (root : (Owned.execute keys calls).storage.root = some i)
    (room : seed+1 < 2^64)
    (path : Path (Pins.start (Owned.execute keys calls).storage seed i) prior t)
    (live : id ∈ t.names i) (actions : Path t later u) (kept : id ∉ u.retiredIds)
    (fits : Fits loc i (Owned.visible (Owned.execute keys calls)).current) :
    let snap := (Owned.visible (Owned.execute keys calls)).current
    Client a t loc i id snap ∧ Client a u loc i id snap := by
  exact ⟨sameName law root room path live fits,
    sameName law root room (Pins.join path actions) (remains actions live kept) fits⟩

theorem across (law : Implements a) (root : (Owned.execute keys calls).storage.root = some i)
    (room : seed+2 < 2^64) (v : Snapshot)
    (fits : Fits loc i (Owned.visible (Owned.execute keys calls)).current) :
    let h := (Owned.execute keys calls).storage
    let snap := (Owned.visible (Owned.execute keys calls)).current
    Client a (two h seed i) loc i (seed+2) snap ∧
    Client a (gone h seed i v) loc i (seed+2) snap ∧
    (∀ j, (seed+1) ∉ (gone h seed i v).names j) ∧
    (∀ pos out view,
      let s := entry (seed+2) loc i snap (seed+1) pos out
      Resident (gone h seed i v) loc s view → Saw a s view none missed) := by
  intro h snap
  obtain ⟨before,after,first,last,absent,_⟩ := schedule root room v
  refine ⟨sameName law root (by omega) before first fits,
    sameName law root (by omega) after last fits,absent,?_⟩
  intro pos out view s mem
  have neq : s.r 2 ≠ s.r 3 := by
    change BitVec.ofNat 64 (seed+2) ≠ BitVec.ofNat 64 (seed+1)
    intro eq
    have c := congrArg BitVec.toNat eq
    simp only [BitVec.toNat_ofNat] at c
    omega
  have proof := law s view
  rw [ite_eq_right (fun yes => neq yes.2.1)] at proof
  exact saw proof mem.result.1

end Across
