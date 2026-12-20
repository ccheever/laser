-- @ref LLP 0049.017.014#carrying-a-vector-result
import Batch

namespace Remainder
open Route Lap Envelope Lanes

structure Plan where
  header : Nat
  success : Nat
  failure : Nat
  setup : Batch.Cut
  body : Batch.Cut

def init (r : Regs) :=
  let i := low (r 2) &&& 0xffffff80
  change (change (change r 11 (low (r 2))) 12 i) 13 (i ||| 0x200000000)

def cell (r : Regs) (m : Memory) := low (m (r 0 + r 12*4))
def after (r : Regs) (x : Word) :=
  let t := change (change r 14 x) 9 (pick .upper (low (r 9)) (low x))
  let t := change t 10 (pick .lower (low x) (low (r 10)))
  change (change t 12 (r 12+1)) 13 (r 13+1)

def seen (r : Regs) (m : Memory) : Log := ⟨m,[.read (r 0 + r 12*4)]⟩
def lap (p : Plan) (r : Regs) (m : Memory) : Option Outcome :=
  let x := cell r m
  let t := after r x
  if low x < low (r 8) then
    if r 12+1 < r 11 then some (.done t (BitVec.ofNat 64 p.header) (seen r m))
    else some (.done t (BitVec.ofNat 64 p.success) (seen r m))
  else some (.done (change r 14 x) (BitVec.ofNat 64 p.failure) (seen r m))

structure Equations (p : Plan) : Prop where
  enter : ∀ r m, p.setup r m =
    if r 2 &&& 127 == 0 then Batch.exit p.success r m
    else Batch.exit p.header (init r) m
  step : ∀ r m, p.body r m = lap p r m

theorem masks (w : Word) :
    (low w &&& 0xffffff80).toNat = (low w).toNat/128*128 ∧
    (w &&& 127).toNat = (low w).toNat%128 := by
  have hi := Nat.and_div_two_pow (a:=(low w).toNat) (b:=0xffffff80) (n:=7)
  have lo := Nat.and_mod_two_pow (a:=(low w).toNat) (b:=0xffffff80) (n:=7)
  change ((low w).toNat &&& 0xffffff80) / 128 = (low w).toNat / 128 &&& (2^25-1) at hi
  change ((low w).toNat &&& 0xffffff80) % 128 = (low w).toNat % 128 &&& 0 at lo
  rw [Nat.and_two_pow_sub_one_eq_mod] at hi
  rw [Nat.and_zero] at lo
  rw [BitVec.toNat_and,BitVec.toNat_and]
  change (low w).toNat &&& 0xffffff80 = _ ∧ w.toNat &&& (2^7 - 1) = _
  rw [Nat.and_two_pow_sub_one_eq_mod,Batch.low_nat] at *
  omega

structure Ready (base limit : Word) (n i : Nat) (m : Memory) (r : Regs) : Prop where
  ptr : r 0 = base
  width : (low (r 2)).toNat = n
  stop : r 11 = low (r 2)
  cursor : (r 12).toNat = i
  tag : r 13 = 0x200000000 + BitVec.ofNat 64 i
  limitOK : low (r 8) = limit
  prefixOK : Prefix (data m base) i (r 10) (r 9)
  below : FitsBelow (data m base) 0 i limit

theorem extend {base limit n i m r} (ok : Ready base limit n i m r) :
    Part (data m base) 0 (i+1) (after r (cell r m) 10) (after r (cell r m) 9) := by
  let x := cell r m
  have e : x = data m base i := by
    unfold data addr
    rw [←ok.cursor,←ok.ptr,BitVec.ofNat_toNat]
    rfl
  have single : Part (data m base) i 1 x x := by
    refine ⟨?_,⟨0,by decide,e⟩,⟨0,by decide,e⟩⟩
    intro j h
    rw [show j=0 by omega,Nat.add_zero,e]
    exact ⟨Nat.le_refl _,Nat.le_refl _⟩
  exact push (r:=change (change r 17 x) 16 x) ok.prefixOK single

end Remainder

namespace Remainder
open Route Lap Envelope Lanes

inductive Path (p : Plan) (m : Memory) : Regs → Regs → Nat → Prop
  | stop {r t pc} :
      Within (r 0) (low (r 2)) (r 0 + r 12*4) →
      p.body r m = some (.done t (BitVec.ofNat 64 pc) (seen r m)) → Path p m r t pc
  | next {r t out pc} :
      Within (r 0) (low (r 2)) (r 0 + r 12*4) →
      p.body r m = some (.done t (BitVec.ofNat 64 p.header) (seen r m)) →
      Path p m t out pc → Path p m r out pc

def Answer (p : Plan) (m : Memory) (base limit : Word) (n : Nat) (out : Regs) (pc : Nat) :=
  (pc = p.success ∧ Part (data m base) 0 n (out 10) (out 9) ∧ out 9 < limit) ∨
  (pc = p.failure ∧ out 13 = 0x200000000 + out 12 ∧ (out 12).toNat < n ∧ FitsBelow (data m base) 0 (out 12).toNat limit ∧
     ¬ data m base (out 12).toNat < limit)

