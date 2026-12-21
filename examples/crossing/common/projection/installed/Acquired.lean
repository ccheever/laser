-- @ref LLP 0049.017.014#chunk-contracts
import ResidentISA

namespace ReaderISA
open O2.ISA LaserP.Settlement
set_option maxHeartbeats 2000000

-- One host, including the same address map, supplies the registers
-- and their permissions. The client chooses the requested name and
-- index. Derive membership and lifetime from the history.
def Client (a : IndexRead.Code) (t : Pins.Table) (whereAt : AccessAt.Location)
    (i id : Nat) (snap : Snapshot) :=
  ∀ (s : K), (s.x 2).toNat = id → (s.x 0).toNat = whereAt i →
    (Receipt.joined snap.pair).size = 4 * (s.w 1).toNat →
    AccessAt.Resident t whereAt (regs s) (view s) →
    Grant s (whereAt i) (Receipt.joined snap.pair) →
    Joint a s (whereAt i) (Receipt.joined snap.pair) ∧
      SafeReturn a s (expected s (Receipt.joined snap.pair)) t whereAt

variable {a : IndexRead.Code} {t u : Pins.Table} {i id seed : Nat}
  {keys : Receipt.Tickets} {calls : List Owned.Call}
  {prior later : List (Owners.Action Snapshot)}

def Accepted (keys : Receipt.Tickets) (snap : Snapshot) :=
  0 < snap.passes ∧ snap.passes ≤ (keys snap.ticket).budget ∧
  snap.pair.1.length = snap.pair.2.length ∧
  ∃ p, Receipt.frame (keys snap.ticket) = some p ∧ Observe.valid (Receipt.joined snap.pair) [p] 0

theorem acquire (proof : Checked a) (root : (Owned.execute keys calls).storage.root = some i)
    (room : seed+1 < 2^64)
    (path : Pins.Path (Pins.start (Owned.execute keys calls).storage seed i) prior t)
    (live : id ∈ t.names i) (whereAt : AccessAt.Location) :
    let snap := (Owned.visible (Owned.execute keys calls)).current
    Accepted keys snap ∧ t.heap.data i = some snap ∧ t.heap.freed i = 0 ∧
      Client a t whereAt i id snap := by
  have valid := Pins.safe path (Pins.validStart root room)
  have positive : 0 < t.heap.held i :=
    Nat.lt_of_lt_of_le (List.length_pos_of_mem live) (valid i).1
  have step : t.heap = Owners.run (Owners.acquire (Owned.execute keys calls).storage) prior :=
    Pins.pathHeap path
  rw [step] at positive
  have h := Owned.reader keys calls i root prior positive
  dsimp only at h
  rw [← step] at h
  obtain ⟨owns,alive,ok⟩ := h
  refine ⟨ok,owns,alive,?_⟩
  intro s number base size resident rights
  suffices link : AccessAt.Bound t i whereAt (regs s) by
    have call := joint proof resident link owns valid rights
    exact ⟨call,safe call.2 resident rights.reply⟩
  refine ⟨?_,base,?_⟩
  · change (s.x 2).toNat ∈ t.names i
    rw [number]
    exact live
  intro other same
  have eq := Option.some.inj (same.symm.trans owns)
  subst other
  rw [width] at size
  exact size

-- Two calls can use different schedules. Neither may choose a new
-- generation during the intervening publication or reader activity.
theorem retain {other : IndexRead.Code} (first : Checked a) (second : Checked other)
    (root : (Owned.execute keys calls).storage.root = some i)
    (room : seed+1 < 2^64)
    (path : Pins.Path (Pins.start (Owned.execute keys calls).storage seed i) prior t)
    (live : id ∈ t.names i) (actions : Pins.Path t later u) (kept : id ∉ u.retiredIds)
    (whereAt : AccessAt.Location) :
    let snap := (Owned.visible (Owned.execute keys calls)).current
    Accepted keys snap ∧ Client a t whereAt i id snap ∧ Client other u whereAt i id snap := by
  have beginRead := acquire first root room path live whereAt
  have endRead := acquire second root room (Pins.join path actions)
    (Pins.remains actions live kept) whereAt
  exact ⟨beginRead.1,beginRead.2.2.2,endRead.2.2.2⟩

-- After a release we need only a writable reply. No payload or previous
-- physical address is required to obtain the architectural refusal.
theorem refused {before : Pins.Table} {j : Nat} {s : K} (proof : Checked a)
    (valid : Pins.Valid before) (unique : Pins.Unique before)
    (released : (s.x 3).toNat ∈ before.names j)
    (path : Pins.Path (Pins.drop before j (s.x 3).toNat) later t)
    (live : (s.x 2).toNat ∈ t.names i)
    (wr : s.mem.canWrite (s.x 5) 8) : Installed a s miss := by
  have no : ¬pass s := by
    intro yes
    rw [yes.2.1] at live
    exact Pins.oldGone valid unique released path i live
  have run := installed (a := a) proof.arm (s := s) ⟨wr,fun h => (no h).elim⟩
  rwa [value,ite_eq_right no] at run

theorem refusedSafe {before : Pins.Table} {j : Nat} {s : K} (proof : Checked a)
    (valid : Pins.Valid before) (unique : Pins.Unique before)
    (released : (s.x 3).toNat ∈ before.names j)
    (path : Pins.Path (Pins.drop before j (s.x 3).toNat) later t)
    (live : (s.x 2).toNat ∈ t.names i) {whereAt : AccessAt.Location}
    (resident : AccessAt.Resident t whereAt (regs s) (view s))
    (rd : s.mem.canRead (s.x 5) 8) (wr : s.mem.canWrite (s.x 5) 8) :
    SafeReturn a s miss t whereAt :=
  safe (refused proof valid unique released path live wr) resident rd

end ReaderISA
