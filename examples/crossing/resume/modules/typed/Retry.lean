-- @ref LLP 0049.017.010.001#revision-for-storage-identity
import Observe
open Laser.Edit Laser.Edit.K.Product Quoted
namespace PCs
set_option maxRecDepth 8192
set_option maxHeartbeats 1200000

-- Unlike Scan, an arbitrary provider can fail with nonzero count.
def report (r : Row) (count : Nat) : Output :=
  ⟨[r.pc,count,r.written,r.status,r.wire],r.heap,r.events⟩

def answer (d : View) (x y z : Row) (count : Nat) : Output :=
  if x.status ≠ 0 then ⟨[4294967297],x.heap,[.returned 0]⟩
  else if y.status ≠ 0 then ⟨[4294967298],y.heap,[.returned 1,.returned 0]⟩
  else if count = 0 then ⟨[4294967299],y.heap,[.returned 1,.returned 0]⟩
  else ⟨[if z.status ≠ 0 then last d count y.heap else 4294967300],z.heap,
    [.returned 2,.read (d.base+(count-1)),.returned 1,.returned 0]⟩

-- Later services owe answers only if control reaches their sites.
theorem retry {b : Bytes} {v : Views} {h : Heap} {x y z : Row} {f g k : Service}
    {aCount count cCount : Nat}
    (a : f b (args v 0 3) h = some (report x aCount))
    (mid : x.status = 0 → g b (args v 1 3) x.heap = some (report y count))
    (c : x.status = 0 → y.status = 0 → count ≠ 0 → k b (args v 2 3) y.heap = some (report z cCount))
    (cap : x.status = 0 → y.status = 0 → count ≤ (v 3).len) :
    open3 f g k b v h = some (answer (v 3) x y z count) := by
  unfold args inputs K.actual K.start report at a mid c
  by_cases first : x.status = 0
  · by_cases second : y.status = 0
    · by_cases empty : count = 0
      · simp [answer, a, mid first, first, second, empty, open3, site3_0, site3_1,
          inputs, K.actual, K.Product.run, K.Product.seq, K.start, invoke, follow,
          assign, put, field, values, K.get, K.lit, K.ne, K.eq, K.cmp, branch,
          finish, K.State.set, wordOp, K.set]
      · have enough : 1 ≤ count := by omega
        have room := cap first second
        have index : count-1 < (v 3).len := by omega
        by_cases third : z.status = 0 <;>
          simp [answer, a, mid first, c first second empty, first, second, third, empty, enough, index,
            last, open3, site3_0, site3_1, site3_2, inputs, K.actual,
            K.Product.run, K.Product.seq, K.start, invoke, follow, assign, put, field,
            values, K.get, K.lit, K.ne, K.eq, K.cmp, branch, K.sub, K.binary, load,
            access, K.read, finish, K.State.set, wordOp, K.set]
    · simp [answer, a, mid first, first, second, open3, site3_0, site3_1,
        inputs, K.actual, K.Product.run, K.Product.seq, K.start, invoke, follow,
        assign, put, field, values, K.get, K.lit, K.ne, K.cmp, branch, finish,
        K.State.set]
  · simp [answer, a, first, open3, site3_0, inputs, K.actual, K.Product.run,
      K.Product.seq, K.start, invoke, follow, assign, put, field, values, K.get,
      K.lit, K.ne, K.cmp, branch, finish, K.State.set]

theorem repeated (b : Bytes) (v : Views) (h : Heap) (a : legal (v 0) (v 3))
    (m : legal (v 1) (v 3)) (c : legal (v 2) (v 3)) :
    ∃ x y z, Scan b (v 0) (v 3) 0 0 h [] x ∧
      Scan b (v 1) (v 3) 0 0 x.heap [] y ∧
      Scan b (v 2) (v 3) 0 0 y.heap [] z ∧
      closed3 b v h = some (answer (v 3) x y z y.count) := by
  obtain ⟨x,px⟩ := total b (v 0) (v 3) 0 0 h [] (Nat.zero_le _) (Nat.zero_le _)
  obtain ⟨y,py⟩ := total b (v 1) (v 3) 0 0 x.heap [] (Nat.zero_le _) (Nat.zero_le _)
  obtain ⟨z,pz⟩ := total b (v 2) (v 3) 0 0 y.heap [] (Nat.zero_le _) (Nat.zero_le _)
  refine ⟨x,y,z,px,py,pz,retry (v := v) (x := x) (y := y) (z := z)
    (aCount := x.count) (cCount := z.count) (provider b (args v 0 3) h x a px)
    (fun _ => provider b (args v 1 3) x.heap y m py) (fun _ _ _ => provider b (args v 2 3) y.heap z c pz) ?_⟩
  intro _ ok
  simpa only [Row.count, ok, ite_true] using (frame py (Nat.zero_le _)).2.1

#print axioms repeated
end PCs
