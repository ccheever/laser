-- @ref LLP 0049.017.010.001#revision-for-storage-identity
import Contract
open Laser.Edit Laser.Edit.K.Product Quoted
namespace PCs
set_option maxRecDepth 8192
set_option maxHeartbeats 1200000


-- Give every view one little-endian backing heap. Reads use the pre-call
-- projection. Separation justifies recomputing it between calls.
def projected (h : Heap) : Bytes := fun i =>
  ⟨((h (i/4)).toNat >>> (8 * (i%4))) % 256, Nat.mod_lt _ (by decide)⟩

theorem rebase {b b' : Bytes} {c d : View} {p n : Nat} {h : Heap}
    {es : List Event} {r : Row} (path : Scan b c d p n h es r)
    (same : ∀ i, i < c.len → b' (c.base+i) = b (c.base+i)) :
    Scan b' c d p n h es r := by
  induction path with
  | done => exact .done
  | @failed p _ _ _ _ _ live atPC why bad =>
    exact .failed live ((same p live).trans atPC) why bad
  | @emit p _ _ _ _ _ live atPC good _ tail =>
    exact .emit live ((same p live).trans atPC) good tail

theorem immutable {b : Bytes} {c d a : View} {h : Heap} {r : Row}
    (path : Scan b c d 0 0 h [] r) (apart : separate a d)
    (i : Nat) (inside : i < a.len) :
    projected r.heap (a.base+i) = projected h (a.base+i) := by
  apply Fin.ext
  simp only [projected, preserve path apart i inside]

-- Later standalone decodes here use the actual updated word heap to
-- obtain both their code and their scratch, even for overlapping inputs.
-- As in repeated, their results matter only on the corresponding branch.
theorem memoryRetry (v : Views) (h : Heap) (a : legal (v 0) (v 3))
    (m : legal (v 1) (v 3)) (c : legal (v 2) (v 3)) :
    ∃ x y z, closed0 (projected h) (args v 0 3) h = some x.out ∧
      closed0 (projected x.heap) (args v 1 3) x.heap = some y.out ∧
      closed0 (projected y.heap) (args v 2 3) y.heap = some z.out ∧
      closed3 (projected h) v h = some (answer (v 3) x y z y.count) := by
  obtain ⟨x,y,z,px,py,pz,endResult⟩ := repeated (projected h) v h a m c
  have my := rebase py (immutable px m.2.2.2.2)
  have mz := rebase (b' := projected y.heap) pz (fun i hi =>
    (immutable py c.2.2.2.2 i hi).trans (immutable px c.2.2.2.2 i hi))
  exact ⟨x,y,z,provider _ _ _ x a px,provider _ _ _ y m my,provider _ _ _ z c mz,endResult⟩

#print axioms memoryRetry
end PCs
