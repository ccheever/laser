-- @ref LLP 0049.017.011#replacing-the-writer
-- Spliced into the private scalar proof in place of SingleWriter.
variable {j m x y limit : Nat} {w : Writes}

theorem Prefix.extend (first : Prefix a e u i n j m w) {k b v}
    (next : ∀ t, ready a t j m → accessible a (Edit.replay e w).read m →
      Prefix a (Edit.replay e w) t j m k b v) :
    Prefix a e u i n k b (w++v) := by
  obtain ⟨t,ready,mem,accept⟩ := first
  obtain ⟨z,ready',mem',accept'⟩ := next t ready mem
  unfold Prefix
  rw [Edit.replay_append]
  exact ⟨z,ready',mem',fun last s edits h => by
    rw [List.append_assoc]
    exact accept last s _ (accept' last s edits h)⟩

-- @ref LLP 0049.017.011#forwarding-facts-through-edits
-- A pop consumes one input after any prefix, including one that has
-- already vacated a cell. Its operands must come from the edited view.
theorem Prefix.consume (first : Prefix a e u i n j m w) (bound : Areas a)
    (more : j < a.len) (pos : 0 < m)
    (edge : (Edit.replay e w).read (a.src+4*j) = some x)
    (top : (Edit.replay e w).read (a.ptr+4*(m-1)) = some y)
    (same : W y = W x) :
    Prefix a e u i n (j+1) (m-1) w := by
  have next := first.extend (k:=j+1) (b:=m-1) (v:=[]) (by
    intro t ok mem
    have step := pop ok more pos bound.len mem.2.2.1 edge top same
    exact one bound mem more (w:=[]) step (.inl rfl))
  simpa using next

-- A pair is either two adjacent writes or one write and a pop. The
-- second source read still sees y, even after the first write.
theorem two (bound : Areas a) (mem : accessible a e.read n) (here : ready a u i n)
    (more : i+2 ≤ a.len) (room : n+2 ≤ a.cap)
    (left : e.read (a.src+4*i) = some x) (right : e.read (a.src+4*(i+1)) = some y)
    (miss : misses e.read a n x) :
    if W x = W y then Prefix a e u i n (i+2) n [(a.ptr+4*n,W x)]
    else Prefix a e u i n (i+2) (n+2) (Edit.pairW (a.ptr+4*n) x y) := by
  have small := mem.2.1
  have lt : i < a.len := by omega
  have free : n < a.cap := by omega
  have walked := push here lt bound.len free small left miss
  let w : Writes := [(a.ptr+4*n,W x)]
  have first : Prefix a e u i n (i+1) (n+1) w :=
    one bound mem lt (w:=w) walked (.inr ⟨free,_,rfl⟩)
  have ne : a.src+4*(i+1) ≠ a.ptr+4*n := by have := bound.apart; omega
  have edge : (Edit.replay e w).read (a.src+4*(i+1)) = some y := by
    simp [w,Edit.replay,applyWrites,update,ne,right]
  have top : (Edit.replay e w).read (a.ptr+4*((n+1)-1)) = some (W x) := by
    simp [w,Edit.replay,applyWrites,update]
  have second : i+1 < a.len := more
  split
  · rename_i same
    exact first.consume bound second (by omega) edge top
      (show W (W x) = W y by rw [word32,same])
  · rename_i diff
    have addr : a.ptr+4*n+4 = a.ptr+4*(n+1) := by omega
    unfold Edit.pairW
    rw [addr]
    refine first.extend (v:=[(a.ptr+4*(n+1),W y)]) ?_
    intro t ok m'
    have free' : n+1 < a.cap := room
    have step := push ok second bound.len free' small edge
      (.inr ⟨by omega,_,top,show W (W x) ≠ W y by rwa [word32]⟩)
    exact one bound m' second (w:=[(a.ptr+4*(n+1),W y)]) step (.inr ⟨free',_,rfl⟩)

def batch := (writer.location? "batch").get (by decide +kernel)

-- A single limit suffices. Each consumed input increases the live
-- length by at most one. A pop only increases the remaining slack.
def window (a : Views) (i n limit : Nat) :=
  i ≤ limit ∧ limit ≤ a.len ∧ n+(limit-i) ≤ a.cap

def opened (a : Views) (e : Env) (i n : Nat) : Post := fun exit t w =>
  exit = .cut batch ∧ w = [] ∧ regs a e t i n ∧ window a i n (t.r 11)

theorem openWindow (ok : regs a e s 0 n) (mem : accessible a e.read n) :
    Reaches writer.words [batch] e firstPC s (opened a e 0 n) := by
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
  by_cases fewer : a.cap-n < a.len
  · simp [wp,step,change,ordinary,next,exec,↓decrease,Operand.get,State.low,State.set,
      State.flags,clip,Option.join,opened,regs,args,window, *] <;> omega
  · simp [wp,step,change,ordinary,next,exec,↓decrease,Operand.get,State.low,State.set,
      State.flags,clip,Option.join,opened,regs,args,window, *] <;> omega

-- @ref LLP 0049.017.011#carrying-state-through-blocks
-- An implementation owns its local invariant and program counters.
-- The induction needs just a decreasing portable suffix and its edits.
def NextGroup (running : Views → Env → State → Nat → Nat → Prop)
    (a : Views) (e : Env) (u : Locals) (i n limit k : Nat) (t : State) (w : Writes) :=
  (k = header ∧ w = [] ∧ regs a e t i n) ∨
    (t.r 11 = limit ∧ ∃ j m, i < j ∧ window a j m limit ∧
      regs a (Edit.replay e w) t j m ∧ Prefix a e u i n j m w ∧
      running a (Edit.replay e w) t m k)

