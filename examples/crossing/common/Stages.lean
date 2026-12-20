-- @ref LLP 0049.017.014#chunk-contracts
import Ordered

namespace Stages
open Route Wide ByteLeaf Sweep Stream ScanLaw Locate

theorem below {j : Job} {i s b} (h : j.Live i s b) {k : Nat} (pos : 0 < k) (small : k < 2^64) :
    s.r 1 < idx k ↔ j.data.count < i+k := by
  have := j.room
  rw [h.remaining,BitVec.lt_def,ScanLaw.small (by omega),ScanLaw.small small]
  omega

theorem nonempty {j : Job} {i s b} (h : j.Live i s b) (room : i < j.data.count) :
    s.r 1 ≠ 0 := by
  have := j.room
  rw [h.remaining]
  intro bad
  have t := congrArg BitVec.toNat bad
  rw [small (by omega),show (0 : Word).toNat = 0 by rfl] at t
  omega

theorem flags {j : Job} {i s b} (h : j.Live i s b) :
    j.Live i (Segments.flags s) b :=
  ⟨⟨h.regs,h.link,h.original,h.remaining⟩,h.ptr,h.permit,h.constants⟩

theorem residue {j : Job} {i s b} (h : j.Live i s b) :
    j.Live i (Segments.residue s) b :=
  ⟨⟨h.regs,h.link,h.original,h.remaining⟩,h.ptr,h.permit,h.constants⟩

