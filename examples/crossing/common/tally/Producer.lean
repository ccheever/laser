-- @ref LLP 0049.017.014#carrying-a-vector-result
import Short

namespace Producer
open Route Lap Envelope Lanes

-- Three continuations for the wide path. Each exit is a real program
-- counter. A rejected block must take its ordered replay path.
structure Engine where
  groups : Batch.Plan
  rest : Remainder.Plan
  retry : Search.Plan

structure Rules (p : Engine) : Prop where
  group : Batch.Equations p.groups
  suffix : Remainder.Equations p.rest
  scan : Search.Equations p.retry

inductive Wide (p : Engine) (m : Memory) (v : Nat → Values) :
    Regs → Regs → Nat → Prop
  | suffix {r j t out pc} :
    p.groups.start r m = Batch.exit p.groups.header (Batch.initial r) m →
    Batch.Path p.groups m v 0 (Batch.initial r) j t p.groups.rest →
    Remainder.Trace p.rest m t out pc → Wide p m v r out pc
  | reject {r j t out} :
    p.groups.start r m = Batch.exit p.groups.header (Batch.initial r) m →
    Batch.Path p.groups m v 0 (Batch.initial r) j t p.groups.replay →
    p.retry.init t m = Batch.exit p.retry.header (change t 16 0) m →
    Search.Hits p.retry m (r 0) (low (r 2)) (change t 16 0) out → Wide p m v r out p.retry.bad

def Success (d : Words) (n : Nat) (limit : Word) (t : Regs) :=
  Part d 0 n (t 10) (t 9) ∧ t 9 < limit

def Answer (p : Engine) (r : Regs) (m : Memory) (t : Regs) (pc : Nat) :=
  let d := data m (r 0)
  let n := (low (r 2)).toNat
  let limit := low (r 8)
  (pc = p.rest.success ∧ Success d n limit t) ∨
  (pc = p.rest.failure ∧ Short.Failure d n limit (t 13)) ∨
  (pc = p.retry.bad ∧ Short.Failure d n limit (t 16-t 14))

theorem wide {p : Engine} (rules : Rules p) (r : Regs) (m : Memory)
    (fit : Fits (r 0) (low (r 2))) (large : 128 ≤ (low (r 2)).toNat)
    (live : Nat → Values) : ∃ t pc, Wide p m live r t pc ∧ Answer p r m t pc := by
  obtain ⟨start,j,t,pc,path,_,le,finish⟩ := Batch.validate rules.group r m fit large live
  rcases finish with ⟨e,index,ok,all⟩ | ⟨e,ptr,bias,bound,early,k,left,right,bad⟩
  · subst pc
    have fits : Fits (t 0) (low (t 2)) := by
      unfold Fits
      rw [ok.baseOK,ok.count]
      exact fit
    have prefixOK := ok.prefixOK
    rw [index] at all prefixOK
    have len := ok.count
    have pos : 0 < (low (t 2)).toNat := by omega
    obtain ⟨out,exit,suffix,result⟩ := Remainder.complete rules.suffix t m fits pos
      (by rw [ok.baseOK,len];exact prefixOK)
      (by rw [ok.baseOK,len,ok.limitOK];exact all)
    refine ⟨_,_,.suffix start path suffix,?_⟩
    unfold Remainder.Answer at result
    rw [ok.baseOK,len,ok.limitOK] at result
    rcases result with pass | ⟨gone,tag,h,valid,failure⟩
    · exact .inl pass
    · exact .inr (.inl ⟨gone,_,h,valid,failure,by simpa using tag⟩)
  · subst pc
    let off := (j-1)*128
    have step : k < off+128 := by unfold off; omega
    obtain ⟨out,hit,same,atMost,good,failed⟩ := Search.find rules.scan (change t 16 0) m _ _ _
      off k fit (by omega) ptr bound left step early bad
    refine ⟨_,_,.reject start path (rules.scan.enter t m) hit,
      .inr (.inr ⟨rfl,_,by omega,good,failed,?_⟩)⟩
    change out 14 = t 14 at same
    rw [same,bias,BitVec.ofNat_add]
    simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq]
    change out 16 - (0xfffffffe00000000 - BitVec.ofNat 64 off) =
      0x200000000 + (BitVec.ofNat 64 off + out 16)
    rw [BitVec.sub_eq_add_neg,BitVec.sub_eq_add_neg,BitVec.neg_add,BitVec.sub_eq_add_neg,BitVec.neg_neg]
    rw [BitVec.add_comm (out 16),BitVec.add_assoc]
    rfl
end Producer

namespace Producer
open Route Lap Envelope Lanes

-- Preflight keeps the two speculative reads separate. A bad first key
-- returns before the second read. Width checks precede both loads.
structure Site where
  fast : Engine
  tiny : Short.Plan
  splitPC : Nat
  smallPC : Nat
  checkPC : Nat
  zeroPC : Nat
  onePC : Nat
  suffixPC : Nat
  groupsPC : Nat
  enter : Batch.Cut
  probe : Batch.Cut

