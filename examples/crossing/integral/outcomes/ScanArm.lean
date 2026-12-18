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

def pins := Arm.cleared Direct.trial 1
def ptr (j : Nat) := Arm.argument Direct.trial (.base j)
def count (d : Nat) := Arm.argument Direct.trial (.count 0 d)

def At (a : Input) (i : Nat) (s : Arm.State) : Prop :=
  s.regs (ptr 0) = .ptr 0 i ∧ s.regs (ptr 1) = .ptr 1 (4*i) ∧ s.regs (ptr 2) = .ptr 2 (4*i) ∧
  s.q pins.1 = carry a i ∧ s.heap = output a i

-- An entry zero need only survive if it was proposed as invariant.
def liveZero (s : Arm.State) : Prop := ∀ r, pins.2 = some r → s.q r = zeros

def groupPC (n : Nat) := if n = 0 then code.pc 2 else code.pc 1
def tailPC (n : Nat) := if n = 0 then code.pc 4 else code.pc 3

set_option linter.unusedSimpArgs false in
theorem batch (ctx : Ready a) (i n rem : Nat) (s : Arm.State) (ok : At a i s)
    (_z : liveZero s) (hn : s.regs (count 4) = .num (n+1)) (hr : s.regs (count 1) = .num rem)
    (hi : i+4 ≤ (a.views 0).len) :
    ∃ t, (At a (i+4) t ∧ liveZero t ∧ t.regs (count 4) = .num n ∧ t.regs (count 1) = .num rem) ∧
    ∀ fuel, Arm.run code a.views (fuel+code.span 1) (code.pc 1) s =
      Arm.run code a.views fuel (groupPC n) t := by
  have lens := lengths ctx
  have h1 : 4*i+8 ≤ (a.views 1).len := by omega
  have h2 : 4*i+8+8 ≤ (a.views 1).len := by omega
  have h3 : 4*i+8 ≤ (a.views 2).len := by omega
  have h4 : 4*i+8+8 ≤ (a.views 2).len := by omega
  apply Arm.block
  obtain ⟨row,above,dst,sum,mem⟩ := ok
  unfold groupPC At liveZero
  unfold liveZero at _z
  generalize reg : pins = pin at sum _z ⊢
  cbv at reg
  rw [←reg] at sum _z ⊢
  generalize h : code = body
  cbv at h
  rw [←h]
  simp at _z
  simp [ptr,count,Arm.argument,Direct.trial] at row above dst hn hr ⊢
  simp [Arm.Code.span,Arm.Code.pc,Arm.cuts,Arm.check,Arm.step,Arm.access,Arm.move,
    Arm.State.set,Arm.State.put,Arm.Gpr.x,Arm.Gpr.w,row,above,dst,sum,mem,_z,hn,hr,
    hi,h1,h2,h3,h4,zeros,show 4*(i+4)=4*i+16 by omega,getFour ctx i hi]
  have read (j : Nat) (h : j < (a.views 0).len) := previous ctx i j (by omega) h
  have loc (j : Nat) : (a.views j).base + 4*i = addr a j i := rfl
  have pair (j : Nat) : (a.views j).base+(4*i+8) = addr a j (i+2) := by unfold addr;omega
  have next (j k : Nat) : addr a j k + 4 = addr a j (k+1) := shift a j k 1
  have sums := partials (loaded a i)
  simp [low,high,zeros] at sums
  obtain ⟨p,q,r,t⟩ := sums
  simp only [loc,pair,next,read i (by omega),read (i+1) (by omega),
    read (i+2) (by omega),read (i+3) (by omega),combinePrev]
  have assoc (r : Q) (x : Word) : add (carry a i) (push r x) = push (add (carry a i) r) x := by
    unfold push;rw [add_assoc]
  simp only [plus,p,q,r,t,assoc]
  exact ⟨rfl,rfl⟩