theorem run {p : Plan} (rules : Equations p)
    {base limit n i m r} (ok : Ready base limit n i m r) (fit : Fits base (low (r 2)))
    (more : i < n) : ∃ out pc, Path p m r out pc ∧ Answer p m base limit n out pc := by
  have lt : r 12 < low (r 2) := by rw [BitVec.lt_def,ok.width,ok.cursor]; exact more
  have inside := offset (a:=r 0) (by rw [ok.ptr]; exact fit) lt
  have raw := rules.step r m
  unfold lap at raw
  dsimp only at raw
  have val : cell r m = data m base i := by
    unfold data addr
    rw [←ok.cursor,←ok.ptr,BitVec.ofNat_toNat]
    rfl
  rw [show low (cell r m) = cell r m from Calls.low_low _,ok.limitOK] at raw
  by_cases good : cell r m < limit
  · rw [ite_eq_left good] at raw
    let t := after r (cell r m)
    have range := extend ok
    have all : FitsBelow (data m base) 0 (i+1) limit := by
      intro j hj
      by_cases h : j < i
      · exact ok.below _ h
      · rw [Nat.zero_add,show j=i by omega,←val]
        exact good
    have inc := (Tail.advance lt).1
    rw [ok.cursor] at inc
    have tag : t 13 = 0x200000000 + BitVec.ofNat 64 (i+1) := by
      change r 13+1 = _
      rw [ok.tag,BitVec.ofNat_add,BitVec.add_assoc]
      rfl
    have ready : Ready base limit n (i+1) m t :=
      ⟨ok.ptr,ok.width,ok.stop,inc,tag,ok.limitOK,.some range,all⟩
    rw [ok.stop] at raw
    by_cases again : r 12+1 < low (r 2)
    · rw [ite_eq_left again] at raw
      rw [BitVec.lt_def,inc,ok.width] at again
      obtain ⟨out,pc,path,result⟩ := run rules ready fit again
      exact ⟨_,_,.next inside raw path,result⟩
    · rw [ite_eq_right again] at raw
      rw [BitVec.lt_def,inc,ok.width] at again
      have bound := (iff_all range limit).mpr all
      rw [show i+1=n by omega] at range
      exact ⟨_,_,.stop inside raw,.inl ⟨rfl,range,bound⟩⟩
  · rw [ite_eq_right good] at raw
    have k : (change r 14 (cell r m) 12).toNat = i := ok.cursor
    refine ⟨_,_,.stop inside raw,.inr ⟨rfl,?_⟩⟩
    rw [k,←val]
    refine ⟨?_,more,ok.below,good⟩
    change r 13 = 0x200000000 + r 12
    simp [ok.tag,←ok.cursor]
termination_by n-i
decreasing_by omega

end Remainder

namespace Remainder
open Route Lap Envelope Lanes

def Trace (p : Plan) (m : Memory) (r out : Regs) (pc : Nat) :=
  (p.setup r m = Batch.exit p.success r m ∧ out = r ∧ pc = p.success) ∨
  (p.setup r m = Batch.exit p.header (init r) m ∧ Path p m (init r) out pc)

theorem complete {p : Plan} (rules : Equations p) (r : Regs) (m : Memory)
    (fit : Fits (r 0) (low (r 2))) (nonempty : 0 < (low (r 2)).toNat)
    (prefixOK : Prefix (data m (r 0)) ((low (r 2)).toNat/128*128) (r 10) (r 9))
    (valid : FitsBelow (data m (r 0)) 0 ((low (r 2)).toNat/128*128) (low (r 8))) :
    ∃ out pc, Trace p m r out pc ∧ Answer p m (r 0) (low (r 8)) (low (r 2)).toNat out pc := by
  have raw := rules.enter r m
  obtain ⟨first,test⟩ := masks (r 2)
  simp only [beq_iff_eq] at raw
  by_cases zero : r 2 &&& 127 = 0
  · rw [ite_eq_left zero] at raw
    rw [zero] at test
    change 0 = _ at test
    rw [show (low (r 2)).toNat/128*128=(low (r 2)).toNat by omega] at prefixOK valid
    have part : Part (data m (r 0)) 0 (low (r 2)).toNat (r 10) (r 9) := by
      generalize (low (r 2)).toNat = n at nonempty prefixOK ⊢
      generalize r 10 = a at prefixOK ⊢
      generalize r 9 = b at prefixOK ⊢
      cases prefixOK with
      | start => omega
      | some h => exact h
    exact ⟨r,p.success,.inl ⟨raw,rfl,rfl⟩,.inl ⟨rfl,part,(iff_all part _).mpr valid⟩⟩
  · rw [ite_eq_right zero] at raw
    have more : (low (r 2)).toNat/128*128 < (low (r 2)).toNat := by
      have nz : (r 2 &&& 127).toNat ≠ 0 := fun eq => zero (BitVec.eq_of_toNat_eq eq)
      omega
    have tag : init r 13 = 0x200000000 + BitVec.ofNat 64 ((low (r 2)).toNat/128*128) := by
      rw [←first,BitVec.ofNat_toNat]
      simp only [BitVec.setWidth_eq]
      change (low (r 2) &&& 0xffffff80 ||| 0x200000000) = _
      rw [BitVec.add_comm,BitVec.add_eq_or_of_and_eq_zero]
      rw [BitVec.and_assoc,show (0xffffff80 : Word) &&& 0x200000000 = 0 by decide]
      simp
    have ready : Ready (r 0) (low (r 8)) _ _ m (init r) :=
      ⟨rfl,rfl,rfl,first,tag,rfl,prefixOK,valid⟩
    obtain ⟨out,pc,path,result⟩ := run rules ready fit more
    exact ⟨_,_,.inr ⟨raw,path⟩,result⟩

end Remainder
