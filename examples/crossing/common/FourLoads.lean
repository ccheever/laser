-- @ref LLP 0049.017.014#chunk-contracts
import FoldMask

namespace FourLoads
open Route Wide ByteLeaf Masks Sweep Stream Locate ScanLaw

def read4 (j : Job) (i : Nat) (b : Bank) :=
  let t := fetchQ j.m b 0 (j.data.atByte i)
  let u := fetchQ j.m t 1 (j.data.atByte (i+16))
  let v := fetchQ j.m u 2 (j.data.atByte (i+32))
  fetchQ j.m v 3 (j.data.atByte (i+48))

theorem pair {j : Job} {i} (space : i+32 ≤ j.data.count) (s : State) {b : Bank}
    (granted : b.permits = within j.data.a j.data.count) (x y : Nat) :
    Reach.twice j.m s b x y (j.data.atByte i) = some (s,
      fetchQ j.m (fetchQ j.m b x (j.data.atByte i)) y (j.data.atByte (i+16))) := by
  unfold Reach.twice
  rw [show j.data.atByte i + 16 = j.data.atByte (i+16) from j.offset i 16,
    granted,j.grant (by omega),j.grant (by omega)];rfl

theorem gather {p} (graph : Quad.Linked p) {j : Job} {i s b} (h : j.Live i s b)
    (space : i+64 ≤ j.data.count) (n : Nat) :
    Reach.run p j.m 28 (n+2) s b =
      Reach.run p j.m 30 n s (read4 j i b) := by
  let t := fetchQ j.m (fetchQ j.m b 0 (j.data.atByte i)) 1 (j.data.atByte (i+16))
  have a (k : Nat) : Quad.run p j.m 28 (k+1) s b = Quad.run p j.m 29 k s t := by
    rw [graph.a,h.ptr,show j.data.atByte i + 0 = j.data.atByte i from BitVec.add_zero _,
      pair (by omega) _ h.permit];rfl
  have b' : Quad.run p j.m 29 (n+1) s t = Quad.run p j.m 30 n s (read4 j i b) := by
    rw [graph.b,h.ptr,show j.data.atByte i + 32 = j.data.atByte (i+32) from j.offset i 32,
      pair (j:=j) (by omega) s (b:=t) h.permit];rfl
  exact (a (n+1)).trans b'

theorem reads {j : Job} {i} (space : i+64 ≤ j.data.count) (b : Bank) :
    (read4 j i b).log = j.data.emit i 64 b.log := by
  unfold read4
  rw [j.read (by omega),j.read (by omega),j.read (by omega),j.read (by omega)]
  rw [Input.join (x:=48) (y:=16) space,Input.join (x:=32) (y:=16) (by omega),
      Input.join (x:=16) (y:=16) (by omega)]

structure Painted (j : Job) (i : Nat) (t : Bank) : Prop where
  zero : t.q 0 = colors .delegate (j.vec i)
  one : t.q 1 = colors .delegate (j.vec (i+16))
  two : t.q 2 = colors .delegate (j.vec (i+32))
  three : t.q 3 = colors .delegate (j.vec (i+48))

theorem paint {j : Job} {i s b} (h : j.Live i s b) :
    Painted j i (Quad.compare4 (read4 j i b)) := by
  have eq (v : Q) : Masks.paint .delegate (b.q 16) (b.q 17) (b.q 18) v =
      colors .delegate v := by rw [h.constants.1,h.constants.2.1,h.constants.2.2];rfl
  exact ⟨eq _,eq _,eq _,eq _⟩

theorem clear {j : Job} {i t} (h : Painted j i t)
    (space : i+64 ≤ j.data.count) (ok : i ≤ j.data.first) :
    moveD ((Quad.reduce t).q 7) = 0 ↔ i+64 ≤ j.data.first := by
  have eq := FoldMask.four t (by rw [h.zero];apply FoldMask.binary)
    (by rw [h.one];apply FoldMask.binary) (by rw [h.two];apply FoldMask.binary)
    (by rw [h.three];apply FoldMask.binary)
  rw [eq,h.zero,h.one,h.two,h.three]
  change (code (j.vec i) = 0 ∧ code (j.vec (i+16)) = 0 ∧ code (j.vec (i+32)) = 0 ∧
    code (j.vec (i+48)) = 0) ↔ _
  constructor
  · rintro ⟨a,b,c,d⟩
    have x := (j.mask (by omega) ok).mp a
    have y := (j.mask (by omega) x).mp b
    have z := (j.mask (by omega) y).mp c
    exact (j.mask space z).mp d
  · intro endOf
    exact ⟨(j.mask (by omega) ok).mpr (by omega),
      (j.mask (by omega) (by omega)).mpr (by omega),
      (j.mask (by omega) (by omega)).mpr (by omega),
      (j.mask (by omega) (by omega)).mpr (by omega)⟩

end FourLoads
