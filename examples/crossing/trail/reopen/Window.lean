-- @ref LLP 0049.017.011#restoring-room-after-a-pop
def batch := (writer.location? "batch").get (by decide +kernel)

-- The cached end is exact, including after a scalar step. A pair
-- of pushes preserves cap - n + i. Every other step recomputes it.
def window (a : Views) (i n limit : Nat) :=
  i ≤ limit ∧ limit ≤ a.len ∧ n+(limit-i) ≤ a.cap ∧
    limit = min (a.cap-n+i) a.len

theorem fastPath (span : window a i n limit) :
    i+2 ≤ limit ↔ i+2 ≤ a.len ∧ n+2 ≤ a.cap := by
  unfold window at span
  omega

def opened (a : Views) (e : Env) (i n : Nat) : Post := fun exit t w =>
  exit = .cut batch ∧ w = [] ∧ regs a e t i n ∧ window a i n (t.r 11)

theorem openWindow (ok : regs a e s i n) (mem : accessible a e.read n) (le : i ≤ a.len) :
    Reaches writer.words [batch] e firstPC s (opened a e i n) := by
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
  have low : W (a.cap-n+i) = a.cap-n+i := Nat.mod_eq_of_lt (by omega)
  by_cases fewer : a.cap-n+i < a.len <;>
    simp [wp,step,change,ordinary,next,exec,↓decrease,Operand.get,State.low,State.set,
      State.flags,clip,Option.join,opened,regs,args,window, *] <;> omega

-- @ref LLP 0049.017.011#carrying-state-through-blocks
-- Only the pair of pushes can go directly to batch. A stale end
-- cannot license either a load or a store at the next iteration.
def poised (a : Views) (s : State) (i n k : Nat) :=
  k = firstPC ∨ (k = batch ∧ window a i n (s.r 11))

def progress (a : Views) (e : Env) (u : Locals) (i n k : Nat) (t : State) (w : Writes) :=
  ∃ j m, i < j ∧ j ≤ a.len ∧ poised a t j m k ∧
    regs a (Edit.replay e w) t j m ∧ Prefix a e u i n j m w

section Paired
def result (a : Views) (e : Env) (u : Locals) (i n : Nat) : Post
  | .ret _, _, _ => False
  | .cut k,t,w =>
    if k = header then w = [] ∧ regs a e t i n
    else progress a e u i n k t w

theorem groupStep (bound : Areas a) (ok : regs a e s i n)
    (mem : accessible a e.read n) (here : ready a u i n)
    (upto : s.r 11 = limit) (span : window a i n limit) :
    Loop.Segment writer.words [batch,header,firstPC] e batch s (result a e u i n) := by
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
  have atTest := Eq.refl firstPC
  conv at atTest => rhs; cbv
  refine ⟨18,?_⟩
  conv in decodeAll _ => cbv
  conv in (occs := *) batch => cbv
  conv in header => cbv
  conv in firstPC => cbv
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
        State.set,clip,Option.join, *]
      subst goal
      simp [result,atScalar]
      unfold progress
      exact ⟨i+1,n-1,by omega,by omega,.inl atTest.symm,
        by simp [regs,args,Edit.replay, *],poppedStep⟩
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
      exact ⟨i+2,n,by omega,fits,.inl atTest.symm,
        by simp [regs,args,Edit.replay, *],pairs⟩
    · rw [ite_eq_right equal] at pairs
      have zone : a.ptr+4*(n+2) ≤ 18446744073709551616 := by omega
      run_path
      simp [result,atScalar]
      unfold progress
      refine ⟨i+2,n+2,by omega,fits,.inr ⟨atBatch.symm,?_⟩,
        by simp [regs,args,Edit.replay, *],pairs⟩
      simp [window, *] <;> unfold window at span <;> omega

end Paired

