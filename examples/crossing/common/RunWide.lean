-- @ref LLP 0049.017.014#chunk-contracts
import Tiny

namespace RunWide
open Route Stream Sweep Wide ScanLaw ByteLeaf

def ticks (n : Nat) := 100*(n+1)+8

theorem smallInput {p} (law : Segments.Linked p) (g : ShortCode.Linked p)
    (j : Job) (short : j.data.count < 8) :
    j.Finished (ShortCode.run p j.m 61 (100*(j.data.count+1)+5)
      (Chunks.init .delegate j.entry) j.start) := by
  let s := Chunks.init .delegate j.entry
  have live : Tiny.Live j 0 s j.start := by
    refine ⟨⟨rfl,rfl,j.length,j.length⟩,?_,rfl,rfl⟩
    change j.entry.r 0 = _
    simp [Input.atByte,idx,j.base]
  rw [g.start]
  change j.Finished (if (s.r 1 == 0) != false then _ else _)
  by_cases e : j.data.count = 0
  · have z : s.r 1 = 0 := by rw [live.remaining,e];rfl
    rw [ite_eq_left (by simp [z])]
    have := j.data.limit
    exact Tiny.finish law.empty live.toBase (by omega)
      (.inr (.inl ⟨by omega,by rw [e];rfl⟩)) (by omega)
  · have z : s.r 1 ≠ 0 := by
      intro bad
      have h := congrArg BitVec.toNat bad
      rw [live.remaining,Nat.sub_zero,small j.room,show (0 : Word).toNat = 0 by rfl] at h
      contradiction
    rw [ite_eq_right (by simp;exact z)]
    exact Tiny.loop law g live (by omega) (by omega) (by omega)

def Verified (p : Text) := ∀ j : Job,
  j.Finished (Reach.run p j.m 0 (ticks j.data.count) j.entry j.start)

theorem verify {p} (law : Segments.Linked p) (q : Quad.Linked p) (g : ShortCode.Linked p) :
    Verified p := by
  intro j
  by_cases big : 16 ≤ j.data.count
  · exact Stages.verify law q j big
  change j.Finished (Segments.run p j.m 0 (100*(j.data.count+1)+8) j.entry j.start)
  rw [law.entry]
  have bound : j.entry.r 1 < 16 := by
    rw [j.length,BitVec.lt_def,small j.room]
    exact Nat.lt_of_not_ge big
  split
  · next tiny =>
    rw [j.length,BitVec.lt_def,small j.room] at tiny
    exact smallInput law g j tiny
  · next half =>
    rw [j.length,BitVec.lt_def,small j.room] at half
    have ready : j.Live 0 (Segments.launch j.entry) (Chunks.setup j.start) := by
      refine ⟨⟨rfl,rfl,j.length,j.length⟩,?_,rfl,rfl,rfl,rfl⟩
      change j.entry.r 0 = _
      simp [Input.atByte,idx,j.base]
    exact Eight.beginScan law g ready rfl (Nat.le_of_not_lt half)
      (Nat.lt_of_not_ge big) (by omega)

-- No externally supplied return value, register set, length, log or fuel.
def invoke (p : Text) (m : Journal.Memory) (s : State) (q : Nat → Q) :=
  Reach.run p m 0 (ticks (s.r 1).toNat) s ⟨q,[],within (s.r 0) (s.r 1).toNat⟩

theorem result {p} (ok : Verified p) {m : Journal.Memory} {s : State} (q : Nat → Q)
    {xs : List UInt8} (view : View (ByteView.read m) (s.r 0) xs)
    (len : (s.r 1).toNat = xs.length)
    (range : (s.r 0).toNat+xs.length < 2^64) :
    ∃ y, invoke p m s q = some y ∧ y.pc = (s.r 30).toNat ∧
      saved y.s y.b = saved s ⟨q,[],within (s.r 0) xs.length⟩ ∧
      y.s.r 0 = idx (Locate.seek xs) ∧
      Footprint ⟨s.r 0,xs,Locate.bad,range⟩ 64 15 y.b.log ∧
      min xs.length (Locate.seek xs+1) ≤ y.b.log.length ∧ y.b.log.length ≤ xs.length+15 ∧
      y.b.log.length ≤ Locate.seek xs+64 := by
  have length : s.r 1 = idx xs.length := by
    apply BitVec.eq_of_toNat_eq
    rw [len,small (by omega)]
  let j : Job := ⟨⟨s.r 0,xs,Locate.bad,range⟩,m,s,q,view,rfl,rfl,length⟩
  obtain ⟨y,h,link,regs,out,log⟩ := ok j
  rw [invoke,len]
  exact ⟨y,h,link,regs,out,log,cost log⟩

end RunWide
