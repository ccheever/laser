-- @ref LLP 0049.017.014#chunk-contracts
import PageRead

namespace InPlace
open ReaderISA O2.ISA LaserP.Settlement
set_option maxHeartbeats 2000000

-- State carried across calls. Region order and the reply site are free.
structure Layout where
  x : Nat
  y : Nat
  n : Nat
  out : U

structure Ready (d : Layout) (t : Arm.S) (m : Mem) : Prop where
  first : Region t m d.x d.n
  second : Region t m d.y d.n
  fit : 8*d.n < 2^32
  apart : d.x+32*d.n ≤ d.y ∨ d.y+32*d.n ≤ d.x
  isolated : ∀ b, b = d.x ∨ b = d.y → ∀ i, i < 32*d.n → ¬Within d.out 8 (uv (b+i))
  write : m.canWrite d.out 8
  read : m.canRead d.out 8

def Will (c : Split.Caller) (a : IndexRead.Code) (d : Layout) (t : Arm.S) (s : K) (v : U) :=
  let post := fun q final => Split.Exit c a s v q final ∧ Ready d t final.mem
  ∀ q prog, (∃ final, Path prog (s.place q (uv c.base)) final ∧ post q final) ∧
    Arm64.StepReaches prog (post q) (s.place q (uv c.base))

variable {t : Arm.S} {a : IndexRead.Code} {c : Split.Caller} {d : Layout}
  {s : K} {tab : Pins.Table} {i id : Nat} {snap : Snapshot}

theorem carry {v} (ready : Ready d t s.mem) (out : s.x 7 = d.out)
    (runs : Split.Runs c a s v) : Will c a d t s v := by
  unfold Will
  intro post q prog
  obtain ⟨u,h,done⟩ := (runs q prog).1
  have fixed : Stable s.mem u.mem := by
    obtain ⟨_,rfl,_,_,_,_,_,st,_,_⟩ := done
    exact st
  have away := ready.isolated
  rw [← out] at away
  have holds : post q u :=
    ⟨done,preserve done ready.first (away _ (.inl rfl)),
      preserve done ready.second (away _ (.inr rfl)),ready.fit,ready.apart,ready.isolated,
      (fixed.write _ _).trans ready.write,(fixed.read _ _).trans ready.read⟩
  exact ⟨⟨u,h,holds⟩,h.reaches (.here holds)⟩

-- A holder can pick a registered live name. Reconstruct the payload
-- from the allocation in its table, never from the current root.
structure Loan (tab : Pins.Table) (i id : Nat) (d : Layout) (t : Arm.S) (s : K) : Prop where
  valid : Pins.Valid tab
  live : id ∈ tab.names i
  number : s.x 4 = uv id
  located : ∀ sn, tab.heap.data i = some sn →
    sn.pair = Receipt.pack (Arm.Forward.arrays t d.x d.y d.n)
  image : Ready d t s.mem
  base : s.x 0 = uv d.x
  other : s.x 2 = uv d.y
  l : 4*(s.w 1).toNat = 32*d.n
  r : 4*(s.w 3).toNat = 32*d.n
  out : s.x 7 = d.out

def request (snap : Snapshot) (s : K) :=
  Split.logical s ⟨snap.pair.1.toArray⟩ ⟨snap.pair.2.toArray⟩

theorem unpack {p : Publication.Pair} (h : snap.pair = Receipt.pack p) (s : K) :
    request snap s = Split.logical s p.incoming p.across := by
  simp only [request,h,Receipt.pack]

theorem pinned (f : Split.Front c a) (proof : Checked a) (sites : Split.Mapped c a s.mem)
    (loan : Loan tab i id d t s) (owner : tab.heap.data i = some snap) :
    s.x 4 ≠ 0 ∧ 0 < tab.heap.held i ∧ Will c a d t s (request snap s) ∧
    ((s.x 5).toNat ∉ tab.names i → Will c a d t s miss) := by
  obtain ⟨positive,limit,bound⟩ := (loan.valid i).2 _ loan.live
  have eq : (s.x 4).toNat = id := by
    rw [loan.number,uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  have wr := loan.image.write
  rw [← loan.out] at wr
  refine ⟨fun z => ?_,Nat.lt_of_lt_of_le (List.length_pos_of_mem loan.live) (loan.valid i).1,?_,?_⟩
  · rw [z] at eq; exact Nat.ne_of_gt positive eq.symm
  · rw [unpack (loan.located _ owner)]
    exact carry loan.image loan.out (access f proof sites loan.image.first loan.image.second
      loan.base loan.other loan.l loan.r wr)
  intro retired
  have bad : s.x 4 ≠ s.x 5 := by
    intro same
    rw [← same,eq] at retired
    exact retired loan.live
  exact carry loan.image loan.out (Split.stale f proof sites wr (.inr bad))

#print axioms pinned
#print axioms carry
end InPlace
