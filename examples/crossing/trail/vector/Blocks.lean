-- @ref LLP 0049.017.011#replacing-the-reader
-- The mask copies the first byte of each little-endian lane and clears
-- the remaining bytes. TBL maps every index ≥ 16 to zero.
def selecting : Vec := ⟨0xffffff00,0xffffff04,0xffffff08,0xffffff0c⟩
def group (xs : Nat → Nat) (i : Nat) : Vec :=
  ⟨W (xs i),W (xs (i+1)),W (xs (i+2)),W (xs (i+3))⟩
def pick (xs : Nat → Nat) (i : Nat) := (group xs i).lookup selecting
def plus (a b : Vec) := a.zip (fun x y => W (x+y)) b

theorem gather (a : Vec) :
    a.lookup selecting = ⟨a.a%256,a.b%256,a.c%256,a.d%256⟩ := by
  simp [Vec.lookup,Vec.byte,selecting]

theorem addLanes (a b : Vec) : (plus a b).sum = W (a.sum+b.sum) := by
  simp only [plus,Vec.zip,Vec.sum,W]
  omega

theorem four (xs : Nat → Nat) (i : Nat) :
    total xs (i+4) = total xs i + (pick xs i).sum + 4 := by
  simp only [total,pick,gather,group,Vec.sum,W,word]
  omega

def advance (a : Vec) (xs : Nat → Nat) (i : Nat) :=
  plus a (plus (plus (pick xs i) (pick xs (i+4))) (plus (pick xs (i+8)) (pick xs (i+12))))

theorem gain {a : Vec} (sum : a.sum + i = total xs i) (bound : i+16 ≤ 1048576) :
    (advance a xs i).sum + (i+16) = total xs (i+16) := by
  have hi := bounded xs (i+16)
  have f0 := four xs i
  have f1 := four xs (i+4)
  have f2 := four xs (i+8)
  have f3 := four xs (i+12)
  simp only [Nat.add_assoc,Nat.reduceAdd] at f1 f2 f3
  simp only [advance,addLanes]
  unfold W
  omega

theorem chunk (empty : s.result = none) (aligned : p%4 = 0)
    (limit : p + 4*n ≤ 18446744073709551616)
    (readable : prefixAt e.read p n xs) (room : i+4 ≤ n) :
    e.quad s (p+4*i) = some (group xs i) := by
  have load (j) (lt : j < n) : e.load s (p+4*j) = some (W (xs j)) := by
    have al : (p+4*j)%4 = 0 := by omega
    have ok : p+4*j < 2^64 := by omega
    simp [Env.load,empty,guard,al,ok,readable j lt]
  simp [Env.quad,group,show p+4*i+4=p+4*(i+1) by omega,
    show p+4*i+8=p+4*(i+2) by omega,show p+4*i+12=p+4*(i+3) by omega,
    load i (by omega),load (i+1) (by omega),load (i+2) (by omega),load (i+3) (by omega)]

def block := (reader.location? "block").get (by decide +kernel)

def quad := (reader.location? "quad").get (by decide +kernel)
def site (wide : Bool) := if wide then block else quad
def span (wide : Bool) : Nat := if wide then 16 else 4

def full (p n : Nat) (xs : Nat → Nat) (i : Nat) (e : Env) (s : State) :=
  clean e s ∧ s.r 0 = p ∧ W (s.r 2) = n ∧ s.r 4 = i ∧ s.v 7 = selecting ∧
  (s.v 0).sum + i = total xs i ∧ n ≤ 1048576 ∧
  p%4 = 0 ∧ p+4*n ≤ 18446744073709551616 ∧ prefixAt e.read p n xs

def finish (p n : Nat) (xs : Nat → Nat) (e : Env) : Post
  | .cut k,t,w => k = header ∧ w = [] ∧ ∃ j, live p n xs j e t
  | .ret _,_,_ => False

def blocks (p n : Nat) (xs : Nat → Nat) : Loop (Bool × Nat) :=
  ⟨[block,quad],[header],fun x => site x.1,fun x => n-x.2,
    fun x e s => x.2 + span x.1 ≤ n ∧ full p n xs x.2 e s,
    fun _ e => finish p n xs e⟩