-- No zero-consumption back edge. If batch falls through to scalar,
-- the scalar step must publish or consume an edge before restarting.
theorem resumeGroup (bound : Areas a) (ok : regs a e s i n)
    (mem : accessible a e.read n) (here : ready a u i n)
    (span : window a i n (s.r 11)) :
    ∃ k t w, Edit.Runs writer.words e batch s w k t ∧
      ((Exit.checked writer.words [publishPC] (.cut k) ∧ final a e ⟨i,n,u⟩ (.cut k) t w)
      ∨ progress a e u i n k t w) := by
  obtain ⟨_,path⟩ := groupStep bound ok mem here rfl span
  obtain ⟨exit,t,w,_,ran,step⟩ := sound path
  cases exit with
  | ret => contradiction
  | cut k =>
    simp only [result,List.nil_append] at step
    by_cases scalar : k = header
    case neg =>
      rw [ite_eq_right scalar] at step
      exact ⟨k,t,w,ran,.inr step⟩
    rw [ite_eq_left scalar] at step
    obtain ⟨rfl,still⟩ := step
    subst k
    have le := Nat.le_trans span.1 span.2.1
    obtain ⟨_,path'⟩ := iteration bound still le mem here
    obtain ⟨exit,z,v,checked,afterStep,post⟩ := sound path'
    cases exit with
    | ret => simp [retry,visit] at post
    | cut q =>
      refine ⟨q,z,v,ran.thenRun afterStep,?_⟩
      by_cases back : q = firstPC
      · subst q
        simp only [retry,ite_true,visit,List.nil_append] at post
        obtain ⟨more,walk,next,log⟩ := post
        exact .inr ⟨i+1,after n v,by omega,more,.inl rfl,next,one bound mem more walk log⟩
      have neq : publishPC ≠ firstPC := by decide +kernel
      have distinct : publishPC ≠ header := by decide +kernel
      have stop : q = publishPC := by
        have hit : q ∈ [firstPC,publishPC] := checked.1
        simpa [back] using hit
      subst q
      simp [retry,neq,visit,distinct] at post
      obtain ⟨rfl,clear,out,value,b,cheap,done⟩ := post
      exact .inl ⟨⟨.head _,checked.2⟩,rfl,clear,out,rfl,i,n,le,value,mem,
        b,by unfold budget; dsimp; omega,done⟩

-- The end can increase. Rank by remaining input, independently of
-- whether the next iteration keeps or refreshes the cached end.
theorem batches (bound : Areas a) (ok : regs a e s i n)
    (mem : accessible a e.read n) (here : ready a u i n)
    (le : i ≤ a.len) {pc} (entry : poised a s i n pc) :
    Reaches writer.words [publishPC] e pc s (final a e ⟨i,n,u⟩) := by
  generalize fuel : a.len-i = fuelLeft
  induction fuelLeft using Nat.strongRecOn generalizing e s i n u pc with
  | ind left ih =>
    obtain ⟨b,beginRun,ok',span⟩ : ∃ b, Edit.Runs writer.words e pc s [] batch b ∧
        regs a e b i n ∧ window a i n (b.r 11) := by
      rcases entry with rfl | ⟨rfl,span⟩
      · obtain ⟨_,b,_,_,run,rfl,rfl,next,span⟩ := openWindow ok mem le
        exact ⟨b,run,next,span⟩
      exact ⟨s,.same,ok,span⟩
    obtain ⟨k,t,w,ran,step⟩ := resumeGroup bound ok' mem here span
    have prefixRun := beginRun.thenRun (x:=w) ran
    rcases step with ⟨checked,post⟩ | ⟨j,m,more,le',restart,next,⟨v,ready',mem',accept⟩⟩
    · exact ⟨.cut k,t,w,checked,prefixRun,post⟩
    have less : a.len-j < left := by omega
    obtain ⟨last,z,edits,checked,rest,post⟩ := ih _ less next mem' ready' le' restart rfl
    exact ⟨last,z,w++edits,checked,prefixRun.thenRun rest,accept last z edits post⟩

theorem runWriter (bound : Areas a) {x : Mark} (start : (process a).live x e s)
    (zero : x.i = 0 := by rfl) :
    Reaches writer.words [publishPC] e firstPC s (final a e x) := by
  obtain ⟨i,n,u⟩ := x
  change i = 0 at zero
  subst i
  obtain ⟨regs,le,mem,ready⟩ := start
  exact batches bound regs mem ready le (.inl rfl)