def split (r : Regs) := change r 8 (low (r 1-r 2))
def first (r : Regs) (m : Memory) := change r 9 (low (m (r 0+0)))
def pair (r : Regs) (m : Memory) := change (first r m) 9 (low (m (r 0+4)))
def seed (r : Regs) (m : Memory) := change (change (pair r m) 9 0) 10 0xffffffff

def initial (p : Site) (r : Regs) (m : Memory) :=
  if low (r 1) < low (r 2) then Batch.exit p.splitPC (split r) m
  else if 63 < low (r 2) then Batch.exit p.checkPC (split r) m
  else Batch.exit p.smallPC (split r) m

def precheck (p : Site) (r : Regs) (m : Memory) :=
  let log : Log := ⟨m,[.read (r 0+4),.read (r 0+0)]⟩
  if low (first r m 9) < low (r 8) then
    if low (pair r m 9) < low (r 8) then
      if low (r 2) < 128 then Search.edge p.suffixPC (seed r m) log
      else Search.edge p.groupsPC (pair r m) log
    else Search.edge p.onePC (pair r m) log
  else Search.edge p.zeroPC (first r m) ⟨m,[.read (r 0+0)]⟩

structure Checked (p : Site) : Prop where
  block : Rules p.fast
  short : Short.Equations p.tiny
  cut : ∀ r m, p.enter r m = initial p r m
  leading : ∀ r m, p.probe r m = precheck p r m

-- Each successful path has to reach the corresponding output location.
-- The two paths yield different facts about extrema.
def Leading (r : Regs) :=
  Within (r 0) (low (r 2)) (r 0+0) ∧ Within (r 0) (low (r 2)) (r 0+4)

def Strong (p : Site) (r : Regs) (m : Memory) (v : Nat → Values) (t : Regs) :=
  p.enter r m = Batch.exit p.checkPC (split r) m ∧ Leading r ∧
  let x := split r
  let log : Log := ⟨m,[.read (x 0+4),.read (x 0+0)]⟩
  ((p.probe x m = Search.edge p.groupsPC (pair x m) log ∧
       Wide p.fast m v (pair x m) t p.fast.rest.success) ∨
   (p.probe x m = Search.edge p.suffixPC (seed x m) log ∧
       Remainder.Trace p.fast.rest m (seed x m) t p.fast.rest.success))

def Weak (p : Site) (r : Regs) (m : Memory) (t : Regs) :=
  p.enter r m = Batch.exit p.smallPC (split r) m ∧
  Short.Trace p.tiny m (split r) t p.tiny.pass

def All (r : Regs) (m : Memory) :=
  FitsBelow (data m (r 0)) 0 (low (r 2)).toNat (low (r 1-r 2))

theorem exclude {d n limit} (ok : FitsBelow d 0 n limit) :
    ¬ Short.FirstBad d n limit := by
  rintro ⟨j,lt,_,bad⟩
  have val := ok j lt
  rw [Nat.zero_add] at val
  exact bad val

def Accepted (p : Site) (r : Regs) (m : Memory) (v : Nat → Values) (t : Regs) :=
  (low (r 2) ≤ 63 ∧ Weak p r m t ∧ All r m) ∨
  (63 < low (r 2) ∧ Strong p r m v t ∧
   Success (data m (r 0)) (low (r 2)).toNat (low (r 1-r 2)) t)

inductive Reason where
  | short | zero | one | suffix | replay

def code (kind : Reason) (t : Regs) : Word :=
  match kind with
  | .short => t 10
  | .zero => 0x200000000
  | .one => 0x200000001
  | .suffix => t 13
  | .replay => t 16 - t 14

def Rejected (p : Site) (r : Regs) (m : Memory) (v : Nat → Values) (t : Regs) (kind : Reason) :=
  let x := split r
  let log : Log := ⟨m,[.read (x 0+4),.read (x 0+0)]⟩
  let checks := p.enter r m = Batch.exit p.checkPC x m ∧ Leading r
  let group := p.probe x m = Search.edge p.groupsPC (pair x m) log
  match kind with
  | .short => p.enter r m = Batch.exit p.smallPC x m ∧ Short.Trace p.tiny m x t p.tiny.fail
  | .zero => checks ∧ p.probe x m = Search.edge p.zeroPC t ⟨m,[.read (x 0+0)]⟩
  | .one => checks ∧ p.probe x m = Search.edge p.onePC t log
  | .suffix => checks ∧
      ((p.probe x m = Search.edge p.suffixPC (seed x m) log ∧
        Remainder.Trace p.fast.rest m (seed x m) t p.fast.rest.failure) ∨
       (group ∧ Wide p.fast m v (pair x m) t p.fast.rest.failure))
  | .replay => checks ∧ group ∧ Wide p.fast m v (pair x m) t p.fast.retry.bad

def Bad (r : Regs) (m : Memory) (word : Word) :=
  Short.Failure (data m (r 0)) (low (r 2)).toNat (low (r 1-r 2)) word