theorem rewind {j : Job} {i s b} (h : j.Live i s b) (room : i ≤ j.data.count)
    (big : 16 ≤ j.data.count) : j.Live (j.data.count-16) (Segments.reset s 16) b := by
  refine ⟨⟨h.regs,h.link,h.original,?_⟩,?_,h.permit,h.constants⟩
  · rw [Nat.sub_sub_self big];rfl
  · change s.r 0 + s.r 1 - 16 = _
    rw [h.ptr,h.remaining,j.offset,Nat.add_sub_cancel' room]
    unfold Input.atByte
    rw [←Glide.sub16 _ big,BitVec.sub_eq_add_neg,BitVec.sub_eq_add_neg,BitVec.add_assoc]

theorem done {p} (g : Segments.Linked p) {j : Job} {s b i}
    (h : j.Live i s b) (endOf : i = j.data.count) (ok : i ≤ j.data.first)
    (log : Footprint j.data 64 15 b.log) {n : Nat} (time : 3 ≤ n) :
    j.Finished (Segments.run p j.m 23 n s b) := by
  have z : s.r 1 = 0 := by rw [h.remaining,endOf,Nat.sub_self];rfl
  have := j.data.limit
  rw [show n=n-1+1 by omega,g.last,ite_eq_left (by simp [z])]
  exact Narrow.empty g.empty h.toBase (by omega) (by omega) log

theorem overlap {p} (g : Segments.Linked p) {j : Job} {s b i}
    (h : j.Live i s b) (short : j.data.count < i+16) (big : 16 ≤ j.data.count)
    (ok : i ≤ j.data.first) (seen : b.log = j.data.seen i)
    {n : Nat} (time : 85 ≤ n) :
    j.Finished (Segments.run p j.m 23 n s b) := by
  have limit := j.data.limit
  by_cases eq : i = j.data.count
  · exact done g h eq ok (.inr (.inl ⟨by omega,by rw [seen,eq]⟩)) (by omega)
  have nz := nonempty h (by omega)
  rw [show n=n-85+80+4+1 by omega,g.last,ite_eq_right (by simp;exact nz),g.reset]
  let u := Segments.reset s 16
  let r := j.data.count-16
  have live : j.Live r u b := rewind h (by omega) big
  have fin : r+16 = j.data.count := Nat.sub_add_cancel big
  refine Sweep.last (Narrow.block g j) (bound:=64) (overlap:=15) (n:=n-85) (s:=(u,b))
    (by decide) live seen ok fin (by omega) (by omega) (by omega) ?_
  rintro ⟨t,l⟩ inv log complete
  change j.Live (r+16) t l at inv
  change j.Finished (Segments.run p j.m 19 (n-85+69) t l)
  have z : t.r 1 = 0 := by rw [inv.remaining,fin,Nat.sub_self];rfl
  rw [g.advance,ite_eq_left (by rw [z];decide),g.residue,
    ite_eq_left (by change t.r 1 < 16;rw [z];decide)]
  exact done g (residue (flags inv)) fin (by omega) log (by omega)

-- Induct on the unseen extent. Each successful transfer may select a
-- different implementation. Only the final window can move backwards.
def Stage (j : Job) (p : Text) (i pc w : Nat) :=
  ∀ s b n, j.Live i s b → b.log = j.data.seen i → i ≤ j.data.first →
    i+w ≤ j.data.count → 16 ≤ j.data.count →
    100*(j.data.count-i+1) ≤ n → j.Finished (Segments.run p j.m pc n s b)

theorem choose {p} (g : Segments.Linked p) (q : Quad.Linked p) {j : Job} {i s b}
    (h : j.Live i s b) (seen : b.log = j.data.seen i) (ok : i ≤ j.data.first)
    (big : 16 ≤ j.data.count) {pc} (point : pc = 19 ∨ pc = 58)
    (small : Stage j p i 8 16) (large : Stage j p i 28 64)
    {n : Nat} (time : 100*(j.data.count-i+1)+5 ≤ n) :
    j.Finished (Segments.run p j.m pc n s b) := by
  have tiny (t : Nat) (time' : 100*(j.data.count-i+1)+2 ≤ t) :
      j.Finished (Segments.run p j.m 21 t (Segments.flags s) b) := by
    have after := residue (flags h)
    rw [show t=t-2+2 by omega,g.residue]
    split
    · next lt =>
      exact overlap g after ((below (flags h) (k:=16) (by decide) (by decide)).mp lt)
        big ok seen (by omega)
    · next ge =>
      have := mt (below (flags h) (k:=16) (by decide) (by decide)).mpr ge
      exact small _ _ _ after seen ok (by omega) big (by omega)
  have test := below h (k:=64) (by decide) (by decide)
  rw [show n=n-3+1+2 by omega]
  rcases point with rfl|rfl
  · rw [g.advance]
    split
    · exact tiny _ (by omega)
    · next ge => exact large _ _ _ (flags h) seen ok (Nat.le_of_not_lt (mt test.mpr ge)) big (by omega)
  · change j.Finished (Quad.run p j.m 58 (n-3+1+2) s b)
    rw [q.advance]
    split
    · rw [q.jump];exact tiny _ (by omega)
    · next ge => exact large _ _ _ (flags h) seen ok (Nat.le_of_not_lt (mt test.mpr ge)) big (by omega)

theorem both {p} (g : Segments.Linked p) (q : Quad.Linked p) (j : Job) (i : Nat) :
    Stage j p i 8 16 ∧ Stage j p i 28 64 := by
  suffices gen : ∀ c i, j.data.count-i = c → Stage j p i 8 16 ∧ Stage j p i 28 64 from
    gen _ i rfl
  intro c
  induction c using Nat.strongRecOn with
  | ind c ih =>
    intro start rem
    have block {w entry next ticks} (step : j.Block p w entry next ticks)
        (point : next = 19 ∨ next = 58) (width : 0 < w ∧ w ≤ 64) : Stage j p start entry w := by
      intro s b n h l ok space big time
      rw [show n=n-80+80 by omega]
      apply Sweep.advance step (s:=(s,b)) (n:=n-80) (bound:=64) (overlap:=15) width.2 h l ok space
      rintro ⟨t,u⟩ inv seen le
      change j.Live (start+w) t u at inv
      obtain ⟨sm,lg⟩ := ih (j.data.count-(start+w)) (by omega) (start+w) rfl
      exact choose g q inv seen le big point sm lg (by omega)
    exact ⟨block (Narrow.block g j) (.inl rfl) (by decide),
      block (Ordered.block g.found q j) (.inr rfl) (by decide)⟩

def Verified (p : Text) :=
  ∀ j : Job, 16 ≤ j.data.count →
    j.Finished (Reach.run p j.m 0 (100*(j.data.count+1)+8) j.entry j.start)

theorem verify {p} (g : Segments.Linked p) (q : Quad.Linked p) : Verified p := by
  intro j big
  have no (k : Nat) (le : k ≤ 16) : ¬j.entry.r 1 < idx k := by
    rw [j.length,BitVec.lt_def,ScanLaw.small j.room,ScanLaw.small (by omega)];omega
  have base : j.Live 0 (Segments.launch j.entry) (Chunks.setup j.start) := by
    refine ⟨⟨rfl,rfl,j.length,j.length⟩,?_,rfl,rfl,rfl,rfl⟩
    change j.entry.r 0 = _
    simp [Input.atByte,idx,j.base]
  change j.Finished (Segments.run _ _ _ _ _ _)
  rw [g.entry,ite_eq_right (show ¬j.entry.r 1 < 8 from no 8 (by decide)),
    ite_eq_right (show ¬j.entry.r 1 < 16 from no 16 (by decide))]
  exact (both g q j 0).1 _ _ _ base rfl (by omega) (by omega) big (by omega)

end Stages
