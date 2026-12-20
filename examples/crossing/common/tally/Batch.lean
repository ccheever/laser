-- @ref LLP 0049.017.014#carrying-a-vector-result
import Envelope
import Vector

namespace Batch
open Route Lap Envelope Lanes
abbrev Cut := Regs → Memory → Option Outcome

-- Named destinations and transitions. The client proves Equations
-- by executing the words between each pair of cuts.
structure Plan where
  header : Nat
  vector : Nat
  invalid : Nat
  passed : Nat
  replay : Nat
  rest : Nat
  start : Cut
  head : Cut
  check : Cut
  back : Cut
  words : List Nat

def exit (pc : Nat) (r : Regs) (m : Memory) : Option Outcome :=
  some (.done r (BitVec.ofNat 64 pc) ⟨m,[]⟩)

def initial (r : Regs) : Regs :=
  let s := change (change (change r 11 0) 12 0) 9 0
  let t := change (change s 13 (low (r 2) >>> 7)) 10 0xffffffff
  change (change t 14 0xfffffffe00000000) 15 (r 0)

def endKey (r : Regs) : Word := low (low (r 12 * 128) + 128)
def prepared (r : Regs) :=
  change (change (change r 16 (low (r 12 * 128))) 16 (endKey r)) 16 (r 0 + r 11 * 4)

def advance (r : Regs) :=
  change (change (change (change r 12 (low (r 12+1))) 11 (r 11+128))
    14 (r 14-128)) 15 (r 15+512)

structure Equations (p : Plan) : Prop where
  entry : ∀ r m, p.start r m = exit p.header (initial r) m
  guard : ∀ r m, p.head r m =
    if low (r 2) < low (endKey r) then
      exit p.invalid (change (change r 16 (low (r 12*128))) 16 (endKey r)) m
    else exit p.vector (prepared r) m
  lanes : accepts (wants 128) p.words
  compare : ∀ r m, p.check r m = some (choose p.passed p.replay r m)
  edge : ∀ r m, p.back r m =
    if low (advance r 12) = low (r 13) then exit p.rest (advance r) m
    else exit p.header (advance r) m

-- A ready file contains a verified prefix and live loop inputs.
-- Only the width of the original count is part of the interface.
structure Ready (base limit : Word) (n i : Nat) (m : Memory) (r : Regs) : Prop where
  baseOK : r 0 = base
  count : (low (r 2)).toNat = n
  limitOK : low (r 8) = limit
  index : (r 12).toNat = i
  offset : (r 11).toNat = i*128
  total : (low (r 13)).toNat = n/128
  bias : r 14 = 0xfffffffe00000000 - BitVec.ofNat 64 (i*128)
  current : r 15 = addr base (i*128)
  prefixOK : Prefix (data m base) (i*128) (r 10) (r 9)

theorem low_nat (w : Word) : (low w).toNat = w.toNat % 4294967296 := by
  simp [low]
  omega

theorem init (r : Regs) (m : Memory) :
    Ready (r 0) (low (r 8)) (low (r 2)).toNat 0 m (initial r) := by
  refine ⟨rfl,rfl,rfl,rfl,rfl,?_,rfl,?_,.start⟩
  · change (low (low (r 2) >>> 7)).toNat = (low (r 2)).toNat / 128
    rw [low_nat,BitVec.toNat_ushiftRight,Nat.shiftRight_eq_div_pow,low_nat]
    change _ % 4294967296 = _ / 128
    omega
  · change r 0 = addr (r 0) 0
    simp [addr]

theorem end_safe {base limit n i m r} (ok : Ready base limit n i m r)
    (more : i < n/128) : ¬ low (r 2) < low (endKey r) := by
  have count := ok.count
  have index := ok.index
  have bound : n < 4294967296 := by rw [low_nat] at count; omega
  unfold endKey
  rw [BitVec.lt_def, count, Calls.low_low]
  rw [low_nat,BitVec.toNat_add,low_nat,BitVec.toNat_mul,index]
  change ¬ n < (((i*128 % 2^64) % 4294967296 + 128) % 2^64) % 4294967296
  omega

end Batch

namespace Batch
open Route Lap Envelope Lanes

