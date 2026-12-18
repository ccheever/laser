-- @ref LLP 0049.017.010.001#revision-for-storage-identity
import Fused
open Laser.Edit Laser.Edit.K.Product Quoted
namespace PCs
set_option maxRecDepth 8192
set_option maxHeartbeats 1200000

variable {b : Bytes} {c d : View} {v : Views} {h : Heap} {es : List Event}
  {r : Row} {p n : Nat} {w : Fin 256} {l : Nat → Nat}

def args (v : Views) (i j : Nat) : Views :=
  inputs (K.start ⟨v,fun _ => word 0⟩) [i,j]

def watch (d : View) (n : Nat) (state : Heap) : Output :=
  ⟨[last d n state],state,
    if n = 0 then [.returned 0] else [.read (d.base+(n-1)),.returned 0]⟩

-- A provider may publish fewer words than it writes and may return
-- a nonzero count on failure. Only the guarded count needs a bound.
theorem observer {f : Service} {state : Heap} {k z t : Nat}
    (call : f b (args v 0 1) h = some ⟨[p,n,k,z,t],state,es⟩)
    (cap : z = 0 → n ≤ (v 1).len) :
    open1 f b v h = some (watch (v 1) (if z = 0 then n else 0) state) := by
  unfold args inputs K.actual K.start at call
  have ok : z = 0 → n ≠ 0 → n-1 < (v 1).len := by
    intro good pos
    have := cap good
    omega
  by_cases good : z = 0
  · by_cases empty : n = 0
    · simp [open1, site1_0, inputs, K.actual, call, good, empty, watch, last, limit,
        K.Product.run, K.Product.seq, K.start, invoke, follow, assign, put,
        field, values, K.get, K.lit, K.conj, K.eq, K.lt, K.cmp, branch, finish, K.State.set]
    · simp [open1, site1_0, inputs, K.actual, call, good, empty, Nat.pos_of_ne_zero empty,
        show 1 ≤ n by omega, ok good empty, watch, last, K.Product.run, K.Product.seq,
        K.start, invoke, follow, assign, put,
        field, values, K.get, K.lit, K.conj, K.eq, K.lt, K.cmp, branch, K.sub, K.binary,
        load, access, K.read, finish, K.State.set]
  · simp [open1, site1_0, inputs, K.actual, call, good, watch, last, limit,
      K.Product.run, K.Product.seq, K.start, invoke, follow, assign, put,
      field, values, K.get, K.lit, K.conj, K.eq, K.cmp, branch, finish, K.State.set]

theorem observe (safe : legal (v 0) (v 1)) (path : Scan b (v 0) (v 1) 0 0 h [] r) :
    closed1 b v h = some (watch (v 1) r.count r.heap) := by
  have done := provider b (args v 0 1) h r safe path
  unfold Row.out at done
  have bounded : r.count ≤ (v 1).len := by
    unfold Row.count
    split
    · exact (frame path (Nat.zero_le _)).2.1
    · exact Nat.zero_le _
  have eq : (if r.status = 0 then r.count else 0) = r.count := by
    unfold Row.count
    split <;> rfl
  simpa only [eq, closed1] using observer (v := v) done (fun _ => bounded)

theorem agreement (b : Bytes) (v : Views) (h : Heap) (safe : legal (v 0) (v 1)) :
    ∃ a t, closed1 b v h = some a ∧ closed2 b v h = some t ∧
      a.values = t.values ∧ a.heap = t.heap ∧
      ∃ r, Scan b (v 0) (v 1) 0 0 h [] r ∧ closed0 b v h = some r.out ∧
        t.events = r.events := by
  obtain ⟨r,path⟩ := total b (v 0) (v 1) 0 0 h [] (Nat.zero_le _) (Nat.zero_le _)
  exact ⟨_,_,observe safe path, fused safe path, rfl,rfl,r,path,provider b v h r safe path,rfl⟩

#print axioms observer
#print axioms agreement
end PCs
