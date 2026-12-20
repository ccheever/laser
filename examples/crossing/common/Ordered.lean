-- @ref LLP 0049.017.014#chunk-contracts
import FourLoads

namespace Ordered
open Route Wide ByteLeaf Sweep Stream Locate ScanLaw

theorem selected {j i s b} (h : Job.Base j i s b)
    {k : Nat} (space : i+16*k+16 ≤ j.data.count) (ok : i+16*k ≤ j.data.first)
    (reg : FoldMask.word (b.q k) = code (j.vec (i+16*k))) (nz : FoldMask.word (b.q k) ≠ 0) :
    Switch.target s b k = ((j.entry.r 30).toNat,saved j.entry j.start,idx j.data.first,b.log) := by
  have rem : (if k == 0 then s.r 1 else s.r 1 - idx (16*k)) = s.r 1 - idx (16*k) := by
    split
    · next z => have : k = 0 := by simpa using z
                subst k;exact (BitVec.sub_zero _).symm
    · rfl
  simp only [Switch.target]
  rw [rem,h.link,h.regs,h.original,h.remaining,minus (by omega),Nat.sub_sub,passed (by omega)]
  rw [reg] at nz ⊢
  rw [←j.taken space ok nz,idx,idx]
  simp only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq]

theorem choose {j i s b} (h : Job.Base j i s b) (paint : FourLoads.Painted j i b)
    (space : i+64 ≤ j.data.count) (ok : i ≤ j.data.first) (hit : j.data.first < i+64) :
    Switch.select b (Switch.target s b 0) (Switch.target s b 1)
      (Switch.target s b 2) (Switch.target s b 3) =
      ((j.entry.r 30).toNat,saved j.entry j.start,idx j.data.first,b.log) := by
  have a : FoldMask.word (b.q 0) = code (j.vec i) := congrArg FoldMask.word paint.zero
  have b1 : FoldMask.word (b.q 1) = code (j.vec (i+16)) := congrArg FoldMask.word paint.one
  have b2 : FoldMask.word (b.q 2) = code (j.vec (i+32)) := congrArg FoldMask.word paint.two
  have b3 : FoldMask.word (b.q 3) = code (j.vec (i+48)) := congrArg FoldMask.word paint.three
  unfold Switch.select
  by_cases z : FoldMask.word (b.q 0) = 0
  · rw [ite_eq_right (by simp [z])]
    have x := (j.mask (by omega) ok).mp (a.symm.trans z)
    by_cases y : FoldMask.word (b.q 1) = 0
    · rw [ite_eq_right (by simp [y])]
      have y' := (j.mask (by omega) x).mp (b1.symm.trans y)
      by_cases t : FoldMask.word (b.q 2) = 0
      · rw [ite_eq_right (by simp [t])]
        have u := (j.mask (by omega) y').mp (b2.symm.trans t)
        have live : FoldMask.word (b.q 3) ≠ 0 := by rw [b3,ne_eq,j.mask space u];omega
        exact selected h space u b3 live
      · rw [ite_eq_left (by simp;exact t)]
        exact selected h (by omega) y' b2 t
    · rw [ite_eq_left (by simp;exact y)]
      exact selected h (by omega) x b1 y
  · rw [ite_eq_left (by simp;exact z)]
    exact selected h (by omega) ok a z

theorem hit {p entry} (g : Switch.Valid p entry)
    {j i s t} (h : Job.Base j i s (Quad.reduce t)) (paint : FourLoads.Painted j i t)
    (space : i+64 ≤ j.data.count) (ok : i ≤ j.data.first) (found : j.data.first < i+64)
    (n : Nat) {post : Log → Prop} (out : post t.log) :
    j.Returns post (Quad.run p j.m entry (n+20) s (Quad.reduce t)) := by
  have law := g j.m s (Quad.reduce t) n
  rw [choose h ⟨paint.zero,paint.one,paint.two,paint.three⟩ space ok found] at law
  obtain ⟨y,run,eq⟩ := Option.map_eq_some_iff.mp law
  simp only [Switch.observe,Prod.mk.injEq] at eq
  refine ⟨y,run,eq.1,eq.2.1,eq.2.2.1,?_⟩
  rw [eq.2.2.2];exact out

theorem block {p} (g : Quad.Linked p) (j : Job) :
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
  obtain ⟨entry,test,pick⟩ := g.pick
  rw [test]
  by_cases z : u.r 3 = 0
  · rw [ite_eq_right (by simp [z]),g.move]
    exact go (Segments.bump u 64,Quad.reduce t) (Narrow.advance keep space) log (eq.mp z)
  · rw [ite_eq_left (by simp;exact z)]
    have found := Nat.lt_of_not_ge (mt eq.mpr z)
    exact hit pick keep.toBase (FourLoads.paint h) space ok found (n+32)
      (log.symm ▸ taken found)

end Ordered