def resume (p n : Nat) (xs : Nat → Nat) (j : Nat) (e : Env) (k : Nat) (t : State) :=
  (((k = block ∧ j+16 ≤ n) ∨ (k = quad ∧ j+4 ≤ n)) ∧ full p n xs j e t) ∨
  (k = header ∧ live p n xs j e t)

def after (p n : Nat) (xs : Nat → Nat) (j : Nat) (e : Env) : Post
  | .cut k,t,w => w = [] ∧ resume p n xs j e k t
  | .ret _,_,_ => False

theorem reduceToScalar {v : Vec} (sum : v.sum+i = total xs i) (bound : i ≤ 1048576) :
    W (W v.sum+i) = total xs i := by
  have hi := bounded xs i
  rw [show W v.sum = v.sum from word32 _,sum]
  exact Nat.mod_eq_of_lt (by omega)

theorem quadSet (s : State) (q j x : Nat) :
    e.quad (s.set j x) q = e.quad s q := rfl
theorem quadVec (s : State) (q j : Nat) (v : Vec) :
    e.quad (s.vec j v) q = e.quad s q := rfl
theorem vset (s : State) (d : Nat) (x : Vec) (k : Nat) :
    (s.vec d x).v k = if k = d then x else s.v k := rfl
theorem rset (s : State) (d x k : Nat) :
    (s.set d x).r k = if k = d then x else s.r k := rfl
theorem regvec (s : State) (d : Nat) (x : Vec) : (s.vec d x).r = s.r := rfl
theorem vecreg (s : State) (d x : Nat) : (s.set d x).v = s.v := rfl
theorem keptR (s : State) (d x : Nat) : (s.set d x).result = s.result := rfl
theorem keptV (s : State) (d : Nat) (x : Vec) : (s.vec d x).result = s.result := rfl

theorem vectorStep (le : i+16 ≤ n) (ok : full p n xs i e s) :
    Loop.Segment reader.words [block,quad,header] e block s (after p n xs (i+16) e) := by
  obtain ⟨⟨empty,out,room⟩,base,len,index,mask,sum,small,al,ex,reads⟩ := ok
  have pos : W (i+16) = i+16 := Nat.mod_eq_of_lt (by omega)
  have endPos : W (i+16+16) = i+16+16 := Nat.mod_eq_of_lt (by omega)
  have first : X (p+i*4) = p+4*i := by
    rw [Nat.mul_comm i]; exact Nat.mod_eq_of_lt (by omega)
  have x0 : X (p+4*i) = p+4*i := Nat.mod_eq_of_lt (by omega)
  have x2 : X (p+4*(i+8)) = p+4*(i+8) := Nat.mod_eq_of_lt (by omega)
  have at1 : p+4*i+16 = p+4*(i+4) := by omega
  have at2 : p+4*i+32 = p+4*(i+8) := by omega
  have at3 : p+4*(i+8)+16 = p+4*(i+12) := by omega
  have q0 := chunk (i:=i) empty al ex reads (by omega)
  have q1 := chunk (i:=i+4) empty al ex reads (by omega)
  have q2 := chunk (i:=i+8) empty al ex reads (by omega)
  have q3 := chunk (i:=i+12) empty al ex reads (by omega)
  have bumped := gain sum (by omega)
  have hs (x y) : (compare32 x y).test .hs = decide (x ≥ y) := rfl
  have lo (x y) : (compare32 x y).test .lo = !decide (x ≥ y) := rfl
  have edge : W (i+16+4) = i+16+4 := Nat.mod_eq_of_lt (by omega)
  refine ⟨22,?_⟩
  conv in decodeAll _ => cbv
  conv in (occs := *) block => cbv
  conv in quad => cbv
  conv in header => cbv
  by_cases more : n ≥ i+16+16
  case' pos => have low : n ≥ i+16+4 := by omega
  case' neg => by_cases few : n ≥ i+16+4
  all_goals
    simp (config := { maxSteps := 35000 }) [wp,step,change,ordinary,ArmBlock.next,exec,
      Operand.get,Addr.get,State.low,quadSet,quadVec,vset,rset,regvec,vecreg,keptR,keptV,
      State.flags,clip,Option.join,after,resume,clean,full,live, *]
  · exact Or.inl ⟨by decide +kernel,bumped⟩
  · exact ⟨by decide +kernel,reduceToScalar bumped (by omega)⟩
  · exact Or.inl ⟨Or.inl (by decide +kernel),bumped⟩

