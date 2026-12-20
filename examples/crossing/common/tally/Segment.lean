-- @ref LLP 0049.017.014#grouped-updates
import Join
import Envelope

namespace Segment
open Route Lap Envelope Scatter

-- One obligation per segment. An author can vary the code size, the
-- calculation of the address and the set of registers kept live.
structure Plan where
  width : Nat
  pc : Nat → Nat
  step : Nat → Step
  ready : Nat → Regs → Prop
  frame : Regs → Regs → Prop

def Live (r t : Regs) := ∀ d, d < 4 → t d = r d

def event (r : Regs) (m : Memory) (i : Nat) : Log :=
  let a := addr (r 0) i
  let b := r 2 + low (m a)*4
  let v := low (low (m b)+1)
  ⟨put m b v,[.write b v,.read b,.read a]⟩

def endAt (pc : Nat) (r : Regs) (log : Log) := some (Outcome.done r (BitVec.ofNat 64 pc) log)

structure Rules (p : Plan) : Prop where
  refl : ∀ r, p.frame r r
  trans : ∀ {r s t}, p.frame r s → p.frame s t → p.frame r t
  visit : ∀ {off j r m}, j < p.width → p.ready off r → Rights r m →
    off+j < (low (r 1)).toNat →
    ∃ t, p.step j r m = endAt (p.pc (j+1)) t (event r m (off+j)) ∧
      p.ready off t ∧ Live r t ∧ p.frame r t

inductive Path (p : Plan) (off : Nat) : Nat → Regs → Memory → Regs → Memory → Prop
  | done {r m} : Path p off p.width r m r m
  | next {j r m t out final} :
    Within (r 0) (low (r 1)) (addr (r 0) (off+j)) →
    Within (r 2) (low (r 3)) (projectTargets r m (off+j)) →
    p.step j r m = endAt (p.pc (j+1)) t (event r m (off+j)) →
    Path p off (j+1) t (event r m (off+j)).mem out final →
    Path p off j r m out final

theorem single {r m i} (ok : Rights r m) (h : i < (low (r 1)).toNat) :
    Within (r 0) (low (r 1)) (addr (r 0) i) ∧
    Within (r 2) (low (r 3)) (projectTargets r m i) ∧
    Rights r (event r m i).mem ∧ Snapshot (projectTargets r m) r (event r m i).mem := by
  have small := Nat.lt_trans h (low (r 1)).isLt
  have lt : BitVec.ofNat 64 i < low (r 1) := by
    rw [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]
    exact h
  have a := offset ok.keys lt
  have b := offset ok.bins (ok.valid _ lt)
  have same (u) (hit : u < low (r 1)) :
      (event r m i).mem (r 0+u*4) = m (r 0+u*4) := by
    apply frame
    have read := offset ok.keys hit
    have sep := ok.split
    unfold Within at read b
    intro eq
    unfold addr at eq
    rw [eq] at read
    omega
  refine ⟨a,b,⟨ok.keys,ok.bins,ok.split,?_⟩,?_⟩
  · intro j less
    rw [same _ less]
    exact ok.valid j less
  · intro j less
    have idx : BitVec.ofNat 64 j < low (r 1) := by
      rw [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (Nat.lt_trans less (low (r 1)).isLt)]
      exact less
    unfold projectTargets
    rw [same _ idx]

theorem live {r t m} (keep : Live r t) (ok : Rights r m) : Rights t m := by
  constructor <;> simp only [keep 0 (by decide),keep 1 (by decide),
      keep 2 (by decide),keep 3 (by decide)] <;>
    first | exact ok.keys | exact ok.bins | exact ok.split | exact ok.valid

theorem targets {r t m} (keep : Live r t) :
    projectTargets t m = projectTargets r m := by
  unfold projectTargets
  rw [keep 0 (by decide),keep 2 (by decide)]

theorem run {p : Plan} (rules : Rules p)
    {off j r m targets} (ready : p.ready off r) (ok : Rights r m)
    (snap : Snapshot targets r m) (room : off+p.width ≤ (low (r 1)).toNat)
    (inRange : j ≤ p.width) :
    ∃ out final, Path p off j r m out final ∧ p.frame r out ∧ Live r out ∧
      Result targets (off+j) (p.width-j) m final := by
  by_cases stop : j = p.width
  · subst j
    refine ⟨r,m,.done,rules.refl r,fun _ _ => rfl,?_⟩
    rw [Nat.sub_self]
    intro a
    rfl
  have lt : off+j < (low (r 1)).toNat := by omega
  obtain ⟨t,step,next,kept,frame⟩ := rules.visit (by omega : j < p.width) ready ok lt
  obtain ⟨read,write,rights,stable⟩ := single ok lt
  have same : Snapshot targets t (event r m (off+j)).mem := by
    intro i h
    rw [kept _ (by decide)] at h
    rw [Segment.targets kept,stable i h,snap i h]
  obtain ⟨out,final,path,f,later,result⟩ := run rules next (live kept rights) same
    (by rw [kept 1 (by decide)];exact room) (by omega : j+1 ≤ p.width)
  refine ⟨out,final,.next read write step path,rules.trans frame f,
    fun i h => (later i h).trans (kept i h),?_⟩
  rw [show p.width-j=p.width-(j+1)+1 by omega]
  apply prepend
  rw [←snap _ lt,Nat.add_assoc]
  exact result
termination_by p.width-j
decreasing_by omega

end Segment
