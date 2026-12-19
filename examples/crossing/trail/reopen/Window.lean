-- @ref LLP 0049.017.011#restoring-room-after-a-pop
def opened (a : Views) (e : Env) (i n : Nat) : Post := fun exit t w =>
  exit = .cut batch ∧ w = [] ∧ regs a e t i n ∧ window a i n (t.r 11)

theorem openWindow (ok : regs a e s i n) (mem : accessible a e.read n) (le : i ≤ a.len) (zero : i = 0) :
    Reaches writer.words [batch] e firstPC s (opened a e i n) := by
  subst i
  obtain ⟨⟨empty,out,src,len,ptr,cap⟩,idx,count,tip⟩ := ok
  have small := mem.2.1
  have valid := mem.2.2.1
  have lim := mem.1.1
  have xn : X n = n := Nat.mod_eq_of_lt (by omega)
  have space : W (difference (s.r 3) n) = a.cap-n := by
    unfold difference W at *; omega
  have lo (x y) : (compare32 x y).test .lo = !decide (x ≥ y) := rfl
  have dest := Eq.refl batch
  conv at dest => rhs; cbv
  linked_path
  conv in firstPC => cbv
  conv in batch => cbv
  have spare : W (a.cap-n) = a.cap-n := Nat.mod_eq_of_lt (by omega)
  by_cases fewer : a.cap-n < a.len <;>
    simp [wp,step,change,ordinary,next,exec,↓decrease,Operand.get,State.low,State.set,
      State.flags,clip,Option.join,opened,regs,args,window, *] <;> omega

-- @ref LLP 0049.017.011#carrying-state-through-blocks
def progress (a : Views) (e : Env) (u : Locals) (i n k : Nat) (t : State) (w : Writes) :=
  ∃ j m, i < j ∧ j ≤ a.len ∧ k = batch ∧ window a j m (t.r 11) ∧
    regs a (Edit.replay e w) t j m ∧ Prefix a e u i n j m w

section Paired
def result (a : Views) (e : Env) (u : Locals) (i n : Nat) : Post
  | .ret _, _, _ => False
  | .cut k,t,w =>
    if k = header then w = [] ∧ regs a e t i n ∧ window a i n (t.r 11)
    else progress a e u i n k t w