theorem quadStep (le : i+4 ≤ n) (ok : full p n xs i e s) :
    Loop.Segment reader.words [block,quad,header] e quad s (after p n xs (i+4) e) := by
  obtain ⟨⟨empty,out,room⟩,base,len,index,mask,sum,small,al,ex,reads⟩ := ok
  have pos : W (i+4) = i+4 := Nat.mod_eq_of_lt (by omega)
  have endPos : W (i+4+4) = i+4+4 := Nat.mod_eq_of_lt (by omega)
  have first : X (p+i*4) = p+4*i := by
    rw [Nat.mul_comm i]; exact Nat.mod_eq_of_lt (by omega)
  have x0 : X (p+4*i) = p+4*i := Nat.mod_eq_of_lt (by omega)
  have q0 := chunk (i:=i) empty al ex reads (by omega)
  have bumped : (plus (s.v 0) (pick xs i)).sum + (i+4) = total xs (i+4) := by
    have f := four xs i
    have bound := bounded xs (i+4)
    rw [addLanes]
    unfold W
    omega
  have hs (x y) : (compare32 x y).test .hs = decide (x ≥ y) := rfl
  refine ⟨12,?_⟩
  conv in decodeAll _ => cbv
  conv in (occs := *) quad => cbv
  conv in block => cbv
  conv in header => cbv
  by_cases more : n ≥ i+4+4 <;>
    simp (config := { maxSteps := 35000 }) [wp,step,change,ordinary,ArmBlock.next,exec,
      Operand.get,Addr.get,State.low,quadSet,vset,rset,regvec,vecreg,keptR,keptV,
      State.flags,clip,Option.join,after,resume,clean,full,live, *]

  · exact Or.inl ⟨Or.inr (by decide +kernel),bumped⟩
  · exact Or.inr ⟨by decide +kernel,reduceToScalar bumped (by omega)⟩

theorem blocksClosed (p n : Nat) (xs : Nat → Nat) :
    (blocks p n xs).Closed reader.words := by
  rintro ⟨b,i⟩ e s ⟨le,ok⟩
  change i + span b ≤ n at le
  refine ⟨by cases b <;> simp [blocks,site],after p n xs (i+span b) e,?_,?_⟩
  · cases b
    · exact quadStep le ok
    · exact vectorStep le ok
  intro exit t w h _
  cases exit with
  | ret => contradiction
  | cut k =>
    obtain ⟨rfl,branch⟩ := h
    have dec : n - (i+span b) < n-i := by cases b <;> simp [span] at * <;> omega
    have arrive (c : Bool) (atSite : k = site c) (fits : i+span b+span c ≤ n)
        (state : full p n xs (i+span b) e t) :
        (blocks p n xs).nextGoal (b,i) e (.cut k) t [] := by
      have back : k ∈ (blocks p n xs).headers := by
        cases c <;> simp [blocks,atSite,site]
      rw [Loop.nextGoal,ite_eq_left back]
      exact ⟨(c,i+span b),atSite.symm,dec,⟨fits,state⟩,fun _ _ _ tail => tail⟩
    rcases branch with ⟨(⟨whereAt,fits⟩|⟨whereAt,fits⟩),state⟩|⟨rfl,state⟩
    · exact arrive true whereAt fits state
    · exact arrive false whereAt fits state
    · have out : header ∉ (blocks p n xs).headers := by
        change header ∉ [block,quad]
        decide +kernel
      rw [Loop.nextGoal,ite_eq_right out]
      exact ⟨rfl,rfl,i+span b,state⟩

def entry (p c n : Nat) (e : Env) (xs : Nat → Nat) : Post
  | .cut k,t,w => w = [] ∧ c ≤ 1048576 ∧ n ≤ c ∧ resume p n xs 0 e k t
  | .ret _,t,w => w = [] ∧ t.r 0 = 0 ∧ t.result = some (answer xs c n)