section Paired
def running (_ : Views) (_ : Env) (_ : State) (_ k : Nat) := k = batch
theorem cold : running a e s n batch := rfl

def result (a : Views) (e : Env) (u : Locals) (i n limit : Nat) : Post
  | .ret _, _, _ => False
  | .cut k,t,w =>
    if k = header then w = [] ∧ regs a e t i n
    else k = batch ∧ t.r 11 = limit ∧ ∃ j m, i < j ∧ window a j m limit ∧
      regs a (Edit.replay e w) t j m ∧ Prefix a e u i n j m w

theorem groupStep (bound : Areas a) (ok : regs a e s i n)
    (mem : accessible a e.read n) (here : ready a u i n)
    (upto : s.r 11 = limit) (span : window a i n limit) :
    Loop.Segment writer.words [batch,header] e batch s (result a e u i n limit) := by
  obtain ⟨⟨empty,out,src,len,ptr,cap⟩,idx,count,tip⟩ := ok
  obtain ⟨low,high,spare⟩ := span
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
  refine ⟨18,?_⟩
  conv in decodeAll _ => cbv
  conv in (occs := *) batch => cbv
  conv in header => cbv
  by_cases stop : i+2 > limit
  · run_path
    simp [result,regs,args, *]
  have fits : i+2 ≤ a.len := by omega
  have room : n+2 ≤ a.cap := by omega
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
  generalize post : result a e u i n limit = goal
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
      simp [result, *]
      refine ⟨i+1,by omega,n-1,?_⟩
      simp [window,regs,args,Edit.replay, *] <;> exact ⟨⟨by omega,by omega⟩,poppedStep⟩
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
      simp [result, *]
      refine ⟨i+2,by omega,n,?_⟩
      simp [window,regs,args,Edit.replay, *] <;> omega
    · rw [ite_eq_right equal] at pairs
      have zone : a.ptr+4*(n+2) ≤ 18446744073709551616 := by omega
      run_path
      simp [result, *]
      refine ⟨i+2,by omega,n+2,?_⟩
      exact ⟨⟨by omega,high,by omega⟩,by simp [regs,args,Edit.replay, *],pairs⟩

theorem resumeGroup (bound : Areas a) (ok : regs a e s i n)
    (mem : accessible a e.read n) (here : ready a u i n)
    (upto : s.r 11 = limit) (span : window a i n limit) {pc}
    (entry : running a e s n pc) :
    ∃ k t w, Edit.Runs writer.words e pc s w k t ∧ NextGroup running a e u i n limit k t w := by
  obtain rfl : pc = batch := entry
  obtain ⟨_,path⟩ := groupStep bound ok mem here upto span
  obtain ⟨exit,t,w,_,ran,step⟩ := sound path
  cases exit with
  | ret => contradiction
  | cut k =>
    refine ⟨k,t,w,ran,?_⟩
    simp only [result,List.nil_append] at step
    split at step
    · exact .inl ⟨by assumption,step⟩
    obtain ⟨atPC,kept,j,m,progress,span',next,prefix'⟩ := step
    exact .inr ⟨kept,j,m,progress,span',next,prefix',atPC⟩
end Paired

theorem batches (bound : Areas a) (ok : regs a e s i n)
    (mem : accessible a e.read n) (here : ready a u i n)
    (upto : s.r 11 = limit) (span : window a i n limit)
    {pc} (entry : running a e s n pc) :
    Reaches writer.words [publishPC] e pc s (final a e ⟨i,n,u⟩) := by
  generalize fuel : limit-i = fuelLeft
  induction fuelLeft using Nat.strongRecOn generalizing e s i n u pc with
  | ind left ih =>
    obtain ⟨k,t,w,ran,step⟩ := resumeGroup bound ok mem here upto span entry
    rcases step with ⟨rfl,rfl,still⟩ | ⟨kept,j,m,progress,window',next,⟨v,ready',mem',accept⟩,run⟩
    · obtain ⟨last,z,v,checked,rest,post⟩ := (process a).run (closed bound)
        (x:=⟨i,n,u⟩) (e:=e) (s:=t) ⟨still,Nat.le_trans span.1 span.2.1,mem,here⟩
      exact ⟨last,z,v,checked,ran.thenRun rest,post⟩
    have less : limit-j < left := by have := window'.1; omega
    obtain ⟨last,z,edits,checked,rest,post⟩ := ih _ less next mem' ready' kept window' run rfl
    exact ⟨last,z,w++edits,checked,ran.thenRun rest,accept last z edits post⟩

theorem runWriter (bound : Areas a) {x : Mark} (start : (process a).live x e s)
    (zero : x.i = 0 := by rfl) :
    Reaches writer.words [publishPC] e firstPC s (final a e x) := by
  obtain ⟨i,n,u⟩ := x
  change i = 0 at zero
  subst i
  obtain ⟨regs,_,mem,ready⟩ := start
  obtain ⟨exit,t,w,_,ran,rfl,rfl,ok,span⟩ := openWindow regs mem
  obtain ⟨last,z,v,checked,rest,post⟩ := batches bound ok mem ready rfl span cold
  exact ⟨last,z,v,checked,ran.thenRun rest,post⟩