-- Concrete observations between scalar cuts. Each vector live-in is
-- arbitrary. It is overwritten before use in this producer.
structure Visit (p : Plan) (m : Memory) (v : Values) (r t : Regs) (pc : Nat) : Prop where
  preparedOK : p.head r m = exit p.vector (prepared r) m
  vectorOK : ∃ f, run 16 p.words {} = some f ∧
    addresses f = List.range 128 ∧ f.touched = 0xf00ff ∧ writes f = [16,17] ∧
    (∀ i ∈ addresses f, Within (r 0) (low (r 2)) (addr (prepared r 16) i)) ∧
    VectorStep.execute m p.words (VectorStep.realize m (prepared r 16) (prepared r) v {}) =
      some (VectorStep.realize m (prepared r 16) (prepared r) v f) ∧
    p.check (VectorStep.realize m (prepared r 16) (prepared r) v f).gpr m = exit pc t m

def Kept (r t : Regs) :=
  ∀ i, i < 16 → i ≠ 9 → i ≠ 10 → t i = r i

theorem block {p : Plan} (rules : Equations p)
    {base limit n i m r} (ok : Ready base limit n i m r)
    (fit : Fits base (low (r 2))) (more : i < n/128) (live : Values) :
    ∃ t, Visit p m live r t (if low (t 9) < limit then p.passed else p.replay) ∧
      Kept r t ∧ Part (data m base) 0 ((i+1)*128) (t 10) (t 9) := by
  obtain ⟨f,ran,order,writesOK,changed,term⟩ := interpret rules.lanes
  let x := prepared r
  let y := reduced x f m live
  let t := merged y
  have atBase : x 0 = base := ok.baseOK
  have pointer : x 16 = addr (x 0) (i*128) := by
    change r 0 + r 11 * 4 = addr (r 0) (i*128)
    rw [←ok.offset]
    simp [addr]
  have same (j : Nat) (h : j < 16) : y j = r j := by
    have absent : j ∉ Lanes.writes f := by rw [writesOK]; simp; omega
    have retain : y j = x j := retained (by omega) absent
    rw [retain]
    simp [x,prepared,change,show j ≠ 16 by omega]
  have step := term x m (i*128) live pointer
  rw [atBase] at step
  have prev : Prefix (data m base) (i*128) (y 10) (y 9) := by
    rw [same _ (by decide),same 9 (by decide)]
    exact ok.prefixOK
  refine ⟨t,⟨?_,f,ran,order,changed,writesOK,?_,VectorStep.replay ran m _ live,?_⟩,?_,?_⟩
  · rw [rules.guard,ite_eq_right (end_safe ok more)]
  · change ∀ j ∈ addresses f, Within (r 0) (low (r 2)) (addr (x 16) j)
    rw [pointer,atBase,ok.baseOK]
    exact accesses order fit (by rw [ok.count]; omega)
  · change p.check y m = _
    rw [rules.compare]
    have h : low (y 8) = limit := by rw [same 8 (by decide),ok.limitOK]
    unfold choose
    rw [h]
    rfl
  · intro j h a b
    simp [t,merged,change,a,b,same j h]
  · rw [show (i+1)*128 = i*128+128 by omega]
    exact push prev step

theorem move {base limit n i m r t} (ok : Ready base limit n i m r)
    (more : i < n/128) (save : Kept r t)
    (claimed : Part (data m base) 0 ((i+1)*128) (t 10) (t 9)) :
    Ready base limit n (i+1) m (advance t) := by
  have eq (j : Nat) (h : j < 16) (a : j ≠ 9) (b : j ≠ 10) :=
    save j h a b
  have count := ok.count
  rw [low_nat] at count
  refine ⟨(eq 0 (by decide) (by decide) (by decide)).trans ok.baseOK,?_,?_,?_,?_,?_,?_,?_,.some claimed⟩
  · change (low (t 2)).toNat = _
    rw [eq 2 (by decide) (by decide) (by decide),ok.count]
  · change low (t 8) = _
    rw [eq 8 (by decide) (by decide) (by decide),ok.limitOK]
  · change (low (t 12+1)).toNat = _
    rw [eq 12 (by decide) (by decide) (by decide),low_nat,BitVec.toNat_add,ok.index]
    change (i+1)%2^64%4294967296 = _
    omega
  · change (t 11+128).toNat = _
    rw [eq 11 (by decide) (by decide) (by decide),BitVec.toNat_add,ok.offset]
    change (i*128+128)%2^64 = _
    omega
  · change (low (t 13)).toNat = _
    rw [eq 13 (by decide) (by decide) (by decide),ok.total]
  · change t 14 - 128 = _
    rw [eq 14 (by decide) (by decide) (by decide),ok.bias,
        show (i+1)*128 = i*128+128 by omega,BitVec.ofNat_add,BitVec.sub_sub]
    rfl
  · change t 15 + 512 = _
    rw [eq 15 (by decide) (by decide) (by decide),ok.current,
        show (i+1)*128 = i*128+128 by omega,←plus]
    rfl

end Batch