theorem groupStep (bound : Areas a) (ok : regs a e s i n)
    (mem : accessible a e.read n) (here : ready a u i n)
    (upto : s.r 11 = limit) (span : window a i n limit) :
    Loop.Segment writer.words [batch,header,publishPC] e batch s (result a e u i n) := by
  obtain ⟨⟨empty,out,src,len,ptr,cap⟩,idx,count,tip⟩ := ok
  have low := span.1
  have high := span.2.1
  have small := mem.2.1
  have valid := mem.2.2.1
  have size := bound.len
  have twice : W (i+2) = i+2 := Nat.mod_eq_of_lt (by omega)
  have width : W limit = limit := Nat.mod_eq_of_lt (by omega)
  have cnt : W n = n := Nat.mod_eq_of_lt (by omega)
  have atBatch := Eq.refl batch
  conv at atBatch => rhs; cbv
  have atScalar := Eq.refl header
  conv at atScalar => rhs; cbv
  refine ⟨24,?_⟩
  conv in decodeAll _ => cbv
  conv in (occs := *) batch => cbv
  conv in header => cbv
  conv in publishPC => cbv
  by_cases stop : i+2 > limit
  · run_path
    simp [result,regs,args, *]
  obtain ⟨fits,room⟩ := (fastPath span).mp (by omega)
  obtain ⟨x,left⟩ := mem.1.2.2 i (by omega)
  obtain ⟨y,right⟩ := mem.1.2.2 (i+1) (by omega)
  obtain ⟨al,sz⟩ := bound.src (by omega)
  have p0 : X (a.src+i*4) = a.src+4*i := by unfold X; omega
  have p1 : X (a.src+4*i) = a.src+4*i := Nat.mod_eq_of_lt (by omega)
  have addr : a.src+4*i+4 = a.src+4*(i+1) := by omega
  have al0 : (a.src+4*i)%4 = 0 := by omega
  have al1 : (a.src+4*(i+1))%4 = 0 := by omega
  have sz0 : a.src+4*i < 18446744073709551616 := by omega
  have sz1 : a.src+4*(i+1) < 18446744073709551616 := by omega
  obtain ⟨bal,bsz⟩ := bound.buf (by omega)
  have tipAt : X (a.ptr+4*n) = a.ptr+4*n := Nat.mod_eq_of_lt (by omega)
  have aligned : (a.ptr+4*n)%4 = 0 := by omega
  have safe : a.ptr+4*n+8 ≤ 18446744073709551616 := by omega
  iterate 5 follow_op
  generalize post : result a e u i n = goal
  by_cases zero : n = 0
  case' pos =>
    have miss : misses e.read a n x := .inl zero
    follow_op
    clear zero
  case' neg =>
    have positive : 0 < n := by omega
    obtain ⟨z,top⟩ := mem.2.2.2 (n-1) (by omega)
    have back : X (difference (a.ptr+4*n) 4) = a.ptr+4*(n-1) := by
      unfold difference X; omega
    have topAlign : (a.ptr+4*(n-1))%4 = 0 := by omega
    have topSafe : a.ptr+4*(n-1) < 18446744073709551616 := by omega
    follow_op
    rw [readStep (p:=a.ptr+4*(n-1)) (x:=z) (e:=e) 12 9 (.minus 4)
      (by decide) (by rfl) (by decide) (by rfl) (by rw [prior]; simp [tip,tipAt,back])
      topAlign topSafe top]
    simp only [Nat.reduceSub,Nat.reduceAdd]
    follow_op
    by_cases same : W z = W x
    · have popped := pop here (by omega) positive size valid left top same
      have poppedStep := one bound mem (by omega) (i:=i) (w:=[]) popped (.inl rfl)
      have k4 : X 4 = 4 := rfl
      have k1 : X 1 = 1 := rfl
      have dec : W (difference n 1) = n-1 := by unfold difference W; omega
      have inc : W (i+1) = i+1 := Nat.mod_eq_of_lt (by omega)
      have before : X (a.ptr+4*(n-1)) = a.ptr+4*(n-1) := Nat.mod_eq_of_lt topSafe
      simp [wp,step,change,ordinary,ArmBlock.next,exec,↓decrease,Operand.get,
        State.set,State.flags,State.low,clip,Option.join, *]
      subst goal
      simp [result,atScalar]
      unfold progress
      refine ⟨i+1,n-1,by omega,by omega,atBatch.symm,?_,
        by simp [regs,args,Edit.replay, *],poppedStep⟩
      simp [*] <;> carry_end span using cap and len
    have miss : misses e.read a n x := .inr ⟨positive,z,top,same⟩
    follow_op
  all_goals
    subst goal
    have pairs := two bound mem here fits room left right miss
    have inc : W (n+2) = n+2 := Nat.mod_eq_of_lt (by omega)
    have plus : a.ptr+4*n+8 = a.ptr+4*(n+2) := by omega
    by_cases equal : W x = W y
    · rw [ite_eq_left equal,equal] at pairs
      have few : a.ptr+4*n+4 ≤ 18446744073709551616 := by omega
      run_path
      simp [result,atScalar]
      unfold progress
      refine ⟨i+2,n,by omega,fits,atBatch.symm,?_,
        by simp [regs,args,Edit.replay, *],pairs⟩
      simp [*] <;> carry_end span using cap and len
    · rw [ite_eq_right equal] at pairs
      have zone : a.ptr+4*(n+2) ≤ 18446744073709551616 := by omega
      run_path
      simp [result,atScalar]
      unfold progress
      refine ⟨i+2,n+2,by omega,fits,atBatch.symm,?_,
        by simp [regs,args,Edit.replay, *],pairs⟩
      simp [window, *] <;> unfold window at span <;> omega