-- No validity assumption. Successful outcomes provide the fact.
-- Rejection must reach an error cut and have a bad element.
theorem verify {p : Site} (proof : Checked p) (r : Regs) (m : Memory)
    (fit : Fits (r 0) (low (r 2))) (cut : ¬low (r 1) < low (r 2))
    (live : Nat → Values) :
    ∃ t, Accepted p r m live t ∨ (∃ kind, Rejected p r m live t kind ∧ Bad r m (code kind t)) := by
  have entry := proof.cut r m
  rw [initial,ite_eq_right cut] at entry
  have limit : low (split r 8) = low (r 1-r 2) := Calls.low_low _
  by_cases large : 63 < low (r 2)
  · rw [ite_eq_left large] at entry
    have le : 63 < (low (r 2)).toNat := large
    have inside : Leading r := by
      exact ⟨natural (i:=0) fit (by omega),natural (i:=1) fit (by omega)⟩
    have zero : low (first (split r) m 9) = data m (r 0) 0 := by
      change low (low (m (r 0+0))) = _
      simp [Calls.low_low,data,addr]
    have one : low (pair (split r) m 9) = data m (r 0) 1 := Calls.low_low _
    have lead := proof.leading (split r) m
    unfold precheck at lead
    dsimp only at lead
    rw [zero,one,limit] at lead
    by_cases v0 : data m (r 0) 0 < low (r 1-r 2)
    case neg =>
      rw [ite_eq_right v0] at lead
      exact ⟨_,.inr ⟨.zero,⟨⟨entry,inside⟩,lead⟩,0,by omega,by intro j h;omega,v0,rfl⟩⟩
    rw [ite_eq_left v0] at lead
    by_cases v1 : data m (r 0) 1 < low (r 1-r 2)
    case neg =>
      rw [ite_eq_right v1] at lead
      have early : FitsBelow (data m (r 0)) 0 1 (low (r 1-r 2)) := by
        intro j h
        rw [show j=0 by omega]
        exact v0
      exact ⟨_,.inr ⟨.one,⟨⟨entry,inside⟩,lead⟩,1,by omega,early,v1,rfl⟩⟩
    rw [ite_eq_left v1] at lead
    by_cases sparse : low (split r 2) < 128
    · rw [ite_eq_left sparse] at lead
      let s := seed (split r) m
      have short : (low (s 2)).toNat < 128 := sparse
      have none : (low (s 2)).toNat/128*128 = 0 := by omega
      obtain ⟨out,pc,trace,answer⟩ := Remainder.complete proof.block.suffix s m fit
        (show 0 < (low (r 2)).toNat by omega) (by rw [none];exact .start)
        (by rw [none];intro j h;omega)
      change (pc = _ ∧ Success (data m (r 0)) (low (r 2)).toNat (low (split r 8)) out) ∨
        (pc = _ ∧ out 13 = 0x200000000 + out 12 ∧ (out 12).toNat < (low (r 2)).toNat ∧
          FitsBelow (data m (r 0)) 0 (out 12).toNat (low (split r 8)) ∧
          ¬data m (r 0) (out 12).toNat < low (split r 8)) at answer
      rw [limit] at answer
      rcases answer with ⟨e,ok⟩|⟨e,tag,lt,v,b⟩
      · subst pc
        exact ⟨out,.inl (.inr ⟨large,⟨entry,inside,.inr ⟨lead,trace⟩⟩,ok⟩)⟩
      · subst pc
        exact ⟨out,.inr ⟨.suffix,⟨⟨entry,inside⟩,.inl ⟨lead,trace⟩⟩,_,lt,v,b,by simpa [code] using tag⟩⟩
    · rw [ite_eq_right sparse] at lead
      have count : 128 ≤ (low (r 2)).toNat := Nat.le_of_not_lt sparse
      obtain ⟨out,pc,trace,answer⟩ := wide proof.block (pair (split r) m) m fit count live
      unfold Answer at answer
      dsimp only at answer
      have bound : low (pair (split r) m 8) = low (r 1-r 2) := limit
      rw [bound] at answer
      rcases answer with ⟨e,ok⟩|⟨e,bad⟩|⟨e,bad⟩
      · subst pc
        exact ⟨out,.inl (.inr ⟨large,⟨entry,inside,.inl ⟨lead,trace⟩⟩,ok⟩)⟩
      · subst pc
        exact ⟨out,.inr ⟨.suffix,⟨⟨entry,inside⟩,.inr ⟨lead,trace⟩⟩,bad⟩⟩
      · subst pc
        exact ⟨out,.inr ⟨.replay,⟨⟨entry,inside⟩,lead,trace⟩,bad⟩⟩
  · rw [ite_eq_right large] at entry
    obtain ⟨out,pc,trace,answer⟩ := Short.complete proof.short (split r) m fit
    rw [limit] at answer
    rcases answer with ⟨e,valid⟩|⟨atBad,bad⟩
    · subst pc
      exact ⟨out,.inl (.inl ⟨Nat.le_of_not_lt large,⟨entry,trace⟩,valid⟩)⟩
    · subst pc
      exact ⟨out,.inr ⟨.short,⟨entry,trace⟩,bad⟩⟩

theorem authorized {p r m v t} (h : Accepted p r m v t) : All r m := by
  rcases h with ⟨_,_,a⟩|⟨_,_,part,bound⟩
  · exact a
  · exact (iff_all part _).mp bound

end Producer
