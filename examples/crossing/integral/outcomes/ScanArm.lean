namespace Prefix
open Arm (Q)

structure Ready (a : Input) : Prop where
  valid : Laser.Edit.valid Direct.trial.toProfile a.views
  shape : Prefix.shape a.views

variable {a : Input}
theorem lengths (ctx : Ready a) :
    (a.views 1).len = 4*(a.views 0).len ∧ (a.views 2).len = 4*(a.views 0).len ∧
    4*(a.views 0).len < 4294967296 := by
  have h := ctx.shape
  have h' : (a.views 1).len < 4294967296 := (ctx.valid.2.1 1 (by decide)).1
  unfold shape at h
  omega

-- The partial result cannot change either shared view, even when they overlap.
theorem outside (a : Input) (n p : Nat)
    (hp : p < (a.views 2).base ∨ (a.views 2).base + 4*n ≤ p) :
    output a n p = a.heap p := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [output]
    simp only [Arm.save,write,addr]
    have ne (k : Nat) (hk : k < 4) : p ≠ (a.views 2).base + 4*n + k := by omega
    have ne0 : p ≠ (a.views 2).base + 4*n := ne 0 (by decide)
    simp only [ne 3 (by decide), ne 2 (by decide), ne 1 (by decide), ne0, ite_false]
    exact ih (by omega)

theorem shared (ctx : Ready a) (n j i : Nat) (hn : n ≤ (a.views 0).len)
    (hj : j < 2) (hi : i < (a.views j).len) :
    output a n ((a.views j).base+i) = a.heap ((a.views j).base+i) := by
  have d : (a.views j).len = 0 ∨ (a.views 2).len = 0 ∨
    (a.views j).base + (a.views j).len ≤ (a.views 2).base ∨
    (a.views 2).base + (a.views 2).len ≤ (a.views j).base :=
    ctx.valid.2.2 j (by change j < 3; omega) (by change j ≠ 2; omega)
  have := lengths ctx
  exact outside _ _ _ (by omega)

theorem previous (ctx : Ready a) (n i : Nat) (hn : n ≤ (a.views 0).len)
    (hi : i < (a.views 0).len) :
    Arm.fetch (output a n) (addr a 1 i) = prev a i := by
  have := lengths ctx
  simp only [prev,Arm.fetch,addr,Nat.add_assoc]
  rw [shared ctx n 1 _ hn (by decide) (by omega), shared ctx n 1 _ hn (by decide) (by omega),
      shared ctx n 1 _ hn (by decide) (by omega), shared ctx n 1 _ hn (by decide) (by omega)]

def loaded (a : Input) (i : Nat) : Q :=
  ⟨pixel a i, pixel a (i+1),pixel a (i+2),pixel a (i+3)⟩

theorem getFour (ctx : Ready a) (i : Nat) (hi : i+4 ≤ (a.views 0).len) :
    Arm.fetch (output a i) ((a.views 0).base+i) = loaded a i := by
  simp only [loaded,Arm.fetch,pixel,Nat.add_assoc]
  have hi' : i ≤ (a.views 0).len := by omega
  rw [shared ctx i 0 _ hi' (by decide) (by omega), shared ctx i 0 _ hi' (by decide) (by omega),
      shared ctx i 0 _ hi' (by decide) (by omega), shared ctx i 0 _ hi' (by decide) (by omega)]

theorem shift (a : Input) (j i k : Nat) :
    addr a j i + 4*k = addr a j (i+k) := by unfold addr; omega

theorem add_assoc (p q r : Q) : add (add p q) r = add p (add q r) := by
  simp [add,BitVec.add_assoc]
theorem add_comm (p q : Q) : add p q = add q p := by simp [add,BitVec.add_comm]
theorem plus (p q : Q) (upper : Bool) :
    Arm.combine p q 16 upper true = add p (partialSum q upper) := by
  simp [Arm.combine,partialSum,Arm.pack,Arm.Q.get,add,zeros]