end Paired

-- @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
-- Both headers carry the same fact. A fallback may have consumed
-- nothing, but must descend to the scalar phase. Returning to the
-- pair phase requires at least one portable iteration.
inductive Phase where | pair | scalar
def phases (a : Views) : Loop (Phase × Mark) where
  headers := [batch,header]
  exits := [publishPC]
  pc := fun (p,_) => match p with | .pair => batch | .scalar => header
  rank := fun (p,x) => 2*(a.len-x.i) + (match p with | .pair => 1 | .scalar => 0)
  live := fun (_,x) e s => incoming a x e s ∧ window a x.i x.n (s.r 11)
  goal := fun (_,x) e => final a e x

theorem closed (bound : Areas a) : (phases a).Closed writer.words := by
  have last : publishPC ≠ header := by decide +kernel
  have done : publishPC ≠ batch := by decide +kernel
  rintro ⟨p,i,n,u⟩ e s ⟨⟨ok,le,mem,here⟩,span⟩
  cases p with
  | pair =>
    refine ⟨by simp [phases],_,groupStep bound ok mem here rfl span,?_⟩
    intro exit t w step run
    cases exit
    case ret => contradiction
    rename_i k
    by_cases halt : k = header
    · subst k
      simp only [result,ite_true] at step
      obtain ⟨rfl,still,cached⟩ := step
      simp only [Loop.nextGoal,phases,List.mem_cons]
      exact ⟨(.scalar,⟨i,n,u⟩),rfl,by dsimp; omega,⟨⟨still,le,mem,here⟩,cached⟩,
        fun _ _ _ h => h⟩
    simp only [result,ite_eq_right halt] at step
    obtain ⟨j,m,more,fits,rfl,cached,next,v,ready',mem',accept⟩ := step
    simp only [Loop.nextGoal,phases,List.mem_cons,true_or,ite_true]
    exact ⟨(.pair,⟨j,m,v⟩),rfl,by dsimp; omega,⟨⟨next,fits,mem',ready'⟩,cached⟩,accept⟩
  | scalar =>
    refine ⟨by simp [phases],_,iteration bound ok le mem here span,?_⟩
    intro exit t w step run
    cases exit
    case ret => contradiction
    rename_i k
    by_cases back : k = batch
    · subst k
      simp only [resume,ite_true,visit] at step
      obtain ⟨⟨more,walk,next,log⟩,cached⟩ := step
      obtain ⟨v,ready',mem',accept⟩ := one bound mem more walk log
      simp only [Loop.nextGoal,phases,List.mem_cons,true_or,ite_true]
      exact ⟨(.pair,⟨i+1,after n w,v⟩),rfl,by dsimp; omega,
        ⟨⟨next,more,mem',ready'⟩,cached⟩,accept⟩
    simp only [resume,ite_eq_right back] at step
    obtain ⟨rfl,stop⟩ := step
    simp [visit,last] at stop
    obtain ⟨rfl,clear,out,value,b,cheap,halt⟩ := stop
    simp [Loop.nextGoal,phases,last,done,final]
    exact ⟨clear,out,rfl,i,n,le,value,mem,b,by unfold budget; dsimp; omega,halt⟩

#print axioms closed

theorem runWriter (bound : Areas a) {x : Mark} (start : (process a).live x e s)
    (zero : x.i = 0 := by rfl) :
    Reaches writer.words [publishPC] e firstPC s (final a e x) := by
  obtain ⟨regs,le,mem,here⟩ := start
  obtain ⟨_,b,_,_,run,rfl,rfl,next,span⟩ := openWindow regs mem le zero
  obtain ⟨exit,t,w,checked,tail,post⟩ := (phases a).run (closed bound)
    (x:=(.pair,x)) (e:=e) (s:=b) ⟨⟨next,le,mem,here⟩,span⟩
  exact ⟨exit,t,w,checked,run.thenRun tail,post⟩