namespace Batch
open Route Lap Envelope Lanes

-- A bounded trace, including the choice of which block to replay.
inductive Path (p : Plan) (m : Memory) (live : Nat → Values) :
    Nat → Regs → Nat → Regs → Nat → Prop
  | retry {i r t} :
    Visit p m (live i) r t p.replay → Path p m live i r (i+1) t p.replay
  | last {i r t} :
    Visit p m (live i) r t p.passed → p.back t m = exit p.rest (advance t) m →
    Path p m live i r (i+1) (advance t) p.rest
  | next {i r t j final pc} :
    Visit p m (live i) r t p.passed → p.back t m = exit p.header (advance t) m →
    Path p m live (i+1) (advance t) j final pc → Path p m live i r j final pc

def Completed (p : Plan) (m : Memory) (base limit : Word) (n j : Nat) (out : Regs) (pc : Nat) :=
  Part (data m base) 0 (j*128) (out 10) (out 9) ∧ j ≤ n/128 ∧
  ((pc = p.rest ∧ j = n/128 ∧ Ready base limit n j m out ∧
      FitsBelow (data m base) 0 (j*128) limit) ∨
   (pc = p.replay ∧ out 15 = addr base ((j-1)*128) ∧
      out 14 = 0xfffffffe00000000 - BitVec.ofNat 64 ((j-1)*128) ∧ low (out 8) = limit ∧ FitsBelow (data m base) 0 ((j-1)*128) limit ∧
      ∃ k, (j-1)*128 ≤ k ∧ k < j*128 ∧ ¬ data m base k < limit))

theorem loop {p : Plan} (rules : Equations p)
    {base limit n i m r} (ok : Ready base limit n i m r)
    (fit : Fits base (low (r 2))) (more : i < n/128)
    (prev : FitsBelow (data m base) 0 (i*128) limit) (live : Nat → Values) :
    ∃ j out pc, Path p m live i r j out pc ∧ Completed p m base limit n j out pc := by
  obtain ⟨t,visit,save,found⟩ := block rules ok fit more (live i)
  rw [(narrow found).2] at visit
  by_cases good : t 9 < limit
  · rw [ite_eq_left good] at visit
    have all := (iff_all found _).mp good
    have next := move ok more save found
    have eq : low (advance t 12) = low (t 13) ↔ i+1 = n/128 := by
      have index := next.index
      have total : (low (t 13)).toNat = n/128 := next.total
      have count := ok.count
      rw [low_nat] at count
      rw [← BitVec.toNat_inj,low_nat,index,total]
      omega
    by_cases finish : i+1 = n/128
    · have back := rules.edge t m
      rw [ite_eq_left (eq.mpr finish)] at back
      exact ⟨_,_,_,.last visit back,found,more,.inl ⟨rfl,finish,next,all⟩⟩
    · have back := rules.edge t m
      rw [ite_eq_right (mt eq.mp finish)] at back
      have fits : Fits base (low (advance t 2)) := by
        unfold Fits at *
        rw [next.count,←ok.count]
        exact fit
      obtain ⟨j,out,pc,path,complete⟩ := loop rules next fits (by omega) all live
      exact ⟨_,_,_,.next visit back path,complete⟩
  · rw [ite_eq_right good] at visit
    obtain ⟨k,h,e⟩ := found.top
    rw [Nat.zero_add] at e
    have hit : ¬ data m base k < limit := by rw [←e]; exact good
    have late : ¬ k < i*128 := by
      intro lt
      have earlier := prev k lt
      rw [Nat.zero_add] at earlier
      exact hit earlier
    exact ⟨_,_,_,.retry visit,found,more,.inr ⟨rfl,
      (save 15 (by decide) (by decide) (by decide)).trans ok.current,
      (save 14 (by decide) (by decide) (by decide)).trans ok.bias,
      (congrArg low (save 8 (by decide) (by decide) (by decide))).trans ok.limitOK,
      prev,k,by omega,h,hit⟩⟩
termination_by n/128-i
decreasing_by omega

theorem validate {p : Plan} (rules : Equations p) (r : Regs) (m : Memory)
    (fit : Fits (r 0) (low (r 2))) (large : 128 ≤ (low (r 2)).toNat)
    (live : Nat → Values) :
    p.start r m = exit p.header (initial r) m ∧
    ∃ j out pc, Path p m live 0 (initial r) j out pc ∧
      Completed p m (r 0) (low (r 8)) (low (r 2)).toNat j out pc := by
  refine ⟨rules.entry _ _,loop rules (init r m) fit (by omega) ?_ live⟩
  intro i h
  omega

end Batch