theorem combinePrev (p q r : Q) (upper : Bool) :
    Arm.modular (Arm.combine p q 16 upper true) r 32 false =
    add p (add r (partialSum q upper)) := by
  change add (Arm.combine _ _ _ _ _) _ = _
  rw [plus,add_assoc,add_comm (partialSum _ _)]

structure At (a : Input) (i : Nat) (s : Arm.State) : Prop where
  row : s.regs 0 = .ptr 0 i
  above : s.regs 1 = .ptr 1 (4*i)
  dst : s.regs 2 = .ptr 2 (4*i)
  prefixSum : s.q 0 = carry a i
  heap : s.heap = output a i

def code : Arm.Code := ⟨ops,2,0⟩

def groupPC (n : Nat) := if n = 0 then 27 else 7
def tailPC (n : Nat) := if n = 0 then 38 else 28

-- The writeback and arithmetic proof is independent of the loop counter.
theorem batch (ctx : Ready a) (i n rem : Nat) (s : Arm.State) (ok : At a i s)
    (z : s.q 1 = zeros) (hn : s.regs 4 = .num (n+1)) (hr : s.regs 3 = .num rem)
    (hi : i+4 ≤ (a.views 0).len) :
    ∃ t, At a (i+4) t ∧ t.q 1 = zeros ∧ t.regs 4 = .num n ∧ t.regs 3 = .num rem ∧
    ∀ fuel, Arm.run code a.views (fuel+20) 7 s = Arm.run code a.views fuel (groupPC n) t := by
  have lens := lengths ctx
  let p := loaded a i
  let s1 := (s.put 2 p).set 0 (.ptr 0 (i+4))
  let s2 := ((s1.put 16 (prev a i)).put 17 (prev a (i+1))).set 1 (.ptr 1 (4*i+8))
  let s3 := ((s2.put 18 (prev a (i+2))).put 19 (prev a (i+3))).set 1 (.ptr 1 (4*i+16))
  let s4 := s3.put 3 (Arm.window zeros p 12)
  let s5 := s4.put 4 (low p)
  let s6 := s5.put 5 (Arm.combine p (s4.q 3) 8 true false)
  let s7 := s6.put 5 (high p)
  let s8 := s7.put 16 (Arm.combine (prev a i) (low p) 16 false true)
  let s9 := s8.put 17 (Arm.combine (prev a (i+1)) (low p) 16 true true)
  let s10 := s9.put 18 (Arm.combine (prev a (i+2)) (high p) 16 false true)
  let s11 := s10.put 19 (Arm.combine (prev a (i+3)) (high p) 16 true true)
  let put := fun (t : Arm.State) r j => t.put r (add (prev a j) (carry a (j+1)))
  let s12 := put s11 16 i
  let s13 := put s12 17 (i+1)
  let s14 := put s13 18 (i+2)
  let s15 := put s14 19 (i+3)
  let s16 := s15.put 0 (carry a (i+4))
  let s17 := {s16.set 2 (.ptr 2 (4*i+8)) with heap := output a (i+2)}
  let s18 := {s17.set 2 (.ptr 2 (4*i+16)) with heap := output a (i+4)}
  let s19 := {s18.set 4 (.num n) with zero := some (n == 0)}
  refine ⟨s19,⟨rfl,?_,?_,rfl,rfl⟩,z,rfl,hr,?_⟩
  · rw [show 4*(i+4) = 4*i+16 by omega]; rfl
  · rw [show 4*(i+4) = 4*i+16 by omega]; rfl
  intro fuel
  have h1 : 4*i+8 ≤ (a.views 1).len := by omega
  have h2 : 4*i+8+8 ≤ (a.views 1).len := by omega
  have h3 : 4*i+8 ≤ (a.views 2).len := by omega
  have h4 : 4*i+8+8 ≤ (a.views 2).len := by omega
  have u : i ≤ (a.views 0).len := by omega
  have read (j : Nat) (h : j < (a.views 0).len) := previous ctx i j u h
  rw [tick (.transfer true 2 0 true) rfl (by decide) (q:=8) (t:=s1) (by
        simp [Arm.step,Arm.access,Arm.move,code,ok.row,ok.heap,hi,getFour ctx i hi,s1,p])]
  have r1 : s1.regs 1 = .ptr 1 (4*i) := ok.above
  have m1 : s1.heap = output a i := ok.heap
  have e1 : addr a 1 i + 4 = addr a 1 (i+1) := shift a 1 i 1
  have e2 : (a.views 1).base+(4*i+8) = addr a 1 (i+2) := by unfold addr; omega
  have e3 : addr a 1 (i+2) + 4 = addr a 1 (i+3) := shift a 1 (i+2) 1
  rw [tick (.pair true 16 17 1) rfl (by decide) (q:=9) (t:=s2) (by
        simp [Arm.step,Arm.access,Arm.move,r1,m1,h1,s2]
        have e : (a.views 1).base+4*i = addr a 1 i := rfl
        rw [e,read i (by omega),e1,read (i+1) (by omega)])]
  have r2 : s2.regs 1 = .ptr 1 (4*i+8) := rfl
  have m2 : s2.heap = output a i := ok.heap
  rw [tick (.pair true 18 19 1) rfl (by decide) (q:=10) (t:=s3) (by
        simp [Arm.step,Arm.access,Arm.move,r2,m2,h2,e2,e3,read (i+2) (by omega),
          read (i+3) (by omega),s3])]
  have v1 : s3.q 1 = zeros := z
  rw [tick (.window 3 1 2 12) rfl (by decide) (q:=11) (t:=s4)
        (by simp only [Arm.step,v1,s4];rfl),
      tick (.widen 4 2 3 8 false false) rfl (by decide) (q:=12) (t:=s5) rfl,
      tick (.widen 5 2 3 8 true false) rfl (by decide) (q:=13) (t:=s6) rfl,
      tick (.modular 5 5 4 16 false) rfl (by decide) (q:=14) (t:=s7) rfl,
      tick (.widen 16 16 4 16 false true) rfl (by decide) (q:=15) (t:=s8) rfl,
      tick (.widen 17 17 4 16 true true) rfl (by decide) (q:=16) (t:=s9) rfl,
      tick (.widen 18 18 5 16 false true) rfl (by decide) (q:=17) (t:=s10) rfl,
      tick (.widen 19 19 5 16 true true) rfl (by decide) (q:=18) (t:=s11) rfl]
  obtain ⟨h5,h6,h7,h8⟩ := partials p
  have sum0 : add (carry a i) (channels p.a) = carry a (i+1) := rfl
  have sum1 : add (carry a i) (push (channels p.a) p.b) = carry a (i+2) := by
    unfold push
    rw [← add_assoc]; rfl
  have sum2 : add (carry a i) (push (push (channels p.a) p.b) p.c) = carry a (i+3) := by
    rw [push,← add_assoc,sum1]; rfl
  have sum3 : add (carry a i) (push (push (push (channels p.a) p.b) p.c) p.d) =
      carry a (i+4) := by rw [push,← add_assoc,sum2]; rfl
  have v0 : s11.q 16 = Arm.combine (prev a i) (low p) 16 false true := rfl
  have k0 : s11.q 0 = carry a i := ok.prefixSum
  rw [tick (.modular 16 16 0 32 false) rfl (by decide) (q:=19) (t:=s12) (by
        simp only [Arm.step,v0,k0,combinePrev,h5,sum0]; rfl)]
  have v1 : s12.q 17 = Arm.combine (prev a (i+1)) (low p) 16 true true := rfl
  have k1 : s12.q 0 = carry a i := ok.prefixSum
  rw [tick (.modular 17 17 0 32 false) rfl (by decide) (q:=20) (t:=s13) (by
        simp only [Arm.step,v1,k1,combinePrev,h6,sum1]; rfl)]
  have v2 : s13.q 18 = Arm.combine (prev a (i+2)) (high p) 16 false true := rfl
  have k2 : s13.q 0 = carry a i := ok.prefixSum
  rw [tick (.modular 18 18 0 32 false) rfl (by decide) (q:=21) (t:=s14) (by
        simp only [Arm.step,v2,k2,combinePrev,h7,sum2]; rfl)]
  have v3 : s14.q 19 = Arm.combine (prev a (i+3)) (high p) 16 true true := rfl
  have k3 : s14.q 0 = carry a i := ok.prefixSum
  rw [tick (.modular 19 19 0 32 false) rfl (by decide) (q:=22) (t:=s15) (by
        simp only [Arm.step,v3,k3,combinePrev,h8,sum3]; rfl)]
  have k4 : s15.q 0 = carry a i := ok.prefixSum
  have v5 : s15.q 5 = high p := rfl
  rw [tick (.widen 0 0 5 16 true true) rfl (by decide) (q:=23) (t:=s16) (by
        simp only [Arm.step,k4,v5,plus,h8,sum3];rfl)]
  have a2 : s16.regs 2 = .ptr 2 (4*i) := ok.dst
  have m : s16.heap = output a i := ok.heap
  have eq : (a.views 2).base+4*i+4 = addr a 2 (i+1) := shift a 2 i 1
  rw [tick (.pair false 16 17 2) rfl (by decide) (q:=24) (t:=s17) (by
        simp [Arm.step,Arm.access,Arm.move,code,a2,h3,m,eq,s17];rfl)]
  have a3 : s17.regs 2 = .ptr 2 (4*i+8) := rfl
  have eq2 : (a.views 2).base+(4*i+8) = addr a 2 (i+2) := by unfold addr;omega
  have eq3 : addr a 2 (i+2)+4 = addr a 2 (i+3) := shift a 2 (i+2) 1
  rw [tick (.pair false 18 19 2) rfl (by decide) (q:=25) (t:=s18) (by
        simp [Arm.step,Arm.access,Arm.move,code,a3,h4,eq2,eq3,s18];rfl),
      tick (.subs 4 4 1) rfl (by decide) (q:=26) (t:=s19) (by
        have r4 : s18.regs 4 = .num (n+1) := hn
        simp [Arm.step,Arm.Gpr.x,r4,s19]),
      tick (.ne 7) rfl (by decide) (q:=groupPC n) (t:=s19) (by
        have z' : s19.zero = some (n == 0) := rfl
        simp [Arm.step,z',groupPC])]

theorem single (ctx : Ready a) (i n : Nat) (s : Arm.State) (ok : At a i s)
    (hn : s.regs 3 = .num (n+1)) (hi : i < (a.views 0).len) :
    ∃ t, At a (i+1) t ∧ t.regs 3 = .num n ∧
    ∀ fuel, Arm.run code a.views (fuel+10) 28 s = Arm.run code a.views fuel (tailPC n) t := by
  have lens := lengths ctx
  let x := pixel a i
  let s1 := (s.set 5 (.num x.toNat)).set 0 (.ptr 0 (i+1))
  let v : Q := ⟨x,0,(s.q 1).c,(s.q 1).d⟩
  let s2 := s1.put 1 v
  let s3 := (s2.put 4 (prev a i)).set 1 (.ptr 1 (4*i+4))
  let s4 := s3.put 2 zeros
  let s5 := s4.put 2 (Arm.combine v zeros 8 false false)
  let s6 := s5.put 0 (carry a (i+1))
  let s7 := s6.put 4 (add (prev a i) (carry a (i+1)))
  let s8 := {s7.set 2 (.ptr 2 (4*i+4)) with heap := output a (i+1)}
  let s9 := {s8.set 3 (.num n) with zero := some (n == 0)}
  refine ⟨s9,⟨rfl,?_,?_,rfl,rfl⟩,rfl,?_⟩
  · rw [show 4*(i+1)=4*i+4 by omega]; rfl
  · rw [show 4*(i+1)=4*i+4 by omega]; rfl
  intro fuel
  have u : i ≤ (a.views 0).len := by omega
  have h1 : 4*i+4 ≤ (a.views 1).len := by omega
  have h2 : 4*i+4 ≤ (a.views 2).len := by omega
  have r1 : s1.regs 5 = .num x.toNat := rfl
  have r2 : s2.regs 1 = .ptr 1 (4*i) := ok.above
  have m : s2.heap = output a i := ok.heap
  have e : (a.views 1).base+4*i = addr a 1 i := rfl
  rw [tick (.load 5 0) rfl (by decide) (q:=29) (t:=s1) (by
        simp [Arm.step,ok.row,hi,ok.heap,shared ctx i 0 i u (by decide) hi,s1,x,pixel]),
      tick (.insert 1 5) rfl (by decide) (q:=30) (t:=s2) (by
        have b : x.toNat / limit = 0 := Nat.div_eq_of_lt x.isLt
        simp [Arm.step,r1,Arm.Gpr.x,b,word,s2];rfl),
      tick (.transfer true 4 1 true) rfl (by decide) (q:=31) (t:=s3) (by
        simp [Arm.step,Arm.access,Arm.move,r2,h1,m,e,previous ctx i i u hi,s3]),
      tick (.clear 2) rfl (by decide) (q:=32) (t:=s4) rfl,
      tick (.widen 2 1 2 8 false false) rfl (by decide) (q:=33) (t:=s5) rfl]
  have k : s5.q 0 = carry a i := ok.prefixSum
  have w : partialSum (s5.q 2) false = channels x := lastPixel x (s.q 1)
  have r : s7.regs 2 = .ptr 2 (4*i) := ok.dst
  have mem : s7.heap = output a i := ok.heap
  rw [tick (.widen 0 0 2 16 false true) rfl (by decide) (q:=34) (t:=s6) (by
        simp only [Arm.step,k,plus,w];rfl),
      tick (.modular 4 4 0 32 false) rfl (by decide) (q:=35) (t:=s7) rfl,
      tick (.transfer false 4 2 true) rfl (by decide) (q:=36) (t:=s8) (by
        simp [Arm.step,Arm.access,Arm.move,r,mem,h2,code,s8];rfl),
      tick (.subs 3 3 1) rfl (by decide) (q:=37) (t:=s9) (by
        have c : s8.regs 3 = .num (n+1) := hn
        simp [Arm.step,Arm.Gpr.x,c,s9]),
      tick (.ne 28) rfl (by decide) (q:=tailPC n) (t:=s9) (by
        have z : s9.zero = some (n == 0) := rfl
        simp [Arm.step,z,tailPC])]

def finish (a : Input) : Answer := ⟨1,output a (a.views 0).len⟩

def tailRel (a : Input) (n i : Nat) (s : Arm.State) :=
  At a i s ∧ s.regs 3 = .num n ∧ i+n = (a.views 0).len
def complete (a : Input) (p : Nat) (s : Arm.State) :=
  ∃ fuel, Arm.run code a.views fuel p s = some (finish a)
def tailDone (a : Input) (i : Nat) := complete a (tailPC ((a.views 0).len-i))

theorem tailLoop (ctx : Ready a) : ∀ n i s, tailRel a n i s → tailDone a i s := by
  apply simulate
  · rintro i s ⟨st,_,h⟩
    unfold tailDone complete
    rw [show (a.views 0).len-i = 0 by omega]
    refine ⟨2,?_⟩
    change some (Answer.mk 1 s.heap) = _
    rw [st.heap,finish,show (a.views 0).len = i by omega]
  · rintro n i s ⟨st,hn,h⟩
    obtain ⟨t,ok,r,run⟩ := single ctx i n s st hn (by omega)
    refine ⟨i+1,t,⟨ok,r,by omega⟩,?_⟩
    unfold tailDone complete
    rw [show (a.views 0).len-(i+1) = n by omega,show (a.views 0).len-i = n+1 by omega]
    rintro ⟨fuel,hf⟩
    exact ⟨fuel+10,(run fuel).trans hf⟩

def groupRel (a : Input) (rem n i : Nat) (s : Arm.State) :=
  At a i s ∧ s.q 1 = zeros ∧ s.regs 4 = .num n ∧ s.regs 3 = .num rem ∧
    i+4*n+rem = (a.views 0).len
def groupDone (a : Input) (i : Nat) := complete a (groupPC (((a.views 0).len-i)/4))

theorem groupLoop (ctx : Ready a) (rem : Nat) (hr : rem < 4) :
    ∀ n i s, groupRel a rem n i s → groupDone a i s := by
  apply simulate
  · rintro i s ⟨st,_,_,r,h⟩
    have ht := tailLoop ctx rem i s ⟨st,r,by omega⟩
    unfold tailDone complete at ht
    rw [show (a.views 0).len-i = rem by omega] at ht
    obtain ⟨fuel,hf⟩ := ht
    unfold groupDone complete
    rw [show ((a.views 0).len-i)/4 = 0 by omega]
    refine ⟨fuel+1,?_⟩
    rw [tick (.zero 3 38) rfl (by decide) (q:=tailPC rem) (t:=s) (by
        simp [Arm.step,Arm.Gpr.x,r,tailPC,groupPC])]
    exact hf
  · rintro n i s ⟨st,z,k,r,h⟩
    obtain ⟨t,ok,z',k',r',run⟩ := batch ctx i n rem s st z k r (by omega)
    refine ⟨i+4,t,⟨ok,z',k',r',by omega⟩,?_⟩
    unfold groupDone complete
    rw [show ((a.views 0).len-(i+4))/4 = n by omega,show ((a.views 0).len-i)/4 = n+1 by omega]
    rintro ⟨fuel,hf⟩
    exact ⟨fuel+20,(run fuel).trans hf⟩

theorem machine (ctx : Ready a) (q : Nat → Q) :
    complete a 0 (Arm.start Direct.trial.entry a q) := by
  let n := (a.views 0).len
  let s := Arm.start Direct.trial.entry a q
  let s1 := s.put 0 zeros
  let s2 := s1.put 1 zeros
  let s3 := s2.set 3 (.num n)
  let s4 := s3.set 5 (.num 3)
  let s5 := s4.set 3 (.num (n%4))
  let s6 := s5.set 4 (.num (n/4))
  have h := groupLoop ctx (n%4) (by omega) (n/4) 0 s6
    ⟨⟨rfl,rfl,rfl,rfl,rfl⟩,rfl,rfl,rfl,by unfold n;omega⟩
  obtain ⟨fuel,hf⟩ := h
  refine ⟨fuel+7,?_⟩
  have eq : n &&& 3 = n % 4 := Nat.and_two_pow_sub_one_eq_mod n 2
  have k : s4.regs 3 = .num n := rfl
  have v : s4.regs 5 = .num 3 := rfl
  have r : s6.regs 4 = .num (n/4) := rfl
  rw [tick (.clear 0) rfl (by decide) (q:=1) (t:=s1) rfl,
      tick (.clear 1) rfl (by decide) (q:=2) (t:=s2) rfl,
      tick (.narrow 3 3) rfl (by decide) (q:=3) (t:=s3) (by
        have arg : s2.regs 3 = .partialW (n/1) := rfl
        simp [Arm.step,Arm.Gpr.w,arg,s3]),
      tick (.mov 5 3) rfl (by decide) (q:=4) (t:=s4) rfl,
      tick (.mask 3 3 5) rfl (by decide) (q:=5) (t:=s5) (by
        simp [Arm.step,k,v,Arm.Gpr.x,eq,s5]),
      tick (.narrow 4 4) rfl (by decide) (q:=6) (t:=s6) rfl,
      tick (.zero 4 27) rfl (by decide) (q:=groupPC (n/4)) (t:=s6) (by
        simp [Arm.step,r,Arm.Gpr.x,groupPC])]
  exact hf
#print axioms machine
end Prefix