set_option linter.unusedSimpArgs false in
theorem single (ctx : Ready a) (i n : Nat) (s : Arm.State) (ok : At a i s)
    (hn : s.regs (count 1) = .num (n+1)) (hi : i < (a.views 0).len) :
    ∃ t, (At a (i+1) t ∧ t.regs (count 1) = .num n) ∧
    ∀ fuel, Arm.run code a.views (fuel+code.span 3) (code.pc 3) s =
      Arm.run code a.views fuel (tailPC n) t := by
  have lens := lengths ctx
  have u : i ≤ (a.views 0).len := by omega
  have h1 : 4*i+4 ≤ (a.views 1).len := by omega
  have h2 : 4*i+4 ≤ (a.views 2).len := by omega
  have b : (pixel a i).toNat / limit = 0 := Nat.div_eq_of_lt (pixel a i).isLt
  have e : (a.views 1).base+4*i = addr a 1 i := rfl
  apply Arm.block
  obtain ⟨row,above,dst,sum,mem⟩ := ok
  unfold tailPC At
  simp [ptr,count,Arm.argument,Direct.trial] at row above dst hn ⊢
  generalize reg : pins = pin at sum ⊢
  cbv at reg
  rw [←reg] at sum ⊢
  generalize h : code = body
  cbv at h
  rw [←h]
  have pix : a.heap ((a.views 0).base+i) = pixel a i := rfl
  simp [Arm.Code.span,Arm.Code.pc,Arm.cuts,Arm.check,Arm.step,Arm.access,Arm.move,
    Arm.State.set,Arm.State.put,Arm.Gpr.x,Arm.Gpr.w,row,above,dst,sum,mem,hn,hi,h1,h2,
    show 4*(i+1)=4*i+4 by omega,shared ctx i 0 i u (by decide) hi,pix,e,previous ctx i i u hi,b,word]
  have tail (c d : Word) := lastPixel (pixel a i) ⟨0,0,c,d⟩
  simp [zeros] at tail
  simp only [plus,tail]
  exact ⟨rfl,rfl⟩
def finish (a : Input) : Answer := ⟨1,output a (a.views 0).len⟩

def tailRel (a : Input) (n i : Nat) (s : Arm.State) :=
  At a i s ∧ s.regs (count 1) = .num n ∧ i+n = (a.views 0).len
def complete (a : Input) (p : Nat) (s : Arm.State) :=
  ∃ fuel, Arm.run code a.views fuel p s = some (finish a)
def tailDone (a : Input) (i : Nat) := complete a (tailPC ((a.views 0).len-i))

set_option linter.unusedSimpArgs false in
theorem tailLoop (ctx : Ready a) : ∀ n i s, tailRel a n i s → tailDone a i s := by
  apply simulate
  · rintro i s ⟨st,_,h⟩
    unfold tailDone complete
    rw [show (a.views 0).len-i = 0 by omega]
    refine ⟨code.span 4,?_⟩
    have hm := st.2.2.2.2
    unfold tailPC
    generalize h : code = body
    cbv at h
    rw [←h]
    simp [Arm.run,Arm.step,Arm.Gpr.w,Arm.State.set,Arm.State.put,Arm.Code.span,Arm.Code.pc,Arm.cuts,finish,hm,
      show (a.views 0).len = i by omega]
  · rintro n i s ⟨st,hn,h⟩
    obtain ⟨t,⟨ok,r⟩,run⟩ := single ctx i n s st hn (by omega)
    refine ⟨i+1,t,⟨ok,r,by omega⟩,?_⟩
    unfold tailDone complete
    rw [show (a.views 0).len-(i+1) = n by omega,show (a.views 0).len-i = n+1 by omega]
    rintro ⟨fuel,hf⟩
    exact ⟨fuel+code.span 3,(run fuel).trans hf⟩

def groupRel (a : Input) (rem n i : Nat) (s : Arm.State) :=
  At a i s ∧ liveZero s ∧ s.regs (count 4) = .num n ∧ s.regs (count 1) = .num rem ∧
    i+4*n+rem = (a.views 0).len