theorem enter {c} (ready : clean e s) (src : s.r 0 = p)
    (len : W (s.r 1) = c) (used : W (s.r 2) = n) (free : storage e p c n xs) :
    Reaches reader.words [block,quad,header] e 0 s (entry p c n e xs) := by
  obtain ⟨empty,out,room⟩ := ready
  have slot : X e.output = e.output := Nat.mod_eq_of_lt (by omega)
  have cap : W c = c := by rw [← len,word32]
  have cnt : W n = n := by rw [← used,word32]
  have lo (x y) : (compare32 x y).test .lo = !decide (x ≥ y) := rfl
  linked_path
  conv in block => cbv
  conv in quad => cbv
  conv in header => cbv
  by_cases big : c > 1048576
  · run_path
    simp [entry,answer,big]
  by_cases bad : n > c
  · run_path
    simp [entry,answer,bad]
  have small : c ≤ 1048576 := by omega
  have valid : n ≤ c := by omega
  obtain ⟨area,reads⟩ := free small valid
  by_cases zero : n = 0
  · run_path
    simp [entry,answer,total,show ¬ c > 1048576 by omega]
  obtain ⟨aligned,extent⟩ := area (by omega)
  by_cases many : n ≥ 4
  · by_cases bigBlock : n ≥ 16 <;> run_path <;>
      simp [entry,resume,small,valid,full,clean,src,out,room,reads,
        show n ≤ 1048576 by omega,aligned,extent,many,bigBlock]
    · exact Or.inl ⟨Or.inl (by decide +kernel),used,rfl,rfl⟩
    · exact Or.inl ⟨by decide +kernel,used,rfl,rfl⟩
  · run_path
    simp [entry,resume,small,valid,live,clean,src,out,room,total,reads,
      show n ≤ 1048576 by omega]
    exact Or.inr ⟨by decide +kernel,used,area⟩

-- @ref LLP 0049.017.011#moving-data-across-branches
theorem readerFrame : reader.frame.check reader.words = true := by decide +kernel

theorem machine {c} (ready : clean e s) (src : s.r 0 = p)
    (len : W (s.r 1) = c) (used : W (s.r 2) = n) (free : storage e p c n xs) :
    ∃ k t, Edit.Runs reader.words e 0 s [] k t ∧ fetch reader.words k = some .ret ∧
      t.r 0 = 0 ∧ t.result = some (answer xs c n) ∧ reader.frame.kept s t := by
  obtain ⟨exit,t,w,f,r,h⟩ := enter ready src len used free
  cases exit with
  | ret k =>
    obtain ⟨rfl,a,b⟩ := h
    exact ⟨k,t,r,f,a,b,Edit.preserved readerFrame r⟩
  | cut k =>
    obtain ⟨rfl,small,valid,branch⟩ := h
    have suffix : ∃ i u, Edit.Runs reader.words e 0 s [] header u ∧ live p n xs i e u := by
      rcases branch with ⟨which,state⟩|⟨rfl,state⟩
      · obtain ⟨b,rfl,fit⟩ : ∃ b, k = site b ∧ 0 + span b ≤ n := by
          rcases which with h|h
          · exact ⟨true,h⟩
          · exact ⟨false,h⟩
        obtain ⟨last,u,v,_,path,post⟩ :=
          (blocks p n xs).run (blocksClosed p n xs) (x:=(b,0)) (e:=e) (s:=t) ⟨fit,state⟩
        cases last with
        | ret => contradiction
        | cut =>
          obtain ⟨rfl,rfl,j,hj⟩ := post
          exact ⟨j,u,r.thenRun path,hj⟩
      · exact ⟨0,t,r,state⟩
    obtain ⟨i,u,prefixRun,tail⟩ := suffix
    obtain ⟨last,z,v,ret,rest,post⟩ :=
      (count p n xs).run (closed p n xs) (x:=i) (e:=e) (s:=u) tail
    cases last with
    | cut => contradiction
    | ret j =>
      obtain ⟨rfl,a,b⟩ := post
      have joined := prefixRun.thenRun rest
      have good : answer xs c n = total xs n := by unfold answer; split <;> first | rfl | omega
      exact ⟨j,z,joined,ret,a,good.symm ▸ b,Edit.preserved readerFrame joined⟩

#print axioms gather
#print axioms vectorStep
#print axioms quadStep
