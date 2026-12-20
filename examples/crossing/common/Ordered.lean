-- @ref LLP 0049.017.014#chunk-contracts
import FourLoads

namespace Ordered
open Route Wide ByteLeaf Sweep Stream Locate ScanLaw

theorem selected {p j i s b} (law : Segments.Found p) (h : Job.Base j i s b)
    {w : Nat} (space : i+w+16 ≤ j.data.count) (ok : i+w ≤ j.data.first)
    {r : Nat} (reg : s.r r = code (j.vec (i+w))) (nz : s.r r ≠ 0)
    {n} {post : Log → Prop} (time : 5 ≤ n) (out : post b.log) :
    j.Returns post (Reach.run p j.m 74 n (Quad.copy s r (idx w)) b) := by
  have moved : j.Base (i+w) (Quad.copy s r (idx w)) b := by
    refine ⟨h.regs,h.link,h.original,?_⟩
    change s.r 1 - idx w = _
    rw [h.remaining,minus (by omega),Nat.sub_sub]
  apply Narrow.found law moved (by omega) _ time out
  change i+w + ((s.r r).reverse.clz >>> 2).toNat = _
  rw [reg] at nz ⊢
  exact j.taken space ok nz

theorem choose {p} (law : Segments.Found p) (g : Quad.Linked p)
    {j i s b} (h : Job.Base j i s b)
    (a : s.r 3 = code (j.vec i)) (b1 : s.r 4 = code (j.vec (i+16)))
    (b2 : s.r 5 = code (j.vec (i+32))) (b3 : s.r 6 = code (j.vec (i+48)))
    (space : i+64 ≤ j.data.count) (ok : i ≤ j.data.first) (hit : j.data.first < i+64)
    (n : Nat) {post : Log → Prop} (out : post b.log) :
    j.Returns post (Quad.run p j.m 113 (n+8+4) s b) := by
  rw [g.choose]
  by_cases z : s.r 3 = 0
  · rw [ite_eq_right (by simp [z])]
    have x := (j.mask (by omega) ok).mp (a.symm.trans z)
    by_cases y : s.r 4 = 0
    · rw [ite_eq_right (by simp [y])]
      have y' := (j.mask (by omega) x).mp (b1.symm.trans y)
      by_cases t : s.r 5 = 0
      · rw [ite_eq_right (by simp [t]),g.three]
        have u := (j.mask (by omega) y').mp (b2.symm.trans t)
        have live : s.r 6 ≠ 0 := by rw [b3,ne_eq,j.mask space u];omega
        exact selected law h (w:=48) space u b3 live (by omega) out
      · rw [ite_eq_left (by simp;exact t),g.two]
        exact selected law h (w:=32) (by omega) y' b2 t (by omega) out
    · rw [ite_eq_left (by simp;exact y),g.one]
      exact selected law h (w:=16) (by omega) x b1 y (by omega) out
  · rw [ite_eq_left (by simp;exact z)]
    apply Narrow.found law h (by omega) _ (by omega) out
    rw [a] at z ⊢
    exact j.taken (by omega) ok z

theorem hit {p} (law : Segments.Found p) (g : Quad.Linked p)
    {j i s t} (h : Job.Base j i s (Quad.reduce t)) (paint : FourLoads.Painted j i t)
    (space : i+64 ≤ j.data.count) (ok : i ≤ j.data.first) (found : j.data.first < i+64)
    (n : Nat) {post : Log → Prop} (out : post t.log) :
    j.Returns post (Quad.run p j.m 105 (n+20) s (Quad.reduce t)) := by
  rw [g.unpack]
  let b := Quad.split4 (Quad.reduce t)
  let u := Quad.unpack s b
  have base : j.Base i u b := ⟨h.regs,h.link,h.original,h.remaining⟩
  apply choose law g base _ _ _ _ space ok found n out
  · exact congrArg FoldMask.word paint.zero
  · exact congrArg FoldMask.word paint.one
  · exact congrArg FoldMask.word paint.two
  · exact congrArg FoldMask.word paint.three

theorem block {p} (law : Segments.Found p) (g : Quad.Linked p) (j : Job) :
    j.Block p 64 28 58 30 := by
  intro i n x post h ok space taken go
  rcases x with ⟨s,b⟩
  change j.Live i s b at h
  let t := Quad.compare4 (FourLoads.read4 j i b)
  let u := s.set 3 (moveD ((Quad.reduce t).q 7))
  have keep : j.Live i u (Quad.reduce t) :=
    ⟨⟨h.regs,h.link,h.original,h.remaining⟩,h.ptr,h.permit,h.constants⟩
  have log : t.log = j.data.emit i 64 b.log := FourLoads.reads space b
  have eq : u.r 3 = 0 ↔ i+64 ≤ j.data.first :=
    FourLoads.clear (FourLoads.paint h) space ok
  change j.Returns _ (Reach.run _ _ _ _ s b)
  rw [FourLoads.gather g h space (n+78)]
  change j.Returns _ (Quad.run p _ _ _ _ _)
  rw [g.compare,g.reduce]
  change j.Returns _ (Quad.run p j.m 55 (n+52+1) u (Quad.reduce t))
  rw [g.test]
  by_cases z : u.r 3 = 0
  · rw [ite_eq_right (by simp [z]),g.move]
    exact go (Segments.bump u 64,Quad.reduce t) (Narrow.advance keep space) log (eq.mp z)
  · rw [ite_eq_left (by simp;exact z)]
    have found := Nat.lt_of_not_ge (mt eq.mpr z)
    exact hit law g keep.toBase (FourLoads.paint h) space ok found (n+32)
      (log.symm ▸ taken found)

end Ordered