def groupDone (a : Input) (i : Nat) := complete a (groupPC (((a.views 0).len-i)/4))

set_option linter.unusedSimpArgs false in
theorem groupLoop (ctx : Ready a) (rem : Nat) (hr : rem < 4) :
    ∀ n i s, groupRel a rem n i s → groupDone a i s := by
  apply simulate
  · rintro i s ⟨st,_,_,r,h⟩
    have skip : Arm.check code a.views (fun p t => p = tailPC rem ∧ tailRel a rem i t)
        (code.span 2) (code.pc 2) s := by
      obtain ⟨row,above,dst,sum,mem⟩ := st
      unfold tailPC tailRel At
      simp [ptr,count,Arm.argument,Direct.trial] at row above dst r ⊢
      generalize reg : pins = pin at sum ⊢
      cbv at reg
      rw [←reg] at sum ⊢
      generalize e : code = body
      cbv at e
      rw [←e]
      simp [Arm.Code.span,Arm.Code.pc,Arm.cuts,Arm.check,Arm.step,Arm.Gpr.x,
        Arm.State.put,r,row,above,dst,sum,mem,show i+rem = (a.views 0).len by omega]
    obtain ⟨t,ok,run⟩ := Arm.block skip
    have ht := tailLoop ctx rem i t ok
    unfold tailDone complete at ht
    rw [show (a.views 0).len-i = rem by omega] at ht
    obtain ⟨fuel,hf⟩ := ht
    unfold groupDone complete
    rw [show ((a.views 0).len-i)/4 = 0 by omega]
    exact ⟨fuel+code.span 2,(run fuel).trans hf⟩
  · rintro n i s ⟨st,z,k,r,h⟩
    obtain ⟨t,⟨ok,z',k',r'⟩,run⟩ := batch ctx i n rem s st z k r (by omega)
    refine ⟨i+4,t,⟨ok,z',k',r',by omega⟩,?_⟩
    unfold groupDone complete
    rw [show ((a.views 0).len-(i+4))/4 = n by omega,show ((a.views 0).len-i)/4 = n+1 by omega]
    rintro ⟨fuel,hf⟩
    exact ⟨fuel+code.span 1,(run fuel).trans hf⟩

set_option linter.unusedSimpArgs false in
theorem machine (ctx : Ready a) (q : Nat → Q) :
    complete a 0 (Arm.start Direct.trial.entry a q) := by
  let n := (a.views 0).len
  have entry : Arm.check code a.views (fun p s =>
      p = groupPC (n/4) ∧ groupRel a (n%4) (n/4) 0 s)
      (code.span 0) 0 (Arm.start Direct.trial.entry a q) := by
    unfold groupPC groupRel At liveZero
    generalize reg : pins = pin
    cbv at reg
    rw [←reg]
    generalize e : code = body
    cbv at e
    rw [←e]
    have mask : n &&& 3 = n % 4 := Nat.and_two_pow_sub_one_eq_mod n 2
    have flipped : 3 &&& n = n % 4 := (Nat.and_comm 3 n).trans mask
    have len : 4*(n/4)+n%4 = n := by omega
    unfold n at mask flipped len
    simp [Arm.Code.span,Arm.Code.pc,Arm.cuts,Arm.check,Arm.step,Arm.start,Direct.trial,ptr,count,Arm.argument,
      Arm.State.set,Arm.State.put,Arm.Gpr.x,Arm.Gpr.w,n,mask,flipped,len,carry,output,zeros]
  obtain ⟨t,ok,run⟩ := Arm.block entry
  obtain ⟨fuel,hf⟩ := groupLoop ctx (n%4) (by omega) (n/4) 0 t ok
  exact ⟨fuel+code.span 0,(run fuel).trans hf⟩

#print axioms machine
end Prefix
